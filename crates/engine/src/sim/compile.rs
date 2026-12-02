//! Compiling the plan into the simulator (#319).

use super::*;

impl Simulator {
    pub fn new(plan: &Plan) -> Result<Self> {
        // Take over older pillar 3a on the mortgage as when loading (#52).
        let normalized = crate::upgrade::normalized(plan);
        let plan: &Plan = &normalized;
        reject_errors(plan)?;
        // #362: With a withdrawal rate the factor of the variation scales floor and ceiling only, as its translation
        // into fields the app shows does (hidden::translate_spending_factor); the planned spending stays.
        let factor = plan.flows.spending_factor.unwrap_or(1.0);
        let dynamic = compile_dynamic(&plan.withdrawal, factor);
        let r = Resolver::new(plan)?;
        let start = r.milestone("start")?;
        let end = r.milestone("end")?;
        // #306: which amounts grow with inflation
        let ix = Indexation::of(plan);
        let people = compile_people(plan, &r, &ix)?;
        let care_homes = CareHomes::compile(plan, &r, &ix, people.len(), start)?;
        let tax = TaxRules::compile(plan, &r, people.len(), !care_homes.care.is_empty())?;
        let mut props = plan
            .realestate
            .properties
            .iter()
            .zip(&ix.properties)
            .map(|(p, pi)| compile_property(p, pi, plan, &r, end))
            .collect::<Result<Vec<_>>>()?;
        let accounts = compile_accounts(plan, &people, &ix, start);
        // #373: Indirect amortization and the pillar 3a payout use the same account: clamp the index to the existing ones.
        let last = accounts.len().saturating_sub(1);
        for t in props.iter_mut().flat_map(|p| p.tranches.iter_mut()) {
            t.account = t.account.min(last);
        }
        let parts = Parts {
            start,
            end,
            factor,
            dynamic,
            ix,
            people,
            care_homes,
            tax,
            props,
            accounts,
        };
        Ok(Self::assemble(plan, &r, parts)?.with_need_rest())
    }

    /// Puts the compiled parts together.
    fn assemble(plan: &Plan, r: &Resolver, parts: Parts) -> Result<Self> {
        let Parts {
            start,
            end,
            factor,
            dynamic,
            ix,
            people,
            care_homes,
            tax,
            props,
            accounts,
        } = parts;
        let c = Inputs::compile(plan, r, start)?;
        let married = plan.household.married;
        Ok(Simulator {
            currency: plan.project.currency.clone(),
            start,
            end,
            months: (start.until(end) + 1) as usize,
            couple_cap: (married && people.len() > 1).then_some(plan.household.ahv_couple_cap),
            capital_per_person: people.len() > 1 && !married,
            people,
            real_wage_growth: plan.returns.real_wage_growth(),
            spending: c.spending,
            spending_indexed: ix.spending,
            extras_indexed: ix.extras,
            one_off_indexed: ix.one_off,
            one_off_wealth_indexed: ix.one_off_wealth,
            tax_indexed: ix.taxes,
            pillar3a_max_indexed: ix.pillar3a_max,
            housing_share: c.housing_share,
            spending_factor: if dynamic.is_some() { 1.0 } else { factor },
            spending_includes_housing: plan.flows.spending_includes_housing,
            savings: c.savings,
            stock_share: c.stock_share,
            share_curve: c.share_curve,
            need_rest: vec![],
            reserve: c.reserve,
            emergency: c.emergency,
            never_sell: plan.realestate.never_sell,
            care_homes,
            stocks0: plan.wealth.stocks,
            bonds0: plan.wealth.bonds,
            cash0: plan.wealth.cash,
            extras: c.extras,
            props,
            accounts,
            person_ids: plan.household.persons.iter().map(|p| p.id.clone()).collect(),
            tax,
            fixed: c.fixed,
            source: plan.returns.source,
            afford: plan.realestate.affordability.clone(),
            buckets: (plan.withdrawal.strategy == Strategy::ThreeBuckets)
                .then(|| plan.withdrawal.buckets.clone().unwrap_or_default()),
            dynamic,
        })
    }
}

