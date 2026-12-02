//! GATE-CONF-LATTICE-01, M0 (plan P2.md:329, §7.3 ADR-CLAIM-08, INV-CLAIM-5; GPR EM-07): the product confidentiality
//! label in `fconc_core::conf`, against xtask's own bitmask model of it.
//!
//! - FX-CONF-LATTICE-01. The plan's 6-atom domain (Tenant t1, Desk{f1,d1}, Desk{f1,d2}, Cbi{A}, Cbi{B}, Mnpi{i})
//!   gives 2⁶ = 64 labels. xtask writes each as a 6-bit set; its join is bitwise or and its order is subset. On all
//!   4,096 pairs the module's join must be the label of the or and its `flows_to` the subset relation, and join must
//!   be commutative; on all 64 labels idempotent; on all 262,144 triples associative and the least upper bound
//!   (an upper bound of both, below every common upper bound). Over an 8-principal universe with seeded memberships,
//!   `readers` must equal xtask's intersection of the atoms' member sets, and `readers(a ∨ b) = readers(a) ∩
//!   readers(b)` on every pair. `restricted_population()` must be true on exactly 62 labels, false only on `{}` and
//!   `{Mnpi{i}}`, and preserved by every join.
//! - A property test on 10⁵ seeded pairs of labels over a wider domain (3 tenants, 2 firms with 2 desks and a customer
//!   each, the firms themselves, 3 CBI sources, 2 MNPI issuers, personal data, an embargo) and 16 principals: no join
//!   adds a reader, and `join_fenced` refuses 702 exactly when the join holds two firms' private compartments.
//! - FX-CONF-JOIN-01: Cbi(A) ∨ DeskPrivate(B, D), Cbi(A) ∨ Cbi(B), two desks of one firm, and customer secrecy ∨ MNPI
//!   are each representable (the fenced join accepts them and keeps both sides), with intersected readers, one of
//!   them empty.
//! - FX-CONF-FENCE-01: FirmPrivate(A) ∨ FirmPrivate(B) refuses 702 (exit 7); a label lowered without `Declassify`
//!   refuses 408 (exit 7), and so does one lowered under an act for another label or with a blank reason, while a
//!   matching act lowers it and a raise needs none.

use std::collections::BTreeSet;

use fconc_core::blake3::ContentHash;
use fconc_core::conf::{
    Compartment, ConfLabel, Declassify, DeskRef, Directory, FirmRef, IssuerRef, MnpiWindow, PrincipalRef,
    RestrictionTag, ScopeRef, TenantRef,
};
use fconc_core::ids::{CustomerId, IdMint, SourceId};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;

use super::units_gate::Rng;
use super::{CheckRun, violation};

const LAW: (&str, &str, i32) = ("GATE-CONF-LATTICE-01", "LatticeLawBroken", 8);
const JOIN: (&str, &str, i32) = ("GATE-CONF-LATTICE-01", "JoinDiffersFromModel", 8);
const READERS: (&str, &str, i32) = ("GATE-CONF-LATTICE-01", "ReadersDifferFromModel", 8);
const ADDED: (&str, &str, i32) = ("GATE-CONF-LATTICE-01", "JoinAddedReader", 8);
const RESTRICTED: (&str, &str, i32) = ("GATE-CONF-LATTICE-01", "RestrictedPopulationWrong", 8);
const FENCE: (&str, &str, i32) = ("GATE-CONF-LATTICE-01", "FenceDiffersFromModel", 8);
const KNOWN: (&str, &str, i32) = ("GATE-CONF-LATTICE-01", "KnownAnswerMismatch", 8);
// Refusals compared by number, with their exits.
const CROSS_FIRM: (u16, u8) = (702, 7);
const UNAUDITED: (u16, u8) = (408, 7);

/// The pass rule's property-test pairs.
pub const PAIRS: u32 = 100_000;
/// The fixed seed of the memberships and the property test.
pub const SEED: u64 = 0xC0F1_0001_5EED_0001;
/// The code whose behaviour this gate checks.
pub const SOURCES: [&str; 1] = ["crates/fconc-core/src/conf.rs"];

