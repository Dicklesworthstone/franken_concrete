//! Which of two agencies looks after safety at a quarry, a cement plant, a concrete plant or a cement terminal (plan
//! §23.3 ADR-REG-05, §23.5 INV-REG-7, BD-035).
//!
//! The Mine Safety and Health Administration (MSHA) and the Occupational Safety and Health Administration (OSHA) drew
//! their line in an agreement of March 29, 1979. It goes by the work and by the place, so who owns a plant and its
//! industry code are no inputs here ([`NO_FACTS`]). What the agreement leaves open stays open.
//!
//! This is a reading of the agreement and no agency's decision about a site. `tools/twin/agreement_table.py` keeps the
//! agreement's words and a second reading of them, and `tests/jurisdiction.rs` compares the two for every combination of
//! facts.

use crate::refusal::RefusalCode;
use crate::status::{IndeterminateReason, Tri};

/// What people name when they guess the agency, and what says nothing about it.
pub const NO_FACTS: [&str; 6] = ["owner", "operator", "controller", "company", "naics", "sic"];

/// Lets a field about a place pass unless it is one of [`NO_FACTS`].
///
/// # Errors
/// 150 for an owner or an industry code.
pub fn admits(field: &str) -> Result<(), RefusalCode> {
    if NO_FACTS.contains(&field) { Err(RefusalCode::JurisdictionFromOwnerOrNaics) } else { Ok(()) }
}

/// The work that is done at a place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Activity {
    /// Taking stone, clay or sand out of the ground.
    Quarry,
    /// Crushing, grinding or drying what was mined, away from a cement plant or as part of a quarry.
    StoneMill,
    /// Making cement: raw mill, kiln, finish mill, silos and packing.
    CementPlant,
    /// Batching or mixing concrete.
    ConcretePlant,
    /// Storing cement and loading it on, away from the plant that made it.
    CementTerminal,
    /// Work that the agreement does not name.
    Other,
}

impl Activity {
    /// Every kind of work.
    pub const ALL: [Self; 6] =
        [Self::Quarry, Self::StoneMill, Self::CementPlant, Self::ConcretePlant, Self::CementTerminal, Self::Other];

    /// Its word in files.
    #[must_use]
    pub const fn wire(self) -> &'static str {
        match self {
            Self::Quarry => "quarry",
            Self::StoneMill => "stone_mill",
            Self::CementPlant => "cement_plant",
            Self::ConcretePlant => "concrete_plant",
            Self::CementTerminal => "cement_terminal",
            Self::Other => "other",
        }
    }
}

/// On which side of a concrete plant's stockpile of aggregate the work is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    /// Before sand and stone have arrived at the stockpile.
    Before,
    /// After that.
    After,
}

impl Side {
    /// Both sides.
    pub const ALL: [Self; 2] = [Self::Before, Self::After];

    /// Its word in files.
    #[must_use]
    pub const fn wire(self) -> &'static str {
        match self {
            Self::Before => "before_stockpile",
            Self::After => "after_stockpile",
        }
    }
}

/// What is known of a place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Facts {
    /// The work, if it is told.
    pub activity: Option<Activity>,
    /// Whether the place lies on mine property.
    pub on_mine_property: Tri,
    /// The side of the stockpile, for work at a concrete plant; none stands for the plant as a whole.
    pub side: Option<Side>,
}

/// Whose rules on safety at work count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Agency {
    /// The Mine Safety and Health Administration.
    Msha,
    /// The Occupational Safety and Health Administration, or a state's own program under a plan that it approved.
    Osha,
    /// Not decided by these facts and the agreement.
    Indeterminate(IndeterminateReason),
}

/// A clause of the agreement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Clause {
    /// B.6.a: cement plants are MSHA's.
    CementPlant,
    /// B.6.b: concrete batch plants are OSHA's wherever they stand, and so are cement terminals off mine property.
    ConcretePlant,
    /// B.8: who settles a question that the agreement leaves open.
    Doubt,
    /// Appendix A: mining is MSHA's.
    Mining,
    /// Appendix A: so is milling what was mined.
    Milling,
    /// Appendix A: at a concrete plant OSHA begins once the aggregate has arrived at the stockpile.
    Stockpile,
}

impl Clause {
    /// Its name in archive/twin/agreement.json.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::CementPlant => "cement-plant",
            Self::ConcretePlant => "concrete-plant",
            Self::Doubt => "doubt",
            Self::Mining => "mining",
            Self::Milling => "milling",
            Self::Stockpile => "stockpile",
        }
    }
}

/// What the agreement says of a place, and by which clause. No clause stands there if a fact is missing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JurisdictionClaim {
    /// Whose rules count.
    pub agency: Agency,
    /// The clause that says so, or that says who decides.
    pub basis: Option<Clause>,
}

impl JurisdictionClaim {
    /// Whether an agency that somebody names for the place is the right one; none if the agreement leaves it open.
    ///
    /// # Errors
    /// 151 if the facts that decide are missing: then the name rests on nothing.
    pub fn agrees_with(self, named: Agency) -> Result<Option<bool>, RefusalCode> {
        match self.agency {
            Agency::Indeterminate(IndeterminateReason::MissingFacts) => Err(RefusalCode::JurisdictionWithoutBoundary),
            Agency::Indeterminate(_) => Ok(None),
            agency => Ok(Some(agency == named)),
        }
    }
}

/// Reads the agreement for a place.
#[must_use]
pub const fn claim(facts: Facts) -> JurisdictionClaim {
    const MISSING: (Agency, Option<Clause>) = (Agency::Indeterminate(IndeterminateReason::MissingFacts), None);
    const OPEN: (Agency, Option<Clause>) =
        (Agency::Indeterminate(IndeterminateReason::Classification), Some(Clause::Doubt));
    let (agency, basis) = match (facts.activity, facts.side, facts.on_mine_property) {
        (None, _, _) => MISSING,
        (Some(Activity::Quarry), _, _) => (Agency::Msha, Some(Clause::Mining)),
        (Some(Activity::StoneMill), _, _) => (Agency::Msha, Some(Clause::Milling)),
        (Some(Activity::CementPlant), _, _) => (Agency::Msha, Some(Clause::CementPlant)),
        (Some(Activity::ConcretePlant), None, _) => (Agency::Osha, Some(Clause::ConcretePlant)),
        (Some(Activity::ConcretePlant), Some(Side::After), _) => (Agency::Osha, Some(Clause::Stockpile)),
        // OSHA begins at the stockpile. Before it the work is still MSHA's on mine property; elsewhere nothing is said.
        (Some(Activity::ConcretePlant), Some(Side::Before), Tri::Yes) => (Agency::Msha, Some(Clause::Stockpile)),
        (Some(Activity::ConcretePlant), Some(Side::Before), Tri::No) => OPEN,
        (Some(Activity::ConcretePlant), Some(Side::Before), Tri::Indeterminate(_)) => MISSING,
        (Some(Activity::CementTerminal), _, Tri::No) => (Agency::Osha, Some(Clause::ConcretePlant)),
        // Only terminals away from mine property are named.
        (Some(Activity::CementTerminal), _, Tri::Yes) => OPEN,
        (Some(Activity::CementTerminal), _, Tri::Indeterminate(_)) => MISSING,
        (Some(Activity::Other), _, _) => OPEN,
    };
    JurisdictionClaim { agency, basis }
}
