//! GATE-POST-03, M0 toy (plan P4 §27.9, §27.22; IR-14; GPR EM-03, EM-04): exposure identity on `fconc_core::econ`'s
//! exposure book, and the consequence-cache key in `fconc_core::cachekey`.
//!
//! Exposure fixtures, each on a fresh book:
//! - FX-EXPO-CHAIN-01: mix commit → batch → dispatch → field-water addition → test plan → investigation yields one
//!   remediation exposure, recognized at the commit and remeasured at each later act (five dated remeasurements),
//!   plus the genuinely separate delay and churn components, each its own exposure. Recognizing the remediation key
//!   again at the test plan, or a remediation lifetime overlapping it, refuses 633 and leaves the book unchanged.
//! - FX-EXPO-CLAIM-01: two low breaks of one economic claim remeasure one exposure; the second break's recognition
//!   refuses 633. The claim then settles against one payment.
//! - FX-EXPO-PROJ-01: two projects sharing a mix version keep two exposures; a second recognition on one of them
//!   refuses 633.
//! - 633 never fires on a settled and an open lifecycle in each of the four outcome families.
//!
//! The kernel's only relation between components is additive, and it has no caps. So FX-EXPO-CHAIN-01's relations
//! are checked only as separate additive exposures, and FX-EXPO-PROJ-01's two caps only as two exposures.
//!
//! FX-CACHE-MUT-01, on the key:
//! - each of the law's 20 semantic dependencies (the plan's list), mutated alone, changes the key; the trigger-count
//!   key changes exactly for the 13 that a trigger count depends on. The retired key (μ, s, N, rule edition, lab-bias
//!   member) is shown to miss the other 15;
//! - two consequence costs 100× apart get different keys and never share a cached value;
//! - a trigger-count hit for the 100× law (same trigger-count key) is valued under that law's own full key;
//! - a lookup under a key other than the law's full key, and counts from another trigger-count law, refuse 639 and
//!   quarantine the receipt; so does a second, different value under one full key.
//!
//! The valuation used in the cache checks is a toy of this gate's own (expected count × cost); it exercises the
//! cache, not a consequence model. Not built: the M1 leg, the gym's consequence model, the `Allocate` and
//! `Supersede` transitions and `DisjointProof`.

use fconc_core::blake3::{ContentHash, hash_domain};
use fconc_core::cachekey::{
    ConsequenceCache, ConsequenceCacheKey, ConsequenceLaw, FIELDS, Ref, TRIGGER_FIELDS, TriggerCountCache,
};
use fconc_core::econ::{
    CashClass, CashFlow, CashFlowId, DatedCause, DatedDiscount, EconomicEvent, ExactMoney, ExposureBook, ExposureId,
    ExposureKey, ExposureState, ExposureTransition, LossComponent, MonetaryBasis, PartyOrProject, PostingKind,
};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;

use super::post_gate::{Apply, snapshot};
use super::{CheckRun, violation};

type Kind = (&'static str, &'static str, i32);
type Problems = Vec<(Kind, String)>;

const SPLIT: Kind = ("GATE-POST-03", "ExposureIdentityBroken", 8);
const DOUBLE: Kind = ("GATE-POST-03", "DoubleCountNotRefused", 8);
const FIRED: Kind = ("GATE-POST-03", "ValidLifecycleRefused", 8);
const INCOMPLETE: Kind = ("GATE-POST-03", "CacheKeyIncomplete", 8);
const CACHE: Kind = ("GATE-POST-03", "CacheMisbehaved", 8);
// Refusals compared by number: this gate checks them and emits none of them.
/// ExposureDoubleCounted.
const DOUBLE_COUNTED: u16 = 633;
/// CacheKeyIncomplete.
const KEY_INCOMPLETE: u16 = 639;

/// The code whose behaviour this gate checks.
pub const SOURCES: [&str; 2] = ["crates/fconc-core/src/cachekey.rs", "crates/fconc-core/src/econ.rs"];

