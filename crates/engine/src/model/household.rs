//! Household and persons: persons, partner, care home, milestones, pension fund, AHV, income and spending (#398:
//! module of `model`).

use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Household {
    /// First person = main person (`pension`, `flows.income`), second person = `partner`.
    pub persons: Vec<Person>,
    /// Married: rules for couples (AHV cap, tax tables for married couples).
    #[serde(default = "yes")]
    pub married: bool,
    /// #250: `married` also applies to a single person (taxes for married couples). Marker of [`crate::upgrade`]:
    /// older plans held `married` = true for one person without effect; they are taken over as single.
    #[serde(default, skip_serializing_if = "is_false")]
    pub married_noted: bool,
    /// Cap on the two AHV pensions together per month (150 % of the maximum pension).
    #[serde(default = "default_couple_cap")]
    pub ahv_couple_cap: f64,
}

fn yes() -> bool {
    true
}
/// 150 % of the AHV maximum pension of 2 520 CHF (as of 2025).
fn default_couple_cap() -> f64 {
    3780.0
}

/// Income and pension of the second person; ages refer to `household.persons[1]`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Partner {
    /// Net earned income per month (taxable).
    #[serde(default)]
    pub income: Series,
    /// #58/#306: Earned income rises with inflation (amounts in prices of the simulation start); `false`: nominal.
    /// Missing: yes with `indexedByDefault`, otherwise no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income_indexed: Option<bool>,
    /// #236: Earned income ends with the person's milestone «Bezug Pensionskasse» (`retire`, `retire2`): from that
    /// month it is 0 whatever the series says. New plans switch it on; missing (older plans): no.
    #[serde(default, skip_serializing_if = "is_false")]
    pub income_ends_at_retirement: bool,
    pub pk: PensionFund,
    pub ahv: Ahv,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub id: String,
    pub name: String,
    pub birth: YearMonth,
    /// #152: Gainfully employed without a pension fund (large pillar 3a): contributions and deduction up to 20 % of the
    /// earned income, at most `limits.pillar3aMaxLarge`. Missing: no.
    #[serde(default, skip_serializing_if = "is_false")]
    pub no_pension_fund: bool,
    /// #271: Care home of the person; missing: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub care_home: Option<CareHome>,
}

/// #271: Care home of a person. From the entry on the person pays the monthly costs. The household's housing costs
/// (rent, property) end only once every person of the household lives in a care home; then, with `sell`, the
/// self-occupied properties are sold in that month (not with «Immobilien nie verkaufen») and no rent «nach Verkauf»
/// starts. For the taxes the costs count as costs of illness (see [`crate::sim`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CareHome {
    /// Entry as the age of the person (decimal years, 85.5 = 85 years 6 months); either this or `at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<f64>,
    /// Entry as a date `"YYYY-MM"` or a milestone; either this or `age`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<TimeRef>,
    /// Costs per month in prices at the simulation start; they rise with inflation.
    pub monthly: f64,
    /// #306: The costs rise with inflation; `false`: nominal, without inflation (exception). Missing: yes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexed: Option<bool>,
    /// Sell the self-occupied properties at the entry (couples: once both persons live in a care home).
    #[serde(default, skip_serializing_if = "is_false")]
    pub sell: bool,
}

impl CareHome {
    /// Month of the entry of a person born in `birth`; `None` with neither age nor point in time or with «nie».
    pub fn entry(&self, birth: YearMonth, r: &crate::resolve::Resolver) -> crate::Result<Option<YearMonth>> {
        match (&self.at, self.age) {
            (Some(at), _) => r.resolve(at),
            (None, Some(years)) => Ok(Some(birth.plus((years * 12.0).round() as i32))),
            (None, None) => Ok(None),
        }
    }
}

