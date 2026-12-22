//! The eight immutable claim limits (ADR-GUARD-01). No caller can turn one on.

use crate::gaterec::json::Json;
use crate::refusal::RefusalCode;

/// Execution mode controls effects; it does not determine observation origin (ADR-CLAIM-09).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionMode {
    /// Synthetic execution.
    Sim,
    /// Replayed records of an earlier period.
    Replay,
    /// Read-only observation of real processes.
    Shadow,
    /// Real use; this type supplies no permission to perform an effect.
    Real,
}

/// Type-level `#[sim_only]` boundary carrier (plan §11.6–§11.7, `G-STACK-1`, `GATE-STACK-01`).
///
/// Any attempt to serialize a [`SimOnly`] value outside [`ExecutionMode::Sim`] (including `Shadow`, `Real`,
/// or `Replay`) refuses `FCONC-REF-401` (`TypedVerdictForbidden`, exit 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SimOnly<T>(T);

impl<T> SimOnly<T> {
    /// Wraps a simulation-only value so it cannot be serialized outside `Sim`.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    /// Borrows the inner simulation-only value for in-memory simulation logic.
    #[must_use]
    pub const fn get(&self) -> &T {
        &self.0
    }

    /// Serializes the wrapped value if and only if `mode == ExecutionMode::Sim`.
    ///
    /// # Errors
    /// Refuses [`RefusalCode::TypedVerdictForbidden`] (`FCONC-REF-401`, exit 3) in `Shadow`, `Real`, and `Replay`.
    pub fn serialize_for_world<F>(&self, mode: ExecutionMode, encode: F) -> Result<Json, RefusalCode>
    where
        F: FnOnce(&T) -> Json,
    {
        match mode {
            ExecutionMode::Sim => Ok(encode(&self.0)),
            ExecutionMode::Replay | ExecutionMode::Shadow | ExecutionMode::Real => {
                Err(RefusalCode::TypedVerdictForbidden)
            }
        }
    }
}

/// Mechanical simulation-only gate state carrier (`GATE-STACK-01`, `G-STACK-1`).
///
/// Always wrapped in [`SimOnly`] when crossing a serialization boundary so it can never be emitted in `Shadow` or `Real`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SimGateState {
    /// Gate is open in the simulated world.
    Open,
    /// Gate is held in the simulated world.
    Held,
    /// Gate is closed in the simulated world.
    Closed,
}

impl SimGateState {
    /// Wire label used strictly inside `Sim` envelopes.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Held => "Held",
            Self::Closed => "Closed",
        }
    }

    /// Serializes this gate state inside a `Sim` world via [`SimOnly::serialize_for_world`].
    ///
    /// # Errors
    /// Refuses [`RefusalCode::TypedVerdictForbidden`] (`FCONC-REF-401`, exit 3) outside `Sim`.
    pub fn serialize_sim_only(state: SimOnly<Self>, mode: ExecutionMode) -> Result<Json, RefusalCode> {
        state.serialize_for_world(mode, |s| {
            Json::obj(vec![("sim_only", Json::Bool(true)), ("gate_state", Json::str(s.as_str()))])
        })
    }
}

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

    #[test]
    fn sim_only_serializes_in_sim_and_refuses_401_in_shadow_real_and_replay() {
        let state = SimOnly::new(SimGateState::Held);
        assert_eq!(*state.get(), SimGateState::Held);
        let sim_json = SimGateState::serialize_sim_only(state, ExecutionMode::Sim).unwrap();
        assert_eq!(sim_json.get("sim_only"), Some(&Json::Bool(true)));
        assert_eq!(sim_json.get("gate_state"), Some(&Json::str("Held")));

        for mode in [ExecutionMode::Shadow, ExecutionMode::Real, ExecutionMode::Replay] {
            let err = SimGateState::serialize_sim_only(state, mode).unwrap_err();
            assert_eq!(err, RefusalCode::TypedVerdictForbidden);
            assert_eq!(err.number(), 401);
            assert_eq!(err.exit(), 3);
        }
    }
}
