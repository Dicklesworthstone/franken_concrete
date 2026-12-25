//! The generated refusal enum (`fconc-core::refusal`, from `registries/refusals.toml`): its invariants, and known
//! answers for codes the plan pins (315 and 508 exit 9; 240 partial-recoverable; the xtask codes 530–533).

use fconc_core::refusal::{EffectState, RETIRED, RefusalCode};

#[test]
fn every_code_round_trips_and_is_in_order() {
    let mut last = 0;
    for c in RefusalCode::ALL {
        assert_eq!(RefusalCode::from_number(c.number()), Some(c), "{c}");
        assert!(c.number() > last, "{c} out of order");
        last = c.number();
        assert!(!RETIRED.contains(&c.number()), "{c} is both active and retired");
    }
    for n in RETIRED {
        assert_eq!(RefusalCode::from_number(n), None, "retired {n} must not decode");
    }
    assert_eq!(RefusalCode::from_number(999), None);
    assert_eq!(RefusalCode::ALL.len(), 419);
}

#[test]
fn exits_and_effect_states_follow_the_rules() {
    for c in RefusalCode::ALL {
        assert!((2..=9).contains(&c.exit()), "{c}: exit {} is not a refusal exit (never 0 or 1)", c.exit());
        assert_eq!(c.exit() == 9, c.effect_state() == EffectState::EffectUnknown, "{c}: exit 9 iff EffectUnknown");
        assert!(c.meaning().len() > 8, "{c} does not say when it is refused");
        if let Some(f) = c.fix_cmd() {
            assert!(f.starts_with("fconc "), "{c}: {f}");
        }
    }
    let unknown: Vec<u16> = RefusalCode::ALL
        .iter()
        .filter(|c| c.effect_state() == EffectState::EffectUnknown)
        .map(|c| c.number())
        .collect();
    assert_eq!(unknown, [315, 508]);
    let partial: Vec<u16> = RefusalCode::ALL
        .iter()
        .filter(|c| c.effect_state() == EffectState::PartialRecoverable)
        .map(|c| c.number())
        .collect();
    assert_eq!(partial, [240], "ADR-GUARD-04: every P2 code is NoEffect except 240");
    assert_eq!(EffectState::EffectUnknown.wire(), "unknown");
}

#[test]
fn known_answers() {
    let r = RefusalCode::ResendRefused;
    assert_eq!((r.number(), r.exit(), r.effect_state()), (315, 9, EffectState::EffectUnknown));
    assert_eq!(r.fix_cmd(), Some("fconc effect reconcile <key>"));
    assert_eq!(r.to_string(), "FCONC-REF-315");
    assert_eq!(r.meaning(), "an earlier outcome is unknown; effect state unknown");
    let p = RefusalCode::InterruptedPublishUnrecovered;
    assert_eq!(
        (p.number(), p.exit(), p.effect_state(), p.fix_cmd()),
        (240, 6, EffectState::PartialRecoverable, Some("fconc ledger recover"))
    );
    for (c, n, name, exit) in [
        (RefusalCode::CrateCapExceeded, 530, "CrateCapExceeded", 8),
        (RefusalCode::ContractIncomplete, 531, "ContractIncomplete", 8),
        (RefusalCode::LayerViolation, 532, "LayerViolation", 8),
        (RefusalCode::WipAlarm, 533, "WipAlarm", 4),
    ] {
        assert_eq!((c.number(), c.name(), c.exit()), (n, name, exit));
        assert_eq!(c.section(), "§31.8");
    }
    assert_eq!(RefusalCode::LoadPastSpecAge.number(), 101);
}
