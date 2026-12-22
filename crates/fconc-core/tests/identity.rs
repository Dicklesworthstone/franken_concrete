//! Evidence that arrives later must not change what the score was before (plan §44.15, item 3; P2 §9.6).
use fconc_core::blake3::ContentHash;
use fconc_core::identity::{
    ClusterId, Disposition, FacetState, IdentityEvidence, IdentityFacet, Polarity, YEAR_US, score,
};
use fconc_core::ids::{IdMint, SourceId};
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::exact::Rational;

fn years(n: i64) -> ConcreteTime {
    ConcreteTime(n * YEAR_US)
}

fn item(n: u8, polarity: Polarity, weight: (i128, i128), observed: i64, tau: Option<i64>) -> IdentityEvidence {
    let source: SourceId = IdMint::new(u64::from(n)).unwrap().mint().unwrap();
    IdentityEvidence {
        facet: IdentityFacet::Link,
        source,
        cluster: ClusterId(ContentHash([n; 32])),
        polarity,
        weight: Rational::new(weight.0, weight.1).unwrap(),
        strength: Rational::from_integer(1),
        observed: years(observed),
        tau: tau.map(|t| Span(t * YEAR_US)),
    }
}

/// A weak record that never decays scores 0.2 and is `Known`. A decaying record first seen in year 5 used to turn that
/// into `Stale` for year 1.
#[test]
fn a_decaying_record_seen_later_does_not_make_an_earlier_score_stale() {
    let weak = item(1, Polarity::Supports, (1, 5), 0, None);
    let later = item(2, Polarity::Supports, (3, 5), 5, Some(1));
    let alone = score(&[weak], IdentityFacet::Link, years(1), &[]).unwrap();
    assert_eq!(alone.state, FacetState::Known);
    assert_eq!(score(&[weak, later], IdentityFacet::Link, years(1), &[]).unwrap(), alone);
}

/// Every subset of four records: the score at a date is the score of what had been seen by that date.
#[test]
fn a_score_at_a_date_uses_only_what_had_been_seen_by_then() {
    let all = [
        item(1, Polarity::Supports, (1, 5), 0, None),
        item(2, Polarity::Supports, (3, 5), 2, Some(1)),
        item(3, Polarity::Contradicts, (3, 5), 4, None),
        item(4, Polarity::Supports, (1, 2), 6, Some(3)),
    ];
    let settled = [Disposition { cluster: ClusterId(ContentHash([3; 32])), at: years(7) }];
    for subset in 0..16_u8 {
        let items: Vec<_> = all.iter().enumerate().filter(|(i, _)| subset >> i & 1 == 1).map(|(_, e)| *e).collect();
        for at in 0..9 {
            let seen: Vec<_> = items.iter().filter(|e| e.observed <= years(at)).copied().collect();
            assert_eq!(
                score(&items, IdentityFacet::Link, years(at), &settled).unwrap(),
                score(&seen, IdentityFacet::Link, years(at), &settled).unwrap(),
                "records {subset:04b} at year {at}"
            );
        }
    }
}