/// Curves of spending, savings, investment and fixed returns (#319: compiled in this order), one-off amounts and
/// the housing share of the spending.
struct Inputs {
    spending: Curve,
    housing_share: f64,
    extras: Vec<(YearMonth, f64, String)>,
    savings: Curve,
    stock_share: Curve,
    share_curve: Option<crate::state::StateLine>,
    reserve: Curve,
    emergency: Curve,
    fixed: crate::market::FixedCurves,
}

impl Inputs {
    fn compile(plan: &Plan, r: &Resolver, start: YearMonth) -> Result<Self> {
        let curve = |s: &crate::model::Series| Curve::compile(s, r);
        Ok(Inputs {
            spending: curve(&plan.flows.spending)?,
            housing_share: if plan.flows.spending_includes_housing {
                crate::housing::start_housing(plan, r)
            } else {
                0.0
            },
            // Amounts before the start are booked in the start month.
            extras: plan
                .flows
                .extras
                .iter()
                .map(|x| (x.date.max(start), x.amount, x.label.clone()))
                .collect(),
            savings: plan
                .flows
                .savings
                .as_ref()
                .map(curve)
                .transpose()?
                .unwrap_or(Curve::constant(0.0)),
            stock_share: match &plan.wealth.stock_share {
                StateSeries::Series(s) => curve(s)?,
                StateSeries::Curve(_) => Curve::constant(0.0),
            },
            share_curve: match &plan.wealth.stock_share {
                StateSeries::Curve(c) => Some(crate::state::StateLine::compile(c)?),
                StateSeries::Series(_) => None,
            },
            // Adjustable only with «Standard»; otherwise a fixed assumption (#18).
            reserve: if plan.withdrawal.strategy == Strategy::Standard {
                curve(&plan.wealth.reserve_months)?
            } else {
                Curve::constant(FIXED_RESERVE_MONTHS)
            },
            emergency: curve(&plan.realestate.emergency_months)?,
            fixed: crate::market::FixedCurves {
                stocks: curve(&plan.returns.fixed.stocks)?,
                bonds: curve(&plan.returns.fixed.bonds)?,
                inflation: curve(&plan.returns.fixed.inflation)?,
                saron: curve(&plan.returns.fixed.saron)?,
            },
        })
    }
}

/// Parts of the simulator compiled before the curves (#319).
struct Parts {
    start: YearMonth,
    end: YearMonth,
    factor: f64,
    dynamic: Option<Dynamic>,
    ix: Indexation,
    people: Vec<PersonCfg>,
    care_homes: CareHomes,
    tax: TaxRules,
    props: Vec<CProp>,
    accounts: Vec<CAccount>,
}

/// Rejects a plan with errors.
fn reject_errors(plan: &Plan) -> Result<()> {
    let errors: Vec<Message> = validate::validate(plan)
        .into_iter()
        .filter(|i| i.severity == Severity::Error)
        .map(|i| i.message)
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(Error::Invalid(msg!(plan_errors, errors = errors)))
    }
}

