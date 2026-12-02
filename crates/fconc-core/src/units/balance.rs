//! Distinct physical and accounting balance kinds (ADR-CONS-01).
//!
//! Species amounts count moles of molecules; elements count moles of atoms. They are not
//! interchangeable mass or volume quantities. Formulas and reaction rows are validated by
//! the ledger conservation engine. These identities are shared by its callers.

use super::HeatingValue;

/// An element supported by the initial cement, concrete, fuel and water vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Element {
    /// Hydrogen.
    H,
    /// Carbon.
    C,
    /// Nitrogen.
    N,
    /// Oxygen.
    O,
    /// Sodium.
    Na,
    /// Magnesium.
    Mg,
    /// Aluminium.
    Al,
    /// Silicon.
    Si,
    /// Phosphorus.
    P,
    /// Sulfur.
    S,
    /// Chlorine.
    Cl,
    /// Potassium.
    K,
    /// Calcium.
    Ca,
    /// Iron.
    Fe,
}

impl Element {
    /// The canonical chemical symbol; capitalization is significant.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::H => "H",
            Self::C => "C",
            Self::N => "N",
            Self::O => "O",
            Self::Na => "Na",
            Self::Mg => "Mg",
            Self::Al => "Al",
            Self::Si => "Si",
            Self::P => "P",
            Self::S => "S",
            Self::Cl => "Cl",
            Self::K => "K",
            Self::Ca => "Ca",
            Self::Fe => "Fe",
        }
    }

    /// Parse one supported canonical symbol without case folding.
    pub fn from_symbol(value: &str) -> Option<Self> {
        Some(match value {
            "H" => Self::H,
            "C" => Self::C,
            "N" => Self::N,
            "O" => Self::O,
            "Na" => Self::Na,
            "Mg" => Self::Mg,
            "Al" => Self::Al,
            "Si" => Self::Si,
            "P" => Self::P,
            "S" => Self::S,
            "Cl" => Self::Cl,
            "K" => Self::K,
            "Ca" => Self::Ca,
            "Fe" => Self::Fe,
            _ => return None,
        })
    }
}

/// A balance's semantics. No scalar residual substitutes for these distinct checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BalanceKind {
    /// Atomic inventory has no production term.
    Element(Element),
    /// Species production/consumption requires registered reaction extents.
    Species(String),
    /// Energy uses one declared heating-value convention.
    Energy(HeatingValue),
    /// An explicit quantity identity, not a conserved volume.
    QuantityReconciliation,
    /// Equal debits and credits on one money basis.
    JournalEntry,
    /// Arithmetic evidence, never a physical flow or stock.
    Quantization,
}
