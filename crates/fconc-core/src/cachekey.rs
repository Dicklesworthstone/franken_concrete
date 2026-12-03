//! The consequence-cache key (plan P4 §27.9; GPR EM-04; IR-14): the M0 toy that GATE-POST-03's FX-CACHE-MUT-01
//! checks.
//!
//! A money-valued consequence cache is keyed by [`ConsequenceCacheKey`], the canonical digest of the complete
//! conditional law and evaluation contract, [`ConsequenceLaw`]: the outcome-family version, the current exposure
//! state, the policy continuation, the dependence and tail parameters (ICC, tail family, serial dependence), the
//! relevant physical state (cure and exposure conditions, lab-bias member), the time basis, the discount and
//! currency, the specification and rule editions, the cap and coverage terms, the consequence cost, the strength
//! process (μ, s, N), and the Monte Carlo algorithm and accuracy contract. The retired key (μ, s, N, rule edition,
//! lab-bias member) let two worlds share a key with different E\[L\].
//!
//! A cache of expected trigger counts is a [`TriggerCountCache`] under a [`TriggerCountKey`], named as one. It holds
//! [`TriggerCounts`], never money; a count becomes money only through [`ConsequenceCache::value_counts`], under the
//! full key of the law being valued.
//!
//! A key that is not the full key of the law it is used for misses a semantic dependency: the lookup refuses 639
//! and quarantines the receipt that asked. So does a second value under one full key, since two valuations of one
//! complete law cannot differ unless the law misses something.
//!
//! This toy carries the law's structured parts as opaque content references and its scalar parameters as exact
//! rationals. It does not value a consequence; the caller supplies the value.

use std::collections::{BTreeMap, BTreeSet};

use crate::blake3::{ContentHash, hash_domain};
use crate::refusal::RefusalCode;
use crate::units::Rational;

/// An opaque content reference to a structured part of a law, or to a receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ref(pub ContentHash);

/// The complete conditional law and evaluation contract that a money-valued consequence depends on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsequenceLaw {
    /// Outcome-family version.
    pub family_version: Ref,
    /// The current exposure state.
    pub exposure_state: Ref,
    /// The policy continuation.
    pub continuation: Ref,
    /// Intra-class correlation.
    pub icc: Rational,
    /// Tail family.
    pub tail_family: Ref,
    /// Serial dependence.
    pub serial_dependence: Rational,
    /// Cure and exposure conditions.
    pub cure: Ref,
    /// Lab-bias member, in psi.
    pub lab_bias: Rational,
    /// Time basis.
    pub time_basis: Ref,
    /// Discount curve.
    pub discount: Ref,
    /// Currency and price basis.
    pub currency: Ref,
    /// Specification edition.
    pub spec_edition: Ref,
    /// Rule edition.
    pub rule_edition: Ref,
    /// Cap and coverage terms.
    pub cap: Ref,
    /// Consequence cost per triggered event, in the law's currency.
    pub consequence_cost: Rational,
    /// Process mean strength μ, in psi.
    pub mean: Rational,
    /// Process standard deviation s, in psi.
    pub sd: Rational,
    /// Tests in the window, N.
    pub tests: u32,
    /// Monte Carlo algorithm.
    pub mc_algorithm: Ref,
    /// Monte Carlo accuracy contract.
    pub accuracy: Ref,
}

/// The names of the law's fields, in canonical order.
pub const FIELDS: [&str; 20] = [
    "family_version",
    "exposure_state",
    "continuation",
    "icc",
    "tail_family",
    "serial_dependence",
    "cure",
    "lab_bias",
    "time_basis",
    "discount",
    "currency",
    "spec_edition",
    "rule_edition",
    "cap",
    "consequence_cost",
    "mean",
    "sd",
    "tests",
    "mc_algorithm",
    "accuracy",
];

/// The fields a trigger count depends on: the strength process and its evaluation, not the money.
pub const TRIGGER_FIELDS: [&str; 13] = [
    "continuation",
    "icc",
    "tail_family",
    "serial_dependence",
    "cure",
    "lab_bias",
    "spec_edition",
    "rule_edition",
    "mean",
    "sd",
    "tests",
    "mc_algorithm",
    "accuracy",
];

/// One field's canonical bytes.
enum Part {
    Ref(Ref),
    Rational(Rational),
    Count(u32),
}

impl ConsequenceLaw {
    fn parts(&self) -> [(&'static str, Part); 20] {
        [
            ("family_version", Part::Ref(self.family_version)),
            ("exposure_state", Part::Ref(self.exposure_state)),
            ("continuation", Part::Ref(self.continuation)),
            ("icc", Part::Rational(self.icc)),
            ("tail_family", Part::Ref(self.tail_family)),
            ("serial_dependence", Part::Rational(self.serial_dependence)),
            ("cure", Part::Ref(self.cure)),
            ("lab_bias", Part::Rational(self.lab_bias)),
            ("time_basis", Part::Ref(self.time_basis)),
            ("discount", Part::Ref(self.discount)),
            ("currency", Part::Ref(self.currency)),
            ("spec_edition", Part::Ref(self.spec_edition)),
            ("rule_edition", Part::Ref(self.rule_edition)),
            ("cap", Part::Ref(self.cap)),
            ("consequence_cost", Part::Rational(self.consequence_cost)),
            ("mean", Part::Rational(self.mean)),
            ("sd", Part::Rational(self.sd)),
            ("tests", Part::Count(self.tests)),
            ("mc_algorithm", Part::Ref(self.mc_algorithm)),
            ("accuracy", Part::Ref(self.accuracy)),
        ]
    }

    /// The canonical bytes of the named fields, each tagged by its position in [`FIELDS`].
    fn encode(&self, only: Option<&[&str]>) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (tag, (name, part)) in (0u8..).zip(self.parts()) {
            if only.is_some_and(|names| !names.contains(&name)) {
                continue;
            }
            bytes.push(tag);
            match part {
                Part::Ref(r) => bytes.extend_from_slice(r.0.as_bytes()),
                Part::Rational(q) => {
                    bytes.extend_from_slice(&q.num().to_le_bytes());
                    bytes.extend_from_slice(&q.den().to_le_bytes());
                }
                Part::Count(n) => bytes.extend_from_slice(&n.to_le_bytes()),
            }
        }
        bytes
    }