/// Spending rule of the withdrawal strategy (fixed rate, guardrails, VPW, endowment) with floor and ceiling.
fn compile_dynamic(w: &crate::model::Withdrawal, factor: f64) -> Option<Dynamic> {
    let rule = match w.strategy {
        Strategy::FixedRate => Some(Rule::Fixed {
            rate: w.fixed_rate.clone().unwrap_or_default().rate,
        }),
        // #6: With «3-Topf» and guardrails, the guardrails steer spending and the buckets steer investment.
        _ if w.strategy == Strategy::Guardrails || w.buckets_with_guardrails() => {
            let g = w.guardrails.clone().unwrap_or_default();
            Some(Rule::Guardrails {
                initial: g.initial_rate,
                upper: g.upper,
                lower: g.lower,
                adjust: g.adjust,
            })
        }
        Strategy::Vpw => {
            let v = w.vpw.clone().unwrap_or_default();
            Some(Rule::Vpw {
                horizon_age: v.horizon_age,
                real_return: v.real_return,
            })
        }
        Strategy::Endowment => {
            let e = w.endowment.clone().unwrap_or_default();
            Some(Rule::Endowment {
                rate: e.rate,
                smoothing: e.smoothing,
            })
        }
        _ => None,
    };
    rule.map(|rule| Dynamic {
        rule,
        floor: w.floor.filter(|f| *f > 0.0).map(|f| f * factor),
        ceiling: w.ceiling.filter(|c| *c > 0.0).map(|c| c * factor),
    })
}

/// Main person and, if present, the second person.
fn compile_people(plan: &Plan, r: &Resolver, ix: &Indexation) -> Result<Vec<PersonCfg>> {
    let persons = &plan.household.persons;
    let main = PersonInput {
        income: &plan.flows.income,
        income_ends: plan.flows.income_ends_at_retirement,
        pk: &plan.pension.pk,
        ahv: &plan.pension.ahv,
    };
    let mut people = vec![person_cfg(plan, r, ix, 0, persons[0].birth, &main)?];
    if let (Some(q), Some(p2)) = (&plan.partner, persons.get(1)) {
        let partner = PersonInput {
            income: &q.income,
            income_ends: q.income_ends_at_retirement,
            pk: &q.pk,
            ahv: &q.ahv,
        };
        people.push(person_cfg(plan, r, ix, 1, p2.birth, &partner)?);
    }
    Ok(people)
}

/// Entered income, pension fund and AHV of one person.
struct PersonInput<'p> {
    income: &'p crate::model::Series,
    income_ends: bool,
    pk: &'p crate::model::PensionFund,
    ahv: &'p crate::model::Ahv,
}

fn person_cfg(
    plan: &Plan,
    r: &Resolver,
    ix: &Indexation,
    index: usize,
    birth: YearMonth,
    input: &PersonInput,
) -> Result<PersonCfg> {
    let curve = |s: &crate::model::Series| Curve::compile(s, r);
    let (pk, ahv) = (input.pk, input.ahv);
    let ahv_at = r.resolve(&ahv.at)?;
    // #236: the person's own milestone «Bezug Pensionskasse» (`retire`, `retire2`)
    let income_end = if input.income_ends {
        Some(r.milestone(crate::model::person_milestones(index).0)?)
    } else {
        None
    };
    // #253: «ohne Pensionskasse» – the entered values stay in the file but count as 0
    // (no capital, contributions, pension or lump sum); the payout date still marks retirement.
    let active = !plan.household.persons.get(index).is_some_and(|p| p.no_pension_fund);
    let zero_if_off = |v: f64| if active { v } else { 0.0 };
    Ok(PersonCfg {
        birth,
        income: curve(input.income)?,
        income_indexed: ix.income[index],
        income_end,
        pk_contribution: if active {
            curve(&pk.contribution)?
        } else {
            Curve::constant(0.0)
        },
        pk_contribution_indexed: ix.pk_contribution[index],
        pk_interest: curve(&pk.interest)?,
        pk_capital: zero_if_off(pk.capital),
        pk_lumpsum: zero_if_off(pk.lumpsum),
        pk_conversion: zero_if_off(pk.conversion),
        pk_at: r.resolve(&pk.at)?,
        ahv: crate::ahv::Person::new(birth, ahv.monthly, ahv_at, ix.ahv[index]),
    })
}