/// The full-key function under test.
pub type KeyFn = dyn Fn(&ConsequenceLaw) -> ConsequenceCacheKey;

const DAY: i64 = 86_400_000_000;
/// The book anchor, 2026-01-01T00:00:00Z.
const ANCHOR: i64 = 1_767_225_600_000_000;
/// Monetary quanta per US dollar.
const QPM: i128 = Currency::Usd.quanta_per_major();

fn hash(tag: u8, n: u64) -> ContentHash {
    let mut b = [0_u8; 32];
    b[0] = tag;
    b[1..9].copy_from_slice(&n.to_be_bytes());
    ContentHash(b)
}

fn at(d: i64) -> ConcreteTime {
    ConcreteTime::from_micros(ANCHOR + DAY * d)
}

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn dollars(n: i128) -> ExactMoney {
    ExactMoney::from_quanta(Rational::integer(n * QPM), basis())
}

fn x<T>(v: fconc_core::units::Result<T>) -> Result<T, String> {
    v.map_err(|e| format!("refused {}: {}", e.code.number(), e.detail))
}

fn key(
    subject: ContentHash,
    component: LossComponent,
    from: i64,
    to: i64,
    party: PartyOrProject,
) -> Result<ExposureKey, String> {
    x(ExposureKey::new(subject, component, at(from), at(to), party))
}

/// A dated event at undiscounted factor 1, caused by act `cause` on the same day.
fn ev(d: i64, cause: u64, t: ExposureTransition) -> Result<EconomicEvent, String> {
    Ok(EconomicEvent::new(x(DatedDiscount::new(at(d), Rational::ONE))?, DatedCause::new(hash(0xCA, cause), at(d)), t))
}

fn pay(id: u64, d: i64, usd: i128, owner: ExposureId) -> Result<CashFlow, String> {
    let paid = x(DatedDiscount::new(at(d), Rational::ONE))?;
    let amount = basis().money(usd * QPM);
    x(CashFlow::new(CashFlowId::new(hash(0xCF, id)), CashClass::Operating, amount, paid, hash(0xE7, 1), owner))
}

/// A fresh book and the `apply` under test. Events passed to `ok` must be accepted; events passed to `refused` must
/// be refused with their code and leave the book exactly as it was.
struct Run<'a> {
    apply: Apply<'a>,
    book: ExposureBook,
    what: &'static str,
}

impl<'a> Run<'a> {
    fn new(apply: Apply<'a>, what: &'static str) -> Self {
        Self { apply, book: ExposureBook::new(at(0), basis()), what }
    }

    fn ok(&mut self, e: EconomicEvent, step: &str, problems: &mut Problems) -> Option<ExposureId> {
        match (self.apply)(&mut self.book, e) {
            Ok(id) => Some(id),
            Err(err) => {
                problems.push((FIRED, format!("{}: {step} refused {}: {}", self.what, err.code.number(), err.detail)));
                None
            }
        }
    }

    /// Returns whether the event was refused with `code` and left the book unchanged.
    fn refused(&mut self, e: EconomicEvent, code: u16, step: &str, problems: &mut Problems) -> bool {
        let before = snapshot(&self.book);
        let got = (self.apply)(&mut self.book, e);
        let unchanged = snapshot(&self.book) == before;
        let ok = got.as_ref().err().is_some_and(|err| err.code.number() == code) && unchanged;
        if !ok {
            let got = got.map_or_else(|err| format!("refused {}", err.code.number()), |_| "accepted".to_owned());
            problems.push((DOUBLE, format!("{}: {step}: {got}, book unchanged {unchanged}; want {code}", self.what)));
        }
        ok
    }

    /// Kinds of postings per exposure, in id order.
    fn kinds(&self) -> Vec<(ExposureState, Vec<PostingKind>)> {
        self.book.exposures().map(|e| (e.state(), e.history().iter().map(|p| p.kind()).collect())).collect()
    }

