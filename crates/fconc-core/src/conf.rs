//! Confidentiality as a product label (plan P2 §7.3 ADR-CLAIM-08, §7.4, INV-CLAIM-5; GPR EM-07; IR-15).
//!
//! A [`ConfLabel`] is a set of [`Compartment`]s (principal sets: a tenant, a firm, a desk, a desk's customer) and a
//! set of [`RestrictionTag`]s (handling rules: MNPI of an issuer in a window, CBI of a source, personal data, an
//! embargo). Its readers are the principals that are members of every compartment and cleared for every
//! restriction ([`ConfLabel::readers`]); the empty label is `Public` and admits everyone. Labels are ordered by
//! permitted flow ([`ConfLabel::flows_to`]: both sets of one are subsets of the other's), and the join is set union,
//! so readers intersect and a join never adds a reader. Every pair of labels has a join, so `Cbi(A) ∨ Desk(B, D)`,
//! two CBI sources, two desks of one firm and customer secrecy with MNPI are all representable.
//!
//! - [`ConfLabel::join_fenced`] is the Fence's policy join (P3C §22.6): a join holding two firms' private
//!   compartments refuses 702 (`CrossFirmJoin`).
//! - Lowering a label is never a join. [`ConfLabel::lower`] needs a matching audited [`Declassify`] act, and refuses
//!   408 (`DeclassifyUnaudited`) without one.
//!
//! The plan names `LabelOrigin`, `ReasonId`, `DeclassifyScope` and `ReaderSet` without fields. Here they are an
//! opaque origin reference, a nonblank reason string, an opaque scope reference and a set of principal references,
//! and readers are computed against a caller-supplied [`Directory`] of memberships and clearances.
//!
//! This M0 toy (GATE-CONF-LATTICE-01) holds the label, its order, join and readers, and the two refusals. It does not
//! attach labels to claims or receipts, enforce them at ingest or release (P3C ADR-FENCE-06), check that a
//! `Declassify` authority is a human with that power, or keep the release ledger.

use std::collections::{BTreeMap, BTreeSet};

use crate::blake3::ContentHash;
use crate::ids::{CustomerId, SourceId};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime, Interval, TimeError};

macro_rules! reference {
    ($($name:ident: $what:literal;)+) => {$(
        #[doc = concat!("A reference to ", $what, ", issued by the caller's authority layer.")]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub ContentHash);
    )+};
}

reference! {
    TenantRef: "a tenant";
    FirmRef: "a firm";
    DeskRef: "a desk within a firm";
    IssuerRef: "a securities issuer";
    PrincipalRef: "a principal that may read";
    OriginRef: "the claim, source or record a label came from (the plan's `LabelOrigin`)";
    ScopeRef: "the claim or release a `Declassify` act covers (the plan's `DeclassifyScope`)";
}

/// A principal set: who may hold the data at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Compartment {
    /// A tenant's private data.
    Tenant(TenantRef),
    /// A firm's private data.
    Firm(FirmRef),
    /// One desk's private data within its firm.
    Desk {
        /// The desk's firm.
        firm: FirmRef,
        /// The desk.
        desk: DeskRef,
    },
    /// A customer's data held by one desk.
    Customer {
        /// The desk's firm.
        firm: FirmRef,
        /// The desk holding the customer.
        desk: DeskRef,
        /// The customer.
        customer: CustomerId,
    },
}

impl Compartment {
    /// The firm whose private compartment this is, if it is one.
    #[must_use]
    pub const fn firm(&self) -> Option<FirmRef> {
        match self {
            Self::Tenant(_) => None,
            Self::Firm(firm) | Self::Desk { firm, .. } | Self::Customer { firm, .. } => Some(*firm),
        }
    }
}

/// A nonempty half-open MNPI window, ordered so it can sit in a label.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MnpiWindow {
    start: ConcreteTime,
    end: ConcreteTime,
}

impl MnpiWindow {
    /// A window whose start precedes its end.
    pub fn new(start: ConcreteTime, end: ConcreteTime) -> Result<Self, TimeError> {
        Interval::new(start, end).map(|_| Self { start, end })
    }

    /// The window as an interval.
    #[must_use]
    pub fn interval(&self) -> Interval<ConcreteTime> {
        Interval::new(self.start, self.end).expect("validated at construction")
    }
}