impl CareHomes {
    /// #271: care home per person; the household's housing ends once everyone lives in a care home.
    fn compile(plan: &Plan, r: &Resolver, ix: &Indexation, people: usize, start: YearMonth) -> Result<Self> {
        let mut care = vec![];
        let mut care_sell = false;
        for (i, p) in plan.household.persons.iter().take(people).enumerate() {
            if let Some(c) = &p.care_home {
                if let Some(entry) = c.entry(p.birth, r)? {
                    care.push((entry, c.monthly, i, ix.care[i]));
                    care_sell |= c.sell;
                }
            }
        }
        let all_in_care = (care.len() == people)
            .then(|| care.iter().map(|c| c.0).max())
            .flatten()
            .map(|m| m.max(start));
        let care_sale = all_in_care.filter(|_| care_sell && !plan.realestate.never_sell);
        Ok(CareHomes {
            care,
            all_in_care,
            care_sale,
        })
    }
}

impl TaxRules {
    fn compile(plan: &Plan, r: &Resolver, people: usize, care: bool) -> Result<Self> {
        // #250: taxes for married couples also for a single person (plans with the marker `marriedNoted`).
        let couple = plan.household.married && (people > 1 || plan.household.married_noted);
        let mut taxes = plan.taxes.clone();
        if let (true, Some(c)) = (couple, &plan.taxes.couple) {
            taxes.income = c.income.clone();
            taxes.wealth = c.wealth.clone();
            taxes.capital = c.capital.clone();
        }
        let locations = compile_locations(plan, r, couple)?;
        let gain_rules = compile_gain_rules(plan, &locations)?;
        let deductions = compile_deductions(plan, r, &locations)?;
        // #230: one-off deductions per tax year (several in the same year are added).
        let one_off = per_tax_year(plan.taxes.one_off_deductions.iter().map(|d| (d.year, d.amount)));
        let wealth_deductions = compile_wealth_deductions(plan, r)?;
        let one_off_wealth = per_tax_year(plan.taxes.one_off_wealth_deductions.iter().map(|d| (d.year, d.amount)));
        let tax_values =
            plan.realestate.properties.iter().any(|p| {
                p.status != PropertyStatus::Rent && (p.tax_value.is_some() || plan.realestate.default_tax_value)
            });
        let tax_basis = !locations.is_empty()
            || plan.taxes.deductions.is_some()
            || plan.taxes.deduct_pillar3a
            || !one_off.is_empty()
            || !plan.taxes.wealth_deductions.is_empty()
            || !one_off_wealth.is_empty()
            || tax_values
            || care;
        let persons = &plan.household.persons;
        Ok(TaxRules {
            taxes,
            locations,
            gain_rules,
            deductions,
            one_off,
            wealth_deductions,
            one_off_wealth,
            deduct_pillar3a: plan.taxes.deduct_pillar3a,
            pillar3a_max: plan.limits.pillar3a_max,
            pillar3a_large: [0, 1].map(|i| persons.get(i).is_some_and(|p| p.no_pension_fund)),
            pillar3a_max_large: plan.limits.pillar3a_max_large,
            tax_basis,
            tax_values,
        })
    }
}

/// #63: Mode «Wohnort»: tariffs and deductions for married couples with a second person and `household.married`.
/// #151: further places of residence from their point in time (stable order: for the same month the later row).
fn compile_locations(plan: &Plan, r: &Resolver, couple: bool) -> Result<Vec<CLocation>> {
    match plan.taxes.mode {
        crate::model::TaxMode::Own => Ok(vec![]),
        crate::model::TaxMode::Location => {
            let data = crate::taxdata::builtin();
            let first = plan.taxes.location.clone().unwrap_or_default();
            let mut out = vec![CLocation {
                from: i32::MIN,
                resolved: data.resolve(&first, couple)?,
                place: first,
            }];
            for row in &plan.taxes.relocations {
                if let Some(m) = r.resolve(&row.from)? {
                    out.push(CLocation {
                        from: m.0,
                        resolved: data.resolve(&row.place, couple)?,
                        place: row.place.clone(),
                    });
                }
            }
            out.sort_by_key(|l| l.from);
            Ok(out)
        }
    }
}