/// German name of the milestone `retire` as older plans stored it (formerly «Pensionierung», #51); only for the
/// upgrade, the engine names it in English (#176).
pub const PK_NAME: &str = "Bezug Pensionskasse";
/// German name of the milestone `ahv` as older plans stored it (upgrade only).
pub const AHV_NAME: &str = "AHV-Bezug";

/// Fixed milestones of a person (#51): ids for «Bezug Pensionskasse» and «AHV-Bezug». First person `retire`
/// and `ahv`, second person `retire2` and `ahv2`. They always exist and cannot be deleted.
pub fn person_milestones(index: usize) -> (&'static str, &'static str) {
    if index == 0 {
        ("retire", "ahv")
    } else {
        ("retire2", "ahv2")
    }
}

/// German name of a fixed milestone of person `index` as older plans stored it (second person with a suffix;
/// upgrade only).
pub fn person_milestone_name(base: &str, index: usize) -> String {
    if index == 0 {
        base.to_string()
    } else {
        format!("{base} Person 2")
    }
}

/// German name of the milestone `start` as older plans stored it (upgrade only).
pub const START_NAME: &str = "Simulationsstart";
/// German name of the milestone `end` as older plans stored it (upgrade only).
pub const END_NAME: &str = "Simulationsende";

/// #170: German default name of a fixed milestone as older plans stored it (`start`, `end`, `retire`, `ahv`,
/// `retire2`, `ahv2`); the upgrade removes it.
pub fn stored_milestone_name(id: &str) -> Option<String> {
    match id {
        "start" => Some(START_NAME.to_string()),
        "end" => Some(END_NAME.to_string()),
        _ => (0..2).find_map(|i| {
            let (pk, ahv) = person_milestones(i);
            (id == pk)
                .then(|| person_milestone_name(PK_NAME, i))
                .or_else(|| (id == ahv).then(|| person_milestone_name(AHV_NAME, i)))
        }),
    }
}

/// #176: Default name of a fixed milestone in the texts of the engine (English, the text of
/// [`fixed_milestone_message`]). Plans store no name for them; the user interface shows the name from its text
/// table by the id.
pub fn fixed_milestone_name(id: &str) -> Option<String> {
    fixed_milestone_message(id).map(|m| m.to_string())
}

/// #171: Name of a fixed milestone as a message (the user interface translates it).
pub fn fixed_milestone_message(id: &str) -> Option<crate::message::Message> {
    Some(match id {
        "start" => msg!(milestone_start),
        "end" => msg!(milestone_end),
        "retire" => msg!(milestone_retire),
        "ahv" => msg!(milestone_ahv),
        "retire2" => msg!(milestone_retire2),
        "ahv2" => msg!(milestone_ahv2),
        _ => return None,
    })
}

/// Named point in time. `start` and `end` must exist.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Milestone {
    pub id: String,
    /// Empty for the fixed milestones (#170): their name comes from the id, see [`Milestone::label`].
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(flatten)]
    pub kind: MilestoneKind,
    #[serde(default, skip_serializing_if = "is_false")]
    pub fixed: bool,
}

