//! Typed ID allocation and canonical persistence.

use fconc_core::blake3::hash_bytes;
use fconc_core::ids::{CementLot, IdError, IdMint, LotId, MixVersionId, Plant, PlantId, Sample, Source};
use fconc_core::refusal::RefusalCode;

#[test]
fn ids_are_monotonic_across_kinds_and_terminal_continuations() {
    let mut mint = IdMint::new(12).unwrap();
    let plant = mint.mint::<Plant>().unwrap();
    let sample = mint.mint::<Sample>().unwrap();
    assert_eq!(plant.sequence(), 1);
    assert_eq!(sample.sequence(), 2);
    assert_eq!(plant.namespace(), 12);
    let (namespace, frontier) = {
        let mut continuation = mint.into_continuation();
        assert_eq!(continuation.mint::<Plant>().unwrap().sequence(), 3);
        continuation.frontier()
    };
    // The ledger, once present, must fence the old writer and authenticate this persisted frontier.
    let mut resumed = IdMint::resume(namespace, frontier).unwrap();
    assert_eq!(resumed.mint::<Plant>().unwrap().sequence(), 4);
    assert_eq!(PlantId::from_persisted_bytes(plant.to_le_bytes()).unwrap(), plant);
    assert!(PlantId::from_persisted_bytes([0; 16]).is_err());
    assert_eq!(IdMint::new(0).unwrap_err(), IdError::InvalidNamespace);
}

#[test]
fn exhausted_mints_refuse_without_mutating_or_wrapping() {
    let mut mint = IdMint::resume(u64::MAX, u64::MAX - 1).unwrap();
    let last = mint.mint::<Plant>().unwrap();
    assert_eq!(last.raw(), u128::MAX);
    assert_eq!(mint.mint::<Plant>(), Err(IdError::Exhausted));
    assert_eq!(mint.frontier(), (u64::MAX, u64::MAX));
    assert_eq!(IdError::Exhausted.refusal(), Some(RefusalCode::IdReuse));
    assert_eq!(IdMint::new(2).unwrap().mint::<Source>().unwrap().namespace(), 2);
}

#[test]
fn lot_widening_is_lossless_and_mix_versions_follow_content() {
    let mut mint = IdMint::new(1).unwrap();
    let cement = mint.mint::<CementLot>().unwrap();
    let lot: LotId = cement.into();
    assert_eq!(cement.raw(), lot.raw());
    let version = MixVersionId::from_canonical_body(b"canonical mix body v1");
    assert_eq!(version.digest(), hash_bytes(b"canonical mix body v1"));
    assert_eq!(version, MixVersionId::from_canonical_body(b"canonical mix body v1"));
    assert_ne!(version, MixVersionId::from_canonical_body(b"canonical mix body v2"));
}