    fn exposure(&self, id: Option<ExposureId>) -> Option<(ExposureState, Vec<PostingKind>)> {
        let e = self.book.exposure(id?)?;
        Some((e.state(), e.history().iter().map(|p| p.kind()).collect()))
    }
}

fn recognize(k: &ExposureKey, usd: i128) -> ExposureTransition {
    ExposureTransition::Recognize { key: k.clone(), value: dollars(usd) }
}

fn remeasure(id: Option<ExposureId>, usd: i128) -> Result<ExposureTransition, String> {
    let exposure = id.ok_or("the exposure was not recognized")?;
    Ok(ExposureTransition::Remeasure { exposure, value: dollars(usd) })
}

/// FX-EXPO-CHAIN-01. Returns (exposures, remediation remeasurements, refusals as wanted out of 2).
fn chain(apply: Apply<'_>, problems: &mut Problems) -> Result<(usize, usize, usize), String> {
    let mut run = Run::new(apply, "FX-EXPO-CHAIN-01");
    let (subject, project) = (hash(0x51, 1), PartyOrProject::Project(hash(0x9A, 1)));
    let remediation = key(subject, LossComponent::Remediation, 0, 365, project)?;
    let id = run.ok(ev(0, 1, recognize(&remediation, 10_000))?, "recognition at the mix commit", problems);
    for (d, act, usd, step) in [
        (1, 2, 12_000, "batching"),
        (2, 3, 12_500, "dispatch"),
        (2, 4, 40_000, "field-water addition"),
        (3, 5, 38_000, "test plan"),
    ] {
        run.ok(ev(d, act, remeasure(id, usd)?)?, step, problems);
    }
    let mut refusals = 0;
    let again = ev(3, 5, recognize(&remediation, 38_000))?;
    refusals += usize::from(run.refused(again, DOUBLE_COUNTED, "the remediation key recognized again", problems));
    let overlapping = key(subject, LossComponent::Remediation, 100, 400, project)?;
    let overlap = ev(3, 5, recognize(&overlapping, 5_000))?;
    refusals += usize::from(run.refused(overlap, DOUBLE_COUNTED, "an overlapping remediation lifetime", problems));
    run.ok(ev(33, 6, remeasure(id, 150_000)?)?, "investigation", problems);
    let delay = key(subject, LossComponent::Delay, 0, 365, project)?;
    let churn = key(subject, LossComponent::Churn, 0, 365, project)?;
    run.ok(ev(33, 6, recognize(&delay, 25_000))?, "the delay component", problems);
    run.ok(ev(33, 6, recognize(&churn, 60_000))?, "the churn component", problems);
    let want_rem = (
        ExposureState::Open,
        vec![
            PostingKind::Recognize,
            PostingKind::Remeasure,
            PostingKind::Remeasure,
            PostingKind::Remeasure,
            PostingKind::Remeasure,
            PostingKind::Remeasure,
        ],
    );
    let got_rem = run.exposure(id);
    let others = run.kinds().into_iter().filter(|k| k.1 == [PostingKind::Recognize]).count();
    let n = run.book.exposures().count();
    if got_rem.as_ref() != Some(&want_rem) || n != 3 || others != 2 {
        problems.push((
            SPLIT,
            format!(
                "FX-EXPO-CHAIN-01: {n} exposures (want 3), remediation {got_rem:?}, recognized-only others {others}"
            ),
        ));
    }
    let remeasures = got_rem.map_or(0, |(_, k)| k.iter().filter(|k| **k == PostingKind::Remeasure).count());
    Ok((n, remeasures, refusals))
}