/// A handling rule: who among the holders is cleared to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RestrictionTag {
    /// Material nonpublic information about an issuer during a window.
    Mnpi {
        /// The issuer.
        issuer: IssuerRef,
        /// The window.
        window: MnpiWindow,
    },
    /// Confidential business information of a source.
    Cbi {
        /// The source.
        source: SourceId,
    },
    /// Personal data.
    PersonalData,
    /// Embargoed until an instant.
    Embargo {
        /// The embargo's end.
        until: ConcreteTime,
    },
}

/// A confidentiality label: compartments and restrictions, with the origins it was joined from.
///
/// The order and the readers depend on the two sets only; `provenance` is carried through joins as a record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfLabel {
    /// Principal sets.
    pub compartments: BTreeSet<Compartment>,
    /// Handling rules.
    pub restrictions: BTreeSet<RestrictionTag>,
    /// Where the label came from.
    pub provenance: BTreeSet<OriginRef>,
}

/// Memberships and clearances over a principal universe, against which readers are computed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Directory {
    universe: BTreeSet<PrincipalRef>,
    members: BTreeMap<Compartment, BTreeSet<PrincipalRef>>,
    cleared: BTreeMap<RestrictionTag, BTreeSet<PrincipalRef>>,
}

impl Directory {
    /// A directory over `universe`, with no memberships or clearances yet.
    #[must_use]
    pub fn new(universe: impl IntoIterator<Item = PrincipalRef>) -> Self {
        Self { universe: universe.into_iter().collect(), ..Self::default() }
    }

    /// Records the members of a compartment. Principals outside the universe are ignored.
    pub fn admit(&mut self, compartment: Compartment, members: impl IntoIterator<Item = PrincipalRef>) {
        let set = self.members.entry(compartment).or_default();
        set.extend(members.into_iter().filter(|p| self.universe.contains(p)));
    }

    /// Records the principals cleared for a restriction. Principals outside the universe are ignored.
    pub fn clear(&mut self, restriction: RestrictionTag, cleared: impl IntoIterator<Item = PrincipalRef>) {
        let set = self.cleared.entry(restriction).or_default();
        set.extend(cleared.into_iter().filter(|p| self.universe.contains(p)));
    }

    /// Every principal the directory knows.
    #[must_use]
    pub const fn universe(&self) -> &BTreeSet<PrincipalRef> {
        &self.universe
    }
}

/// An audited act that lowers a label (ADR-CLAIM-08): never a join.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declassify {
    /// The label being lowered.
    pub from: ConfLabel,
    /// The label it becomes.
    pub to: ConfLabel,
    /// Who authorized it.
    pub authority: PrincipalRef,
    /// Why (the plan's `ReasonId`); must not be blank.
    pub reason: String,
    /// What it covers.
    pub scope: ScopeRef,
}

impl ConfLabel {
    /// The empty label: no compartment, no restriction, readable by everyone.
    #[must_use]
    pub const fn public() -> Self {
        Self { compartments: BTreeSet::new(), restrictions: BTreeSet::new(), provenance: BTreeSet::new() }
    }

    /// A label from its compartments and restrictions, with no recorded origin.
    #[must_use]
    pub fn of(
        compartments: impl IntoIterator<Item = Compartment>,
        restrictions: impl IntoIterator<Item = RestrictionTag>,
    ) -> Self {
        Self {
            compartments: compartments.into_iter().collect(),
            restrictions: restrictions.into_iter().collect(),
            provenance: BTreeSet::new(),
        }
    }

    /// Whether this is the empty label.
    #[must_use]
    pub fn is_public(&self) -> bool {
        self.compartments.is_empty() && self.restrictions.is_empty()
    }

    /// Permitted flow: data under `self` may flow to `other` iff both of `self`'s sets are subsets of `other`'s.
    #[must_use]
    pub fn flows_to(&self, other: &Self) -> bool {
        self.compartments.is_subset(&other.compartments) && self.restrictions.is_subset(&other.restrictions)
    }

    /// The least upper bound: the union of both sets (and of the origins). It never removes a restriction.
    #[must_use]
    pub fn join(&self, other: &Self) -> Self {
        Self {
            compartments: self.compartments.union(&other.compartments).copied().collect(),
            restrictions: self.restrictions.union(&other.restrictions).copied().collect(),
            provenance: self.provenance.union(&other.provenance).copied().collect(),
        }
    }

    /// The Fence's join (P3C §22.6): the lattice join, refused 702 when it would hold two firms' private
    /// compartments.
    pub fn join_fenced(&self, other: &Self) -> Result<Self, RefusalCode> {
        let joined = self.join(other);
        let firms: BTreeSet<FirmRef> = joined.compartments.iter().filter_map(Compartment::firm).collect();
        if firms.len() > 1 {
            return Err(RefusalCode::CrossFirmJoin);
        }
        Ok(joined)
    }