/// The label operations under test.
pub struct Lattice<'a> {
    /// The join.
    pub join: &'a dyn Fn(&ConfLabel, &ConfLabel) -> ConfLabel,
    /// The readers.
    pub readers: &'a dyn Fn(&ConfLabel, &Directory) -> BTreeSet<PrincipalRef>,
}

fn h(tag: u8, n: u64) -> ContentHash {
    let mut b = [0_u8; 32];
    b[0] = tag;
    b[1..9].copy_from_slice(&n.to_be_bytes());
    ContentHash(b)
}

fn principal(n: u64) -> PrincipalRef {
    PrincipalRef(h(0x50, n))
}

/// A label's atoms: one compartment or restriction each.
#[derive(Clone, Copy)]
enum Atom {
    C(Compartment),
    R(RestrictionTag),
}

fn label(atoms: &[Atom], mask: u64) -> ConfLabel {
    let on = |i: usize| mask & (1 << i) != 0;
    ConfLabel::of(
        atoms.iter().enumerate().filter_map(|(i, a)| match a {
            Atom::C(c) if on(i) => Some(*c),
            _ => None,
        }),
        atoms.iter().enumerate().filter_map(|(i, a)| match a {
            Atom::R(r) if on(i) => Some(*r),
            _ => None,
        }),
    )
}

/// A directory giving each atom a seeded member set over `n` principals, returned with the sets as bitmasks.
fn directory(rng: &mut Rng, atoms: &[Atom], n: u64) -> (Directory, Vec<u64>) {
    let mut d = Directory::new((0..n).map(principal));
    let mut sets = Vec::new();
    for a in atoms {
        let set = rng.next_u64() & ((1 << n) - 1);
        let members = (0..n).filter(|p| set & (1 << p) != 0).map(principal);
        match a {
            Atom::C(c) => d.admit(*c, members),
            Atom::R(r) => d.clear(*r, members),
        }
        sets.push(set);
    }
    (d, sets)
}

fn mask_of(readers: &BTreeSet<PrincipalRef>, n: u64) -> Option<u64> {
    let mut m = 0;
    for r in readers {
        m |= 1 << (0..n).find(|p| principal(*p) == *r)?;
    }
    Some(m)
}

/// xtask's readers: the intersection of the set atoms' member sets, everyone for the empty label.
fn model_readers(mask: u64, sets: &[u64], n: u64) -> u64 {
    sets.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).fold((1 << n) - 1, |acc, (_, s)| acc & s)
}

fn window(n: i64) -> MnpiWindow {
    MnpiWindow::new(ConcreteTime(n), ConcreteTime(n + 1_000_000)).expect("a nonempty window")
}

fn sources(n: usize) -> Vec<SourceId> {
    let mut mint = IdMint::new(0xC0F1).expect("a nonzero namespace");
    (0..n).map(|_| mint.mint().expect("a fresh sequence")).collect()
}

/// The plan's six atoms.
fn six() -> [Atom; 6] {
    let f1 = FirmRef(h(0x46, 1));
    let s = sources(2);
    [
        Atom::C(Compartment::Tenant(TenantRef(h(0x54, 1)))),
        Atom::C(Compartment::Desk { firm: f1, desk: DeskRef(h(0x44, 1)) }),
        Atom::C(Compartment::Desk { firm: f1, desk: DeskRef(h(0x44, 2)) }),
        Atom::R(RestrictionTag::Cbi { source: s[0] }),
        Atom::R(RestrictionTag::Cbi { source: s[1] }),
        Atom::R(RestrictionTag::Mnpi { issuer: IssuerRef(h(0x49, 1)), window: window(0) }),
    ]
}

#[derive(Default)]
struct Tally {
    problems: Vec<((&'static str, &'static str, i32), String)>,
    counts: std::collections::BTreeMap<&'static str, u32>,
}

impl Tally {
    fn problem(&mut self, kind: (&'static str, &'static str, i32), detail: String) {
        let n = self.counts.entry(kind.1).or_default();
        *n += 1;
        if *n <= 5 {
            self.problems.push((kind, detail));
        }
    }

    fn n(&self, kind: (&str, &str, i32)) -> u32 {
        self.counts.get(kind.1).copied().unwrap_or(0)
    }