/// FX-EXPO-CLAIM-01. Returns (exposures, postings, settled, refused as wanted).
fn claim(apply: Apply<'_>, problems: &mut Problems) -> Result<(usize, usize, bool, bool), String> {
    let mut run = Run::new(apply, "FX-EXPO-CLAIM-01");
    let c = key(hash(0x5C, 1), LossComponent::Remediation, 40, 400, PartyOrProject::Project(hash(0x9A, 1)))?;
    let id = run.ok(ev(40, 11, recognize(&c, 80_000))?, "the first low break", problems);
    let refused = run.refused(ev(41, 12, recognize(&c, 120_000))?, DOUBLE_COUNTED, "the second low break", problems);
    run.ok(ev(41, 12, remeasure(id, 120_000)?)?, "the second low break's remeasurement", problems);
    let owner = id.ok_or("the claim was not recognized")?;
    let settle = ExposureTransition::Settle { exposure: owner, cash: vec![pay(1, 90, 115_000, owner)?] };
    run.ok(ev(90, 13, settle)?, "settlement", problems);
    let want = (ExposureState::Settled, vec![PostingKind::Recognize, PostingKind::Remeasure, PostingKind::Settle]);
    let got = run.exposure(id);
    let n = run.book.exposures().count();
    if got.as_ref() != Some(&want) || n != 1 {
        problems.push((SPLIT, format!("FX-EXPO-CLAIM-01: {n} exposures (want 1), the claim {got:?}")));
    }
    let postings = got.as_ref().map_or(0, |(_, k)| k.len());
    Ok((n, postings, got.is_some_and(|(s, _)| s == ExposureState::Settled), refused))
}

/// FX-EXPO-PROJ-01. Returns (exposures, distinct, refused as wanted).
fn projects(apply: Apply<'_>, problems: &mut Problems) -> Result<(usize, bool, bool), String> {
    let mut run = Run::new(apply, "FX-EXPO-PROJ-01");
    let mix = hash(0x3E, 1);
    let p1 = key(mix, LossComponent::Remediation, 10, 375, PartyOrProject::Project(hash(0x9A, 1)))?;
    let p2 = key(mix, LossComponent::Remediation, 10, 375, PartyOrProject::Project(hash(0x9A, 2)))?;
    let a = run.ok(ev(10, 21, recognize(&p1, 30_000))?, "project 1", problems);
    let b = run.ok(ev(10, 21, recognize(&p2, 45_000))?, "project 2", problems);
    let refused = run.refused(ev(11, 22, recognize(&p1, 31_000))?, DOUBLE_COUNTED, "project 1 again", problems);
    let n = run.book.exposures().count();
    let distinct = a.is_some() && b.is_some() && a != b;
    if n != 2 || !distinct {
        problems.push((SPLIT, format!("FX-EXPO-PROJ-01: {n} exposures (want 2), distinct {distinct}")));
    }
    Ok((n, distinct, refused))
}

/// A settled and an open lifecycle per outcome family. Returns the number of lifecycles run.
fn families(apply: Apply<'_>, problems: &mut Problems) -> Result<usize, String> {
    let components = [
        ("Requirement", LossComponent::Investigation),
        ("ContractEconomic", LossComponent::LiquidatedDamages),
        ("Physical", LossComponent::Warranty),
        ("Credit", LossComponent::Churn),
    ];
    let mut lifecycles = 0;
    for (n, (_family, component)) in (1u64..).zip(components) {
        let mut run = Run::new(apply, "a family lifecycle");
        let project = PartyOrProject::Project(hash(0x9A, n));
        let settled = key(hash(0x60, n), component, 0, 180, project)?;
        let open = key(hash(0x61, n), component, 0, 180, project)?;
        let s = run.ok(ev(0, 100 * n, recognize(&settled, 20_000))?, "recognize (settled)", problems);
        let o = run.ok(ev(0, 100 * n, recognize(&open, 9_000))?, "recognize (open)", problems);
        run.ok(ev(5, 100 * n + 1, remeasure(s, 26_000)?)?, "remeasure (settled)", problems);
        run.ok(ev(5, 100 * n + 1, remeasure(o, 11_000)?)?, "remeasure (open)", problems);
        run.ok(ev(9, 100 * n + 2, remeasure(o, 7_500)?)?, "remeasure (open) again", problems);
        let owner = s.ok_or("the settled lifecycle was not recognized")?;
        let cash = vec![pay(10 * n, 20, 10_000, owner)?, pay(10 * n + 1, 40, 15_500, owner)?];
        run.ok(ev(40, 100 * n + 3, ExposureTransition::Settle { exposure: owner, cash })?, "settle", problems);
        let states: Vec<ExposureState> = run.kinds().into_iter().map(|k| k.0).collect();
        let want_settled = run.exposure(s).is_some_and(|(st, _)| st == ExposureState::Settled);
        let want_open = run.exposure(o).is_some_and(|(st, _)| st == ExposureState::Open);
        if !(want_settled && want_open) {
            problems.push((SPLIT, format!("family lifecycle {n}: states {states:?}")));
        }
        lifecycles += 2;
    }
    Ok(lifecycles)
}