    /// The principals of `directory` in every compartment and cleared for every restriction. A compartment or
    /// restriction the directory does not list has no members, so it admits nobody.
    #[must_use]
    pub fn readers(&self, directory: &Directory) -> BTreeSet<PrincipalRef> {
        let none = BTreeSet::new();
        let mut readers = directory.universe.clone();
        for c in &self.compartments {
            let members = directory.members.get(c).unwrap_or(&none);
            readers.retain(|p| members.contains(p));
        }
        for r in &self.restrictions {
            let cleared = directory.cleared.get(r).unwrap_or(&none);
            readers.retain(|p| cleared.contains(p));
        }
        readers
    }

    /// Whether release auditing applies (P3C ADR-FENCE-08): any tenant, desk or customer compartment, or any CBI
    /// restriction.
    #[must_use]
    pub fn restricted_population(&self) -> bool {
        self.compartments
            .iter()
            .any(|c| matches!(c, Compartment::Tenant(_) | Compartment::Desk { .. } | Compartment::Customer { .. }))
            || self.restrictions.iter().any(|r| matches!(r, RestrictionTag::Cbi { .. }))
    }

    /// Relabels to `to`. Raising (or keeping) a label is a join and needs nothing. Lowering needs a `Declassify` act
    /// whose `from` and `to` carry these exact compartments and restrictions and whose reason is not blank; any other
    /// lowering refuses 408.
    pub fn lower(&self, to: &Self, act: Option<&Declassify>) -> Result<Self, RefusalCode> {
        if self.flows_to(to) {
            return Ok(self.join(to));
        }
        let same = |a: &Self, b: &Self| a.compartments == b.compartments && a.restrictions == b.restrictions;
        match act {
            Some(d) if same(&d.from, self) && same(&d.to, to) && !d.reason.trim().is_empty() => Ok(to.clone()),
            _ => Err(RefusalCode::DeclassifyUnaudited),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::IdMint;

    fn h(n: u8) -> ContentHash {
        ContentHash([n; 32])
    }

    #[test]
    fn the_six_atom_domain_has_62_restricted_labels() {
        let mut mint = IdMint::new(1).unwrap();
        let (f1, a, b) = (FirmRef(h(1)), mint.mint().unwrap(), mint.mint().unwrap());
        let window = MnpiWindow::new(ConcreteTime(0), ConcreteTime(1)).unwrap();
        let atoms: [ConfLabel; 6] = [
            ConfLabel::of([Compartment::Tenant(TenantRef(h(2)))], []),
            ConfLabel::of([Compartment::Desk { firm: f1, desk: DeskRef(h(3)) }], []),
            ConfLabel::of([Compartment::Desk { firm: f1, desk: DeskRef(h(4)) }], []),
            ConfLabel::of([], [RestrictionTag::Cbi { source: a }]),
            ConfLabel::of([], [RestrictionTag::Cbi { source: b }]),
            ConfLabel::of([], [RestrictionTag::Mnpi { issuer: IssuerRef(h(5)), window }]),
        ];
        let restricted = (0..64_u32)
            .filter(|mask| {
                let label = (0..6).filter(|i| mask & (1 << i) != 0).fold(ConfLabel::public(), |l, i| l.join(&atoms[i]));
                label.restricted_population()
            })
            .count();
        assert_eq!(restricted, 62);
    }

    #[test]
    fn two_firms_refuse_702_and_an_unaudited_lowering_408() {
        let (a, b) = (
            ConfLabel::of([Compartment::Firm(FirmRef(h(1)))], []),
            ConfLabel::of([Compartment::Firm(FirmRef(h(2)))], []),
        );
        assert_eq!(a.join_fenced(&b), Err(RefusalCode::CrossFirmJoin));
        assert_eq!(a.lower(&ConfLabel::public(), None), Err(RefusalCode::DeclassifyUnaudited));
        let act = Declassify {
            from: a.clone(),
            to: ConfLabel::public(),
            authority: PrincipalRef(h(9)),
            reason: "published by the firm".to_owned(),
            scope: ScopeRef(h(8)),
        };
        assert_eq!(a.lower(&ConfLabel::public(), Some(&act)), Ok(ConfLabel::public()));
        assert_eq!(b.lower(&ConfLabel::public(), Some(&act)), Err(RefusalCode::DeclassifyUnaudited));
    }
}