    /// The full key: the digest of every field.
    #[must_use]
    pub fn key(&self) -> ConsequenceCacheKey {
        ConsequenceCacheKey(hash_domain("fconc-consequence-cache-key-v1", &self.encode(None)))
    }

    /// The trigger-count key: the digest of [`TRIGGER_FIELDS`] only.
    #[must_use]
    pub fn trigger_key(&self) -> TriggerCountKey {
        TriggerCountKey(hash_domain("fconc-trigger-count-key-v1", &self.encode(Some(&TRIGGER_FIELDS))))
    }
}

/// The digest of a complete conditional law and evaluation contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConsequenceCacheKey(pub ContentHash);

/// The digest of a trigger-count law; it never keys money.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TriggerCountKey(pub ContentHash);

/// Expected trigger counts under one trigger-count key. They are counts, never money.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriggerCounts {
    key: TriggerCountKey,
    expected: Rational,
}

impl TriggerCounts {
    /// The key they were stored under.
    #[must_use]
    pub const fn key(&self) -> TriggerCountKey {
        self.key
    }

    /// The expected number of triggered events.
    #[must_use]
    pub const fn expected(&self) -> Rational {
        self.expected
    }
}

/// A cache of expected trigger counts.
#[derive(Clone, Debug, Default)]
pub struct TriggerCountCache {
    entries: BTreeMap<TriggerCountKey, Rational>,
}

impl TriggerCountCache {
    /// An empty cache.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores the expected counts under the law's trigger-count key; a second, different count under one key refuses
    /// 639.
    pub fn insert(&mut self, law: &ConsequenceLaw, expected: Rational) -> Result<TriggerCountKey, RefusalCode> {
        let key = law.trigger_key();
        match self.entries.get(&key) {
            Some(old) if *old != expected => Err(RefusalCode::CacheKeyIncomplete),
            _ => {
                self.entries.insert(key, expected);
                Ok(key)
            }
        }
    }

    /// The counts for the law's trigger-count key, if any.
    #[must_use]
    pub fn get(&self, law: &ConsequenceLaw) -> Option<TriggerCounts> {
        let key = law.trigger_key();
        self.entries.get(&key).map(|expected| TriggerCounts { key, expected: *expected })
    }
}

/// A money-valued consequence cache under full keys, with the receipts quarantined by refused lookups.
#[derive(Clone, Debug, Default)]
pub struct ConsequenceCache {
    entries: BTreeMap<ConsequenceCacheKey, Rational>,
    quarantined: BTreeSet<Ref>,
}

impl ConsequenceCache {
    /// An empty cache.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores E\[L\] under the law's full key. A second, different value under one full key refuses 639 and
    /// quarantines the receipt.
    pub fn insert(
        &mut self,
        law: &ConsequenceLaw,
        value: Rational,
        receipt: Ref,
    ) -> Result<ConsequenceCacheKey, RefusalCode> {
        let key = law.key();
        match self.entries.get(&key) {
            Some(old) if *old != value => {
                self.quarantined.insert(receipt);
                Err(RefusalCode::CacheKeyIncomplete)
            }
            _ => {
                self.entries.insert(key, value);
                Ok(key)
            }
        }
    }

    /// Looks up E\[L\] for `law` under `key`. A key other than the law's full key misses a semantic dependency: it
    /// refuses 639 and quarantines the receipt.
    pub fn get(
        &mut self,
        key: ConsequenceCacheKey,
        law: &ConsequenceLaw,
        receipt: Ref,
    ) -> Result<Option<Rational>, RefusalCode> {
        if key != law.key() {
            self.quarantined.insert(receipt);
            return Err(RefusalCode::CacheKeyIncomplete);
        }
        Ok(self.entries.get(&key).copied())
    }

    /// Values trigger counts under the full key of `law`. Counts stored under another trigger-count key refuse 639
    /// and quarantine the receipt. A value already cached under the full key is returned; otherwise `valuation` sees
    /// the whole law and the expected count, and its result is cached under the full key.
    pub fn value_counts(
        &mut self,
        counts: TriggerCounts,
        law: &ConsequenceLaw,
        receipt: Ref,
        valuation: impl FnOnce(&ConsequenceLaw, Rational) -> Rational,
    ) -> Result<(ConsequenceCacheKey, Rational), RefusalCode> {
        if counts.key != law.trigger_key() {
            self.quarantined.insert(receipt);
            return Err(RefusalCode::CacheKeyIncomplete);
        }
        let key = law.key();
        if let Some(value) = self.entries.get(&key) {
            return Ok((key, *value));
        }
        let value = valuation(law, counts.expected);
        self.entries.insert(key, value);
        Ok((key, value))
    }

    /// Whether a refused lookup quarantined this receipt.
    #[must_use]
    pub fn is_quarantined(&self, receipt: Ref) -> bool {
        self.quarantined.contains(&receipt)
    }
}