// ---------------------------------------------------------------------------------------------------------------
// FX-CACHE-MUT-01.

fn reference(field: usize, n: u64) -> Ref {
    Ref(hash(0xB0 + u8::try_from(field).unwrap_or(0), n))
}

fn q(n: i128, d: i128) -> Result<Rational, String> {
    x(Rational::new(n, d))
}

fn base() -> Result<ConsequenceLaw, String> {
    Ok(ConsequenceLaw {
        family_version: reference(0, 1),
        exposure_state: reference(1, 1),
        continuation: reference(2, 1),
        icc: q(3, 20)?,
        tail_family: reference(4, 1),
        serial_dependence: q(1, 2)?,
        cure: reference(6, 1),
        lab_bias: Rational::integer(-50),
        time_basis: reference(8, 1),
        discount: reference(9, 1),
        currency: reference(10, 1),
        spec_edition: reference(11, 1),
        rule_edition: reference(12, 1),
        cap: reference(13, 1),
        consequence_cost: Rational::integer(5_000),
        mean: Rational::integer(4_700),
        sd: Rational::integer(400),
        tests: 30,
        mc_algorithm: reference(18, 1),
        accuracy: reference(19, 1),
    })
}

/// The base law with field `i` (in [`FIELDS`] order) changed alone.
fn mutated(i: usize) -> Result<ConsequenceLaw, String> {
    let mut l = base()?;
    let r = reference(i, 2);
    let bump = |v: Rational| x(v.checked_add(Rational::ONE));
    match FIELDS[i] {
        "family_version" => l.family_version = r,
        "exposure_state" => l.exposure_state = r,
        "continuation" => l.continuation = r,
        "icc" => l.icc = q(1, 5)?,
        "tail_family" => l.tail_family = r,
        "serial_dependence" => l.serial_dependence = q(3, 5)?,
        "cure" => l.cure = r,
        "lab_bias" => l.lab_bias = bump(l.lab_bias)?,
        "time_basis" => l.time_basis = r,
        "discount" => l.discount = r,
        "currency" => l.currency = r,
        "spec_edition" => l.spec_edition = r,
        "rule_edition" => l.rule_edition = r,
        "cap" => l.cap = r,
        "consequence_cost" => l.consequence_cost = bump(l.consequence_cost)?,
        "mean" => l.mean = bump(l.mean)?,
        "sd" => l.sd = bump(l.sd)?,
        "tests" => l.tests += 1,
        "mc_algorithm" => l.mc_algorithm = r,
        "accuracy" => l.accuracy = r,
        other => return Err(format!("unknown field {other}")),
    }
    Ok(l)
}

/// The retired key (μ, s, N, rule edition, lab-bias member), shown against the full key.
fn retired(l: &ConsequenceLaw) -> ContentHash {
    let mut b = Vec::new();
    for v in [l.mean, l.sd, l.lab_bias] {
        b.extend_from_slice(&v.num().to_le_bytes());
        b.extend_from_slice(&v.den().to_le_bytes());
    }
    b.extend_from_slice(&l.tests.to_le_bytes());
    b.extend_from_slice(l.rule_edition.0.as_bytes());
    hash_domain("retired-consequence-key", &b)
}

/// This gate's toy valuation: expected count × consequence cost.
fn toy(l: &ConsequenceLaw, expected: Rational) -> Rational {
    expected.checked_mul(l.consequence_cost).unwrap_or(Rational::ZERO)
}