/// #65: Mode «Wohnort» without own rules: rule set of the canton in which the property lies.
/// #151: per place of residence (canton of the property if empty, multiplier of the municipality).
fn compile_gain_rules(plan: &Plan, locations: &[CLocation]) -> Result<Vec<Vec<GainRule>>> {
    let canton_rules = plan.taxes.mode == crate::model::TaxMode::Location && !plan.taxes.property_gain_own;
    plan.realestate
        .properties
        .iter()
        .map(|p| {
            // Rented properties are never sold; their canton does not matter.
            if canton_rules && p.status != crate::model::PropertyStatus::Rent {
                locations
                    .iter()
                    .map(|l| {
                        let (def, multiplier) =
                            crate::taxdata::builtin().property_gain(&l.place, p.canton.as_deref())?;
                        Ok(GainRule {
                            def: Some(def),
                            multiplier,
                            months: true,
                        })
                    })
                    .collect::<Result<Vec<_>>>()
            } else {
                Ok(vec![GainRule {
                    def: plan.taxes.property_gain.clone(),
                    multiplier: plan.taxes.multiplier,
                    months: false,
                }])
            }
        })
        .collect()
}

/// #131: Without rows as before: in the mode «Wohnort» the proposal of the canton throughout, otherwise none.
fn compile_deductions(plan: &Plan, r: &Resolver, locations: &[CLocation]) -> Result<Vec<CDeduction>> {
    Ok(match &plan.taxes.deductions {
        Some(rows) => {
            let mut out = Vec::with_capacity(rows.len());
            for d in rows {
                if let Some(m) = r.resolve(&d.from)? {
                    out.push(CDeduction {
                        from: m.0,
                        kind: d.kind,
                        amount: d.amount,
                        rate: d.rate,
                        extra: d.extra,
                        tax_bill: d.tax_bill,
                    });
                }
            }
            // Sort stably: for the same month the later row applies.
            out.sort_by_key(|d| d.from);
            out
        }
        None if !locations.is_empty() => vec![CDeduction {
            from: i32::MIN,
            kind: crate::model::DeductionKind::Canton,
            amount: 0.0,
            rate: 0.0,
            extra: 0.0,
            tax_bill: None,
        }],
        None => vec![],
    })
}

/// Amounts per tax year in the order of their first year (#230, #231: several in the same year are added).
fn per_tax_year(rows: impl Iterator<Item = (i32, f64)>) -> Vec<(i32, f64)> {
    let mut out: Vec<(i32, f64)> = Vec::new();
    for (year, amount) in rows {
        match out.iter_mut().find(|(y, _)| *y == year) {
            Some((_, a)) => *a += amount,
            None => out.push((year, amount)),
        }
    }
    out
}

/// #231: deductions from wealth: rows sorted by month (stably: for the same month the later row applies).
fn compile_wealth_deductions(plan: &Plan, r: &Resolver) -> Result<Vec<(i32, f64)>> {
    let mut out = Vec::with_capacity(plan.taxes.wealth_deductions.len());
    for d in &plan.taxes.wealth_deductions {
        if let Some(m) = r.resolve(&d.from)? {
            out.push((m.0, d.amount));
        }
    }
    out.sort_by_key(|d| d.0);
    Ok(out)
}