impl Milestone {
    /// Name in the texts of the engine: the stored name, for a fixed milestone without a name its default name
    /// (#170, English since #176), otherwise the id.
    pub fn label(&self) -> std::borrow::Cow<'_, str> {
        if !self.name.is_empty() {
            return std::borrow::Cow::Borrowed(&self.name);
        }
        fixed_milestone_name(&self.id).map_or(std::borrow::Cow::Borrowed(self.id.as_str()), std::borrow::Cow::Owned)
    }

    /// #171: Name as a parameter of a message: the name entered, otherwise the fixed name as a message.
    pub fn name_arg(&self) -> crate::message::Arg {
        match fixed_milestone_message(&self.id) {
            Some(m) if self.name.is_empty() => crate::message::arg(&m),
            _ => crate::message::arg(&*self.label()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum MilestoneKind {
    /// Fixes Datum.
    Date { date: YearMonth },
    /// Age of a person (decimal years, 64.5 = 64 years 6 months).
    Age { person: String, years: f64 },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Pension {
    pub pk: PensionFund,
    pub ahv: Ahv,
}

/// Pension fund (2nd pillar).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PensionFund {
    /// Retirement capital at the start of the simulation.
    pub capital: f64,
    /// Point in time of the payout (pension and capital).
    pub at: TimeRef,
    /// Lump-sum share 0..1.
    pub lumpsum: f64,
    /// Conversion rate for the pension share.
    pub conversion: f64,
    /// Contributions per month until the payout.
    #[serde(default)]
    pub contribution: Series,
    /// #306: The contributions rise with inflation (prices of the simulation start); `false`: nominal. Missing: yes
    /// with `indexedByDefault`, otherwise no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contribution_indexed: Option<bool>,
    /// Interest per year, credited in December.
    #[serde(default)]
    pub interest: Series,
}

/// AHV (1st pillar).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Ahv {
    /// Monthly pension at the start of payout.
    pub monthly: f64,
    pub at: TimeRef,
    /// Annual adjustment to inflation (in January); `false`: nominal. #306: Missing: yes with `indexedByDefault`,
    /// otherwise no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexed: Option<bool>,
    /// #190: The plan knows the 13th AHV pension (marker of [`crate::upgrade`] for the note when opening an older
    /// plan; no switch: the simulation always pays the 13th pension from December 2026).
    #[serde(default, skip_serializing_if = "is_false")]
    pub thirteenth_noted: bool,
    /// #191: `monthly` (person and partner) is the pension at the reference age 65; the simulation reduces or increases
    /// it itself (marker of [`crate::upgrade`]; older plans held the already adjusted pension).
    #[serde(default, skip_serializing_if = "is_false")]
    pub reference_age: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Flows {
    /// Net earned income per month (taxable).
    #[serde(default)]
    pub income: Series,
    /// #58/#306: Earned income rises with inflation (amounts in prices of the simulation start); `false`: nominal.
    /// Missing: yes with `indexedByDefault`, otherwise no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income_indexed: Option<bool>,
    /// #236: Earned income ends with the person's milestone «Bezug Pensionskasse» (`retire`, `retire2`): from that
    /// month it is 0 whatever the series says. New plans switch it on; missing (older plans): no.
    #[serde(default, skip_serializing_if = "is_false")]
    pub income_ends_at_retirement: bool,
    /// Living costs per month in prices at the simulation start.
    pub spending: Series,
    /// #306: The living costs rise with inflation; `false`: nominal, without inflation (exception). Missing: yes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spending_indexed: Option<bool>,
    /// #53: Living costs include rent or housing costs. The simulation deducts the housing share
    /// (housing costs in the start month, see [`crate::housing`]) and computes with the simulated housing costs. If the
    /// field is missing (older plans), the living costs apply without housing costs.
    #[serde(default, skip_serializing_if = "is_false")]
    pub spending_includes_housing: bool,
    /// #264: Marker of [`crate::upgrade`]: the housing share contains no amortization. An older plan with
    /// `spending_includes_housing` and without the marker gets its living costs lowered by the amortization of the
    /// start month when it is opened.
    #[serde(default, skip_serializing_if = "is_false")]
    pub amort_excluded: bool,
    /// Factor on the living costs without housing (variation «Ausgaben-Faktor»); missing: 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spending_factor: Option<f64>,
    /// Further inflows per month (not taxable).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub savings: Option<Series>,
    #[serde(default)]
    pub extras: Vec<Extra>,
    /// #306: The one-off amounts are in prices of the simulation start and rise with inflation until their month;
    /// `false`: nominal. Missing: yes with `indexedByDefault`, otherwise no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extras_indexed: Option<bool>,
}

/// One-off amount; positive = inflow.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Extra {
    pub date: YearMonth,
    pub amount: f64,
    #[serde(default)]
    pub label: String,
}