fn is_639<T>(r: &Result<T, RefusalCode>) -> bool {
    r.as_ref().err().is_some_and(|c| c.number() == KEY_INCOMPLETE)
}

/// FX-CACHE-MUT-01. Returns the record's lines.
fn cache(k: &KeyFn, problems: &mut Problems) -> Result<Vec<String>, String> {
    let l0 = base()?;
    let (mut changed, mut trigger_ok, mut retired_missed) = (0, 0, 0);
    for (i, field) in FIELDS.iter().enumerate() {
        let l = mutated(i)?;
        if k(&l) == k(&l0) {
            problems.push((INCOMPLETE, format!("mutating {field} alone leaves the key unchanged")));
        } else {
            changed += 1;
        }
        let moves = l.trigger_key() != l0.trigger_key();
        if moves == TRIGGER_FIELDS.contains(field) {
            trigger_ok += 1;
        } else {
            problems.push((CACHE, format!("mutating {field} moves the trigger-count key: {moves}")));
        }
        retired_missed += usize::from(retired(&l) == retired(&l0));
    }
    let mut lines = vec![format!(
        "FX-CACHE-MUT-01: each of the law's {} dependencies mutated alone changes the key: {changed}/{}; the \
         trigger-count key moves exactly for the {} trigger fields: {trigger_ok}/{}; the retired key (μ, s, N, rule \
         edition, lab-bias member) is unchanged by {retired_missed} of the {} mutations",
        FIELDS.len(),
        FIELDS.len(),
        TRIGGER_FIELDS.len(),
        FIELDS.len(),
        FIELDS.len()
    )];

    // Two consequence costs 100× apart.
    let mut l1 = l0.clone();
    l1.consequence_cost = x(l0.consequence_cost.checked_mul(Rational::integer(100)))?;
    let apart = k(&l1) != k(&l0);
    if !apart {
        problems.push((INCOMPLETE, "two consequence costs 100× apart share one key".to_owned()));
    }
    let receipt = |n: u64| Ref(hash(0xEC, n));
    let mut money = ConsequenceCache::new();
    let expected = q(3, 10)?;
    let v0 = toy(&l0, expected);
    let stored = money.insert(&l0, v0, receipt(1)).is_ok();
    let own = money.get(l0.key(), &l0, receipt(2)) == Ok(Some(v0));
    let foreign = money.get(l0.key(), &l1, receipt(3));
    let quarantined = is_639(&foreign) && money.is_quarantined(receipt(3)) && !money.is_quarantined(receipt(2));
    let miss = money.get(l1.key(), &l1, receipt(4)) == Ok(None);
    let mut counts = TriggerCountCache::new();
    let counted = counts.insert(&l0, expected).is_ok();
    let hit = counts.get(&l1);
    let same_trigger = hit.is_some_and(|c| c.key() == l0.trigger_key());
    let valued = hit.map(|c| money.value_counts(c, &l1, receipt(5), toy));
    let v1 = toy(&l1, expected);
    let under_full = valued == Some(Ok((l1.key(), v1))) && v1 != v0;
    let mut other = l0.clone();
    other.sd = Rational::integer(450);
    let mut stale = TriggerCountCache::new();
    let wrong = match stale.insert(&other, expected).ok().and_then(|_| stale.get(&other)) {
        Some(c) => money.value_counts(c, &l0, receipt(6), toy),
        None => Ok((l0.key(), Rational::ZERO)),
    };
    let wrong_refused = is_639(&wrong) && money.is_quarantined(receipt(6));
    let twice = money.insert(&l0, toy(&l0, q(2, 5)?), receipt(7));
    let twice_refused = is_639(&twice) && money.is_quarantined(receipt(7));
    let checks = [stored, own, quarantined, miss, counted, same_trigger, under_full, wrong_refused, twice_refused];
    if checks.iter().any(|c| !c) {
        problems.push((CACHE, format!("cache checks {checks:?}")));
    }
    lines.push(format!(
        "two consequence costs 100× apart ($5,000 and $500,000) get different keys: {apart}; E[L] {v0} stored \
         under its own law and read back: {own}; read for the 100× law under the first law's key refused 639 \
         (exit 8) and the receipt quarantined: {quarantined}; the 100× law's own key misses: {miss}"
    ));
    lines.push(format!(
        "a trigger-count hit for the 100× law (same trigger-count key: {same_trigger}) valued under its own full key \
         at {v1}: {under_full}; counts from another trigger-count law refused 639 and quarantined: {wrong_refused}; a \
         second value under one full key refused 639 and quarantined: {twice_refused}"
    ));
    Ok(lines)
}