    fn refused(&mut self, what: &str, got: Result<ConfLabel, RefusalCode>, want: (u16, u8)) -> bool {
        match got {
            Ok(_) => {
                self.problem(KNOWN, format!("{what} was accepted"));
                false
            }
            Err(c) if (c.number(), c.exit()) != want => {
                self.problem(KNOWN, format!("{what} refused {} (exit {}), not {}", c.number(), c.exit(), want.0));
                false
            }
            Err(_) => true,
        }
    }
}

/// FX-CONF-LATTICE-01 on the 64 labels. Returns the count of restricted labels.
fn exhaustive(rng: &mut Rng, l: &Lattice<'_>, t: &mut Tally) -> usize {
    let atoms = six();
    let labels: Vec<ConfLabel> = (0..64).map(|m| label(&atoms, m)).collect();
    let index = |x: &ConfLabel| labels.iter().position(|y| y == x);
    // The module's join table, as label indices.
    let mut table = [[0_usize; 64]; 64];
    for a in 0..64 {
        for b in 0..64 {
            let j = (l.join)(&labels[a], &labels[b]);
            match index(&j) {
                // The laws below run on the module's own results, so a wrong join cannot hide behind the model.
                Some(k) => {
                    if k != a | b {
                        t.problem(JOIN, format!("labels {a:06b} ∨ {b:06b}: the join is {k:06b}, not {:06b}", a | b));
                    }
                    table[a][b] = k;
                }
                None => {
                    t.problem(JOIN, format!("labels {a:06b} ∨ {b:06b}: the join is none of the 64 labels"));
                    table[a][b] = a | b;
                }
            }
            if labels[a].flows_to(&labels[b]) != (a & !b == 0) {
                t.problem(JOIN, format!("{a:06b} ≤ {b:06b}: flows_to differs from the subset relation"));
            }
        }
    }
    for a in 0..64 {
        if table[a][a] != a {
            t.problem(LAW, format!("{a:06b} ∨ itself is not itself"));
        }
        for b in 0..64 {
            if table[a][b] != table[b][a] {
                t.problem(LAW, format!("{a:06b} ∨ {b:06b} is not commutative"));
            }
            let j = table[a][b];
            if a & !j != 0 || b & !j != 0 {
                t.problem(LAW, format!("{a:06b} ∨ {b:06b} is not above both"));
            }
            for c in 0..64 {
                if table[table[a][b]][c] != table[a][table[b][c]] {
                    t.problem(LAW, format!("({a:06b} ∨ {b:06b}) ∨ {c:06b} is not associative"));
                }
                if a & !c == 0 && b & !c == 0 && j & !c != 0 {
                    t.problem(LAW, format!("{a:06b} ∨ {b:06b} is not below the common upper bound {c:06b}"));
                }
            }
        }
    }
    let (dir, sets) = directory(rng, &atoms, 8);
    let readers: Vec<Option<u64>> = labels.iter().map(|x| mask_of(&(l.readers)(x, &dir), 8)).collect();
    for (m, got) in readers.iter().enumerate() {
        if *got != Some(model_readers(m as u64, &sets, 8)) {
            t.problem(READERS, format!("label {m:06b}: readers differ from the members of its atoms"));
        }
    }
    for a in 0..64 {
        for b in 0..64 {
            let joined = mask_of(&(l.readers)(&(l.join)(&labels[a], &labels[b]), &dir), 8);
            if let (Some(j), Some(ra), Some(rb)) = (joined, readers[a], readers[b])
                && j != ra & rb
            {
                t.problem(ADDED, format!("readers({a:06b} ∨ {b:06b}) is not readers(a) ∩ readers(b)"));
            }
        }
    }
    let restricted: Vec<bool> = labels.iter().map(ConfLabel::restricted_population).collect();
    for (m, r) in restricted.iter().enumerate() {
        // Only the empty label and {Mnpi} (atom 5) are unrestricted.
        if *r != (m != 0 && m != 1 << 5) {
            t.problem(RESTRICTED, format!("label {m:06b}: restricted_population is {r}"));
        }
    }
    for a in 0..64 {
        for b in 0..64 {
            if (restricted[a] || restricted[b]) && !(l.join)(&labels[a], &labels[b]).restricted_population() {
                t.problem(RESTRICTED, format!("{a:06b} ∨ {b:06b} loses restricted_population"));
            }
        }
    }
    restricted.iter().filter(|r| **r).count()
}

