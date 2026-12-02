//! Views of the plan for the preview: AHV and pillar 3a (#319).

use super::*;

/// #191: AHV pension of one person in the editor (preview): entered pension at the reference age, rate and the
/// adjusted pension the simulation computes with; for married couples the capped share once both pensions run.
/// Amounts in prices of the start.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AhvView {
    /// Index of the person (0 = first person).
    pub person: usize,
    pub entered: f64,
    /// Reduction (negative) or supplement for the payout before or after the reference age.
    pub rate: f64,
    /// Monthly pension the simulation computes with.
    pub monthly: f64,
    pub start: Option<YearMonth>,
    /// Married couples: month from which both are entitled (payout or reference age) and the pensions at 65 together
    /// exceed the cap.
    pub capped_from: Option<YearMonth>,
    /// Married couples: pension of this person after the cap and the reduction or supplement, once every early payout
    /// and deferral is over (#191, leaflet 3.04).
    pub capped: Option<f64>,
}

/// #191: The AHV pensions per person as the simulation computes with them (see [`AhvView`]); also for a plan with
/// errors elsewhere, as long as the payouts can be resolved (otherwise empty). Without inflation.
pub fn ahv_view(plan: &Plan) -> Vec<AhvView> {
    let Ok(r) = Resolver::new(plan) else {
        return vec![];
    };
    let persons = &plan.household.persons;
    let mut list = vec![(persons.first(), &plan.pension.ahv)];
    if let (Some(q), Some(p2)) = (&plan.partner, persons.get(1)) {
        list.push((Some(p2), &q.ahv));
    }
    let mut people = vec![];
    for (p, ahv) in list {
        let (Some(p), Ok(at)) = (p, r.resolve(&ahv.at)) else {
            return vec![];
        };
        people.push(crate::ahv::Person::new(p.birth, ahv.monthly, at, false));
    }
    let married = people.len() > 1 && plan.household.married;
    let cap = married.then_some(plan.household.ahv_couple_cap);
    // From the month both are entitled; the amounts once every early payout and deferral is over.
    let both = married
        .then(|| people.iter().map(|p| p.entitled_from()).collect::<Option<Vec<_>>>())
        .flatten()
        .and_then(|v| v.into_iter().max());
    let first = people.iter().filter_map(|p| p.entitled_from()).min();
    let last = people.iter().filter_map(|p| p.at.map(|a| a.max(p.reference))).max();
    let mut finals = vec![None; people.len()];
    if let (Some(from), Some(to)) = (first, last.max(both)) {
        let mut calc = crate::ahv::Calc::new(people.clone(), cap);
        // bounded (extreme dates in a plan): at most 100 years of months
        for k in 0..=from.until(to).clamp(0, 1200) {
            calc.step(from.plus(k), k == 0);
        }
        for (i, f) in finals.iter_mut().enumerate() {
            *f = Some(calc.paid(i));
        }
    }
    let capped = both.filter(|_| people.iter().map(|p| p.entered).sum::<f64>() > plan.household.ahv_couple_cap);
    people
        .iter()
        .enumerate()
        .map(|(i, p)| AhvView {
            person: i,
            entered: p.entered,
            rate: p.rate(),
            monthly: crate::ahv::adjusted(p.entered, p.offset()),
            start: p.at,
            capped_from: capped,
            capped: capped.and(finals[i]),
        })
        .collect()
}

/// Pillar 3a of one account in the preview (#55).
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pillar3aView {
    pub person: String,
    /// Balance of every month from the simulation start before that month's payouts, up to the end of the pillar 3a.
    pub balances: Vec<f64>,
    pub payouts: Vec<Pillar3aPayoutView>,
    /// Payout of the remainder at the end of the pillar 3a (#341).
    pub rest: Option<Pillar3aRest>,
    /// #341: End of the pillar 3a (reference age, with earned income up to 5 years later), also after the end of the
    /// plan: end of contributions and of indirect amortization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<YearMonth>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pillar3aPayoutView {
    /// Row in the payout plan of the plan.
    pub index: usize,
    pub month: YearMonth,
    pub before: f64,
    pub paid: f64,
    pub after: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pillar3aRest {
    pub month: YearMonth,
    pub amount: f64,
}