/// Runs the gate on `fconc_core`'s own book and key.
#[must_use]
pub fn check_post_03() -> CheckRun {
    check_post_03_with(&|book, e| book.apply(e), &ConsequenceLaw::key)
}

/// Runs the gate with events applied by `apply` and the full key computed by `k`.
#[must_use]
pub fn check_post_03_with(apply: Apply<'_>, k: &KeyFn) -> CheckRun {
    let mut run = CheckRun::default();
    let mut problems = Problems::new();
    let s = |v: &str| v.to_owned();
    run.steps.push((s("exposures"), s("FX-EXPO-CHAIN-01, -CLAIM-01, -PROJ-01 and four families on ExposureBook")));
    run.steps.push((s("cache"), s("FX-CACHE-MUT-01 on fconc_core::cachekey")));
    let exposures = (|| -> Result<Vec<(String, String)>, String> {
        let (n, remeasures, chain_refusals) = chain(apply, &mut problems)?;
        let (cn, postings, settled, claim_refused) = claim(apply, &mut problems)?;
        let (pn, distinct, proj_refused) = projects(apply, &mut problems)?;
        let before = problems.iter().filter(|(kind, _)| *kind == FIRED).count();
        let lifecycles = families(apply, &mut problems)?;
        let family_fired = problems.iter().filter(|(kind, _)| *kind == FIRED).count() - before;
        Ok(vec![
            (
                s("chain"),
                format!(
                    "FX-EXPO-CHAIN-01: mix commit, batching, dispatch, field-water addition, test plan, investigation: \
                     {n} exposures (one remediation, remeasured {remeasures} times; delay and churn separate, \
                     additive); the remediation key again and an overlapping lifetime refused 633 (exit 8) with the \
                     book unchanged: {chain_refusals}/2"
                ),
            ),
            (
                s("claim"),
                format!(
                    "FX-EXPO-CLAIM-01: two low breaks of one claim: {cn} exposure, {postings} postings (recognize, \
                     remeasure, settle), settled {settled}; the second break's recognition refused 633: \
                     {claim_refused}"
                ),
            ),
            (
                s("projects"),
                format!(
                    "FX-EXPO-PROJ-01: two projects sharing a mix version: {pn} exposures, distinct {distinct}; a \
                     second recognition on one refused 633: {proj_refused}"
                ),
            ),
            (
                s("families"),
                format!(
                    "{lifecycles} lifecycles (settled and open in each of four families): valid events refused \
                     {family_fired}"
                ),
            ),
        ])
    })();
    match exposures {
        Ok(lines) => run.arith.extend(lines),
        Err(e) => problems.push((SPLIT, format!("an exposure fixture could not be built: {e}"))),
    }
    match cache(k, &mut problems) {
        Ok(lines) => run.arith.extend(lines.into_iter().enumerate().map(|(i, l)| (format!("cache {}", i + 1), l))),
        Err(e) => problems.push((CACHE, format!("the cache fixture could not be built: {e}"))),
    }
    let fired = problems.iter().filter(|(kind, _)| *kind == FIRED).count();
    run.arith.push((s("known"), format!("mismatches {} ({fired} valid events refused); pass rule: 0", problems.len())));
    for (kind, detail) in problems {
        run.violations.push(violation(kind, detail));
    }
    run
}