/// The wider domain of the property test, with each atom's firm (if it is a firm's private compartment).
fn wide() -> Vec<(Atom, Option<u64>)> {
    let s = sources(3);
    let mut mint = IdMint::new(0xC057).expect("a nonzero namespace");
    let mut out = Vec::new();
    for t in 0..3 {
        out.push((Atom::C(Compartment::Tenant(TenantRef(h(0x54, t)))), None));
    }
    for f in 0..2 {
        let firm = FirmRef(h(0x46, f));
        out.push((Atom::C(Compartment::Firm(firm)), Some(f)));
        for d in 0..2 {
            let desk = DeskRef(h(0x44, f * 10 + d));
            out.push((Atom::C(Compartment::Desk { firm, desk }), Some(f)));
        }
        let customer: CustomerId = mint.mint().expect("a fresh sequence");
        out.push((Atom::C(Compartment::Customer { firm, desk: DeskRef(h(0x44, f * 10)), customer }), Some(f)));
    }
    for source in s {
        out.push((Atom::R(RestrictionTag::Cbi { source }), None));
    }
    for i in 0..2 {
        out.push((Atom::R(RestrictionTag::Mnpi { issuer: IssuerRef(h(0x49, i)), window: window(i as i64) }), None));
    }
    out.push((Atom::R(RestrictionTag::PersonalData), None));
    out.push((Atom::R(RestrictionTag::Embargo { until: ConcreteTime(86_400_000_000) }), None));
    out
}

/// The property test: `pairs` seeded pairs over the wider domain and 16 principals. Returns (pairs, fenced refusals).
fn property(rng: &mut Rng, l: &Lattice<'_>, t: &mut Tally, pairs: u32) -> (u32, u32) {
    let wide = wide();
    let atoms: Vec<Atom> = wide.iter().map(|(a, _)| *a).collect();
    let (dir, sets) = directory(rng, &atoms, 16);
    let firms = |m: u64| -> BTreeSet<u64> {
        wide.iter().enumerate().filter(|(i, _)| m & (1 << i) != 0).filter_map(|(_, (_, f))| *f).collect()
    };
    let span = (1_u64 << atoms.len()) - 1;
    let mut refused = 0;
    for n in 0..pairs {
        // Sparse labels: each atom present with probability 1/4.
        let pick = |rng: &mut Rng| rng.next_u64() & rng.next_u64() & span;
        let (a, b) = (pick(rng), pick(rng));
        let (la, lb) = (label(&atoms, a), label(&atoms, b));
        let j = (l.join)(&la, &lb);
        let r = |x: &ConfLabel| mask_of(&(l.readers)(x, &dir), 16);
        let (ra, rb, rj) = (r(&la), r(&lb), r(&j));
        if rj.zip(ra.zip(rb)).is_none_or(|(rj, (ra, rb))| rj & !(ra & rb) != 0) {
            t.problem(ADDED, format!("pair {n}: the join of {a:#x} and {b:#x} adds a reader"));
        }
        if rj != Some(model_readers(a | b, &sets, 16)) {
            t.problem(READERS, format!("pair {n}: readers of {:#x} differ from the members of its atoms", a | b));
        }
        let cross = firms(a | b).len() > 1;
        match la.join_fenced(&lb) {
            Err(c) if cross && (c.number(), c.exit()) == CROSS_FIRM => refused += 1,
            Ok(x) if !cross && x == la.join(&lb) => {}
            other => t.problem(
                FENCE,
                format!("pair {n}: join_fenced of {a:#x} and {b:#x} gave {:?}; two firms: {cross}", other.map(|_| ())),
            ),
        }
    }
    (pairs, refused)
}

