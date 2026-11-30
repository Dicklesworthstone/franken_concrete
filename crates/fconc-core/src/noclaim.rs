//! The eight immutable claim limits (ADR-GUARD-01). No caller can turn one on.

use crate::gaterec::json::Json;
use crate::refusal::RefusalCode;

/// A zero-sized value whose only encoding has eight false flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct NoClaimFlags;

impl NoClaimFlags {
    /// The single literal site for the flag names, in normative wire order.
    pub const NAMES: [&'static str; 8] = [
        "reserve_disclosure_claim",
        "execution_authorized",
        "regulatory_compliance_claim",
        "structural_signoff",
        "mix_acceptance_claim",
        "source_qualification_claim",
        "epd_verification_claim",
        "competition_law_clearance_claim",
    ];

    /// Serialize the immutable limits. No execution path reads these as permissions.
    #[must_use]
    pub fn to_json(self) -> Json {
        Json::obj(Self::NAMES.into_iter().map(|name| (name, Json::Bool(false))).collect())
    }

    /// Refuse missing, extra, repeated, non-boolean or true flags.
    pub fn verify(value: &Json) -> Result<Self, RefusalCode> {
        let valid = matches!(value, Json::Obj(fields) if fields.len() == Self::NAMES.len()
            && Self::NAMES.iter().all(|name|
                fields.iter().filter(|(key, _)| key == name).count() == 1
                && value.get(name) == Some(&Json::Bool(false))));
        if valid { Ok(Self) } else { Err(RefusalCode::from_number(400).expect("registered claim-limit refusal")) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_have_no_state_and_every_missing_or_true_flag_refuses() {
        assert_eq!(std::mem::size_of::<NoClaimFlags>(), 0);
        assert_eq!(NoClaimFlags::verify(&NoClaimFlags.to_json()), Ok(NoClaimFlags));
        let Json::Obj(fields) = NoClaimFlags.to_json() else { unreachable!() };
        for i in 0..fields.len() {
            let mut changed = fields.clone();
            changed[i].1 = Json::Bool(true);
            assert_eq!(NoClaimFlags::verify(&Json::Obj(changed)).unwrap_err().exit(), 8);
            let mut missing = fields.clone();
            missing.remove(i);
            assert_eq!(NoClaimFlags::verify(&Json::Obj(missing)).unwrap_err().exit(), 8);
        }
        let mut duplicate = fields.clone();
        duplicate[1] = duplicate[0].clone();
        assert!(NoClaimFlags::verify(&Json::Obj(duplicate)).is_err());
    }
}