/// Pillar 3a: one account per person (empty if not given), so indirect amortization always has a target.
fn compile_accounts(plan: &Plan, people: &[PersonCfg], ix: &Indexation, start: YearMonth) -> Vec<CAccount> {
    plan.household
        .persons
        .iter()
        .take(people.len())
        .enumerate()
        .map(|(i, person)| {
            let who = if people.len() > 1 {
                crate::message::arg(&msg!(suffix_name, name = person.name))
            } else {
                crate::message::Arg::Null
            };
            let earning = |m: YearMonth| {
                let p = &people[i];
                !p.income_end.is_some_and(|e| m >= e) && p.income.at(m) > 0.0
            };
            let end = Some(crate::model::pillar3a_end(person.birth, earning));
            let max = if person.no_pension_fund {
                plan.limits.pillar3a_max_large
            } else {
                plan.limits.pillar3a_max
            };
            match plan.pillar3a.iter().enumerate().find(|(_, a)| a.person == person.id) {
                None => CAccount {
                    who,
                    end,
                    max,
                    person: person.id.clone(),
                    ..Default::default()
                },
                Some((j, a)) => CAccount {
                    who,
                    person: person.id.clone(),
                    balance: a.balance,
                    rate_m: crate::market::monthly(a.rate),
                    contribution_m: a.contribution / 12.0,
                    indexed: ix.pillar3a[j],
                    max,
                    payouts: vec![],
                    end,
                    rest_repay: a.usage == PayoutUse::Repay,
                    tranches: vec![],
                }
                .with_payouts(a, person.birth, start),
            }
        })
        .collect()
}

impl CAccount {
    /// #55: Planned payouts (point in time as a date or as the age of the account holder) and tranches.
    fn with_payouts(mut self, a: &crate::model::Pillar3aAccount, birth: YearMonth, start: YearMonth) -> Self {
        let mut payouts: Vec<_> = a
            .payouts
            .iter()
            .enumerate()
            .filter_map(|(j, x)| {
                Some((
                    x.month(Some(birth))?.max(start),
                    x.amount,
                    x.usage == PayoutUse::Repay,
                    j,
                ))
            })
            .collect();
        payouts.sort_by_key(|x| (x.0, x.3));
        // #300/AK5: with tranches the payout plan is locked; #301: early withdrawals for home
        // ownership before the earliest ordinary payout (#341: 5 years before the reference age) still
        // apply.
        let tranches: Vec<YearMonth> = match a.tranches_on() {
            Some(t) => {
                let early = |j: usize, m: YearMonth| {
                    a.payouts[j].usage.allows_early() && m < crate::model::pillar3a_earliest(birth)
                };
                payouts.retain(|x| early(x.3, x.0));
                (0..t.count).map(|n| t.month(birth, n)).collect()
            }
            None => vec![],
        };
        self.payouts = payouts;
        self.tranches = tranches;
        self
    }
}