/// FX-CONF-JOIN-01 and FX-CONF-FENCE-01. Returns the lines of arithmetic, named.
fn fixtures(t: &mut Tally) -> Vec<(String, String)> {
    let s = sources(2);
    let (a, b, d, d2) = (FirmRef(h(0x46, 0xA)), FirmRef(h(0x46, 0xB)), DeskRef(h(0x44, 0xD)), DeskRef(h(0x44, 0xE)));
    let customer: CustomerId = IdMint::new(0xC0C0).and_then(|mut m| m.mint()).expect("a fresh id");
    let cbi = |i: usize| ConfLabel::of([], [RestrictionTag::Cbi { source: s[i] }]);
    let desk = |desk| ConfLabel::of([Compartment::Desk { firm: b, desk }], []);
    let secret = ConfLabel::of([Compartment::Customer { firm: b, desk: d, customer }], []);
    let mnpi = ConfLabel::of([], [RestrictionTag::Mnpi { issuer: IssuerRef(h(0x49, 9)), window: window(0) }]);
    // Five principals: 0 holds desk D and source A; 1 holds desk D2 only; 2 holds both desks; 3 is cleared for both
    // sources; 4 holds the customer and the MNPI window.
    let mut dir = Directory::new((0..5).map(principal));
    dir.admit(Compartment::Desk { firm: b, desk: d }, [0, 2].map(principal));
    dir.admit(Compartment::Desk { firm: b, desk: d2 }, [1, 2].map(principal));
    dir.admit(Compartment::Customer { firm: b, desk: d, customer }, [4].map(principal));
    dir.clear(RestrictionTag::Cbi { source: s[0] }, [0, 3].map(principal));
    dir.clear(RestrictionTag::Cbi { source: s[1] }, [3].map(principal));
    for r in &mnpi.restrictions {
        dir.clear(*r, [4].map(principal));
    }
    let cases = [
        ("Cbi(A) ∨ DeskPrivate(B, D)", cbi(0), desk(d), vec![0]),
        ("Cbi(A) ∨ Cbi(B)", cbi(0), cbi(1), vec![3]),
        ("DeskPrivate(B, D) ∨ DeskPrivate(B, D2)", desk(d), desk(d2), vec![2]),
        ("customer secrecy ∨ MNPI", secret, mnpi, vec![4]),
    ];
    let mut kept = 0;
    let mut out = Vec::new();
    for (what, x, y, want) in cases {
        let want: BTreeSet<PrincipalRef> = want.into_iter().map(principal).collect();
        match x.join_fenced(&y) {
            Ok(j) if x.flows_to(&j) && y.flows_to(&j) && j.readers(&dir) == want => {
                if x.readers(&dir).intersection(&y.readers(&dir)).copied().collect::<BTreeSet<_>>() == want {
                    kept += 1;
                } else {
                    t.problem(KNOWN, format!("FX-CONF-JOIN-01 {what}: readers are not the intersection"));
                }
            }
            Ok(_) => t.problem(KNOWN, format!("FX-CONF-JOIN-01 {what}: the join drops a side or its readers")),
            Err(c) => t.problem(KNOWN, format!("FX-CONF-JOIN-01 {what}: refused {}", c.number())),
        }
    }
    // Each case above has one reader; an empty intersection: Cbi(B) ∨ DeskPrivate(B, D).
    let empty = cbi(1).join(&desk(d)).readers(&dir).is_empty();
    if !empty {
        t.problem(KNOWN, "FX-CONF-JOIN-01: Cbi(B) ∨ DeskPrivate(B, D) should have no reader".to_owned());
    }
    out.push(("join".to_owned(), format!(
        "FX-CONF-JOIN-01: Cbi(A) ∨ DeskPrivate(B, D), Cbi(A) ∨ Cbi(B), two desks of one firm and customer secrecy ∨ \
         MNPI each representable with intersected readers: {kept}/4; an empty intersection represented: {empty}"
    )));
    let (fa, fb) = (ConfLabel::of([Compartment::Firm(a)], []), ConfLabel::of([Compartment::Firm(b)], []));
    let mut hit = 0;
    hit += u32::from(t.refused("FirmPrivate(A) ∨ FirmPrivate(B)", fa.join_fenced(&fb), CROSS_FIRM));
    hit += u32::from(t.refused(
        "FirmPrivate(A) lowered to Public with no act",
        fa.lower(&ConfLabel::public(), None),
        UNAUDITED,
    ));
    let act = |from: &ConfLabel, reason: &str| Declassify {
        from: from.clone(),
        to: ConfLabel::public(),
        authority: principal(0),
        reason: reason.to_owned(),
        scope: ScopeRef(h(0x53, 1)),
    };
    let other = act(&fb, "released by firm B");
    let blank = act(&fa, " ");
    hit += u32::from(t.refused(
        "FirmPrivate(A) lowered under firm B's act",
        fa.lower(&ConfLabel::public(), Some(&other)),
        UNAUDITED,
    ));
    hit += u32::from(t.refused(
        "FirmPrivate(A) lowered under an act with a blank reason",
        fa.lower(&ConfLabel::public(), Some(&blank)),
        UNAUDITED,
    ));
    let good = act(&fa, "released by firm A");
    let lowered = fa.lower(&ConfLabel::public(), Some(&good)) == Ok(ConfLabel::public());
    let raised = ConfLabel::public().lower(&fa, None) == Ok(fa.clone());
    if !lowered || !raised {
        t.problem(KNOWN, format!("FX-CONF-FENCE-01: a matching act lowers: {lowered}; a raise needs no act: {raised}"));
    }
    out.push(("fence".to_owned(), format!(
        "FX-CONF-FENCE-01: FirmPrivate(A) ∨ FirmPrivate(B) refused 702 (exit 7), and a lowering with no act, another \
         label's act or a blank reason refused 408 (exit 7): {hit}/4; a matching act lowers: {lowered}; a raise needs \
         no act: {raised}"
    )));
    out
}

/// GATE-CONF-LATTICE-01 on `fconc_core::conf`, with `pairs` property-test pairs.
#[must_use]
pub fn check_conf(seed: u64, pairs: u32) -> CheckRun {
    check_conf_with(seed, pairs, &Lattice { join: &ConfLabel::join, readers: &ConfLabel::readers })
}

/// [`check_conf`] with the join and readers made through `l` (the fixtures use the module's own).
#[must_use]
pub fn check_conf_with(seed: u64, pairs: u32, l: &Lattice<'_>) -> CheckRun {
    let mut run = CheckRun::default();
    let mut t = Tally::default();
    let mut rng = Rng(seed);
    run.steps.push(("lattice".to_owned(), "all 64 labels of the plan's 6-atom domain".to_owned()));
    let restricted = exhaustive(&mut rng, l, &mut t);
    run.arith.push((
        "lattice".to_owned(),
        format!(
            "FX-CONF-LATTICE-01 on 64 labels, 4,096 pairs and 262,144 triples: joins or orders differing from xtask's \
             bitmask model {}, broken commutativity, associativity, idempotence or least upper bound {}; over 8 \
             principals, readers differing from the members' intersection {}, pairs where readers(a ∨ b) ≠ readers(a) \
             ∩ readers(b) {}; restricted_population true on {restricted} labels (false only on {{}} and {{Mnpi}}), \
             lost by a join or misjudged {}; pass rule: 0, 0, 0, 0, 62, 0",
            t.n(JOIN),
            t.n(LAW),
            t.n(READERS),
            t.n(ADDED),
            t.n(RESTRICTED)
        ),
    ));
    run.steps.push(("property".to_owned(), format!("{pairs} seeded pairs over an 18-atom domain and 16 principals")));
    let before = (t.n(ADDED), t.n(READERS));
    let (n, refused) = property(&mut rng, l, &mut t, pairs);
    run.arith.push((
        "property".to_owned(),
        format!(
            "{n} seeded label pairs, seed {seed:#018x}: joins that add a reader {}, readers differing from the \
             members' intersection {}; join_fenced refused 702 on the {refused} pairs holding two firms' private \
             compartments and otherwise returned the join, differing {}; pass rule: 0, 0, 0",
            t.n(ADDED) - before.0,
            t.n(READERS) - before.1,
            t.n(FENCE)
        ),
    ));
    run.arith.extend(fixtures(&mut t));
    run.arith.push(("known".to_owned(), format!("fixture mismatches {}; pass rule: 0", t.n(KNOWN))));
    for (kind, detail) in t.problems {
        run.violations.push(violation(kind, detail));
    }
    run
}