#[allow(clippy::too_many_lines, reason = "existing before #320, list in #315")]
pub(super) fn compile_property(
    p: &Property,
    ix: &PropertyIndexation,
    plan: &Plan,
    r: &Resolver,
    end: YearMonth,
) -> Result<CProp> {
    // #273: the default share of the market value for properties without an own tax value (new plans)
    let default_tax_value =
        plan.realestate.default_tax_value && p.tax_value.is_none() && p.status != PropertyStatus::Rent;
    let res = |t: &Option<crate::time::TimeRef>| -> Result<Option<YearMonth>> {
        Ok(match t {
            Some(t) => r.resolve(t)?,
            None => None,
        })
    };
    let buy = res(&p.buy)?;
    // #196: With «Immobilien nie verkaufen» the planned sale is dropped; the mortgage runs until the end.
    let sell = if plan.realestate.never_sell {
        None
    } else {
        res(&p.sell)?
    };
    let mut tranches = vec![];
    if p.status != PropertyStatus::Rent {
        if let Some(mg) = &p.mortgage {
            let limit = match p.status {
                PropertyStatus::Owned => sell.map_or(end.plus(1), |s| s.min(end.plus(1))),
                _ => end.plus(1),
            };
            for t in &mg.tranches {
                let first = match p.status {
                    PropertyStatus::Owned => t
                        .start
                        .ok_or_else(|| Error::Invalid(msg!(tranche_period_start_missing, name = p.name)))?,
                    _ => match buy {
                        Some(b) => b,
                        None => continue,
                    },
                };
                let mut c = schedule(t, first, limit);
                c.account = account_of(t, plan);
                tranches.push(c);
            }
        }
    }
    let trigger = |t: &Option<crate::time::TimeRef>| -> Result<Trigger> {
        let Some(t) = t else { return Ok(Trigger::None) };
        if t.is_after_sale() {
            return Ok(Trigger::LastSale);
        }
        match t.sale_of() {
            None => Ok(Trigger::None),
            Some(id) => plan
                .realestate
                .properties
                .iter()
                .position(|q| q.id.as_deref() == Some(id))
                .map(Trigger::SaleOf)
                .ok_or_else(|| Error::Invalid(msg!(property_reference_missing, name = p.name, id = id))),
        }
    };
    Ok(CProp {
        buy_trigger: if p.status == PropertyStatus::Planned {
            trigger(&p.buy)?
        } else {
            Trigger::None
        },
        rent_trigger: if p.status == PropertyStatus::Rent {
            trigger(&p.from)?
        } else {
            Trigger::None
        },
        max_loan: p
            .mortgage
            .as_ref()
            .is_some_and(|m| m.amount_mode == AmountMode::MaxLoan),
        tranche_defs: p.mortgage.as_ref().map_or(vec![], |m| m.tranches.clone()),
        name: p.name.clone(),
        status: p.status,
        price: p.price,
        bought: p.bought,
        worth: p.worth.unwrap_or(p.price),
        tax_ratio: match (p.status, p.tax_value) {
            (PropertyStatus::Owned, Some(t)) => t.ratio(p.worth.unwrap_or(p.price)),
            (PropertyStatus::Planned, Some(t)) => t.ratio(p.price),
            (_, None) if default_tax_value => DEFAULT_TAX_VALUE_RATE,
            _ => 1.0,
        },
        has_tax_value: p.status != PropertyStatus::Rent && (p.tax_value.is_some() || default_tax_value),
        default_tax_value,
        infl_value: ix.value,
        infl_fix_costs: ix.fix_costs,
        infl_rent: ix.rent,
        fix_costs: p.fix_costs,
        buy,
        sell,
        rent_from: res(&p.from)?,
        rent_until: res(&p.until)?,
        rent: p.rent.unwrap_or(0.0),
        tranches,
    })
}

/// Person (index) whose pillar 3a receives a tranche's indirect amortization; if not given, the first person.
pub(super) fn account_of(t: &Tranche, plan: &Plan) -> usize {
    t.pillar3a
        .as_deref()
        .and_then(|id| plan.household.persons.iter().position(|p| p.id == id))
        .unwrap_or(0)
        .min(1)
}

/// Periods of a tranche from `first` until before `limit`; after the last defined period the mortgage is
/// renewed (`renew`) or the remaining debt is repaid at the end (`repay`).
pub(super) fn schedule(t: &crate::model::Tranche, first: YearMonth, limit: YearMonth) -> CTranche {
    let mut periods = vec![];
    let mut m = first;
    let mut i = 0;
    while m < limit && !t.periods.is_empty() && i < 1000 {
        if i >= t.periods.len() && t.after == AfterLast::Repay {
            break;
        }
        let d = &t.periods[i.min(t.periods.len() - 1)];
        let end = m.plus(((d.term * 12.0).round() as i32).max(1));
        periods.push(SPeriod {
            start: m,
            end,
            index: i,
            kind: d.kind,
            rate: d.rate,
            margin: d.margin,
            amort_q: d.amort,
            direct: d.amort_mode == AmortMode::Direct,
        });
        m = end;
        i += 1;
    }
    let repay_at = match (t.after, periods.last()) {
        (AfterLast::Repay, Some(last)) if last.end < limit => Some(last.end),
        _ => None,
    };
    CTranche {
        name: t.name.clone(),
        amount: t.amount,
        periods,
        repay_at,
        account: 0,
    }
}
