//! The arithmetic against `i128`, the solver against `solver::lp` at every budget, and answers worked out in Python.
use super::*;
use crate::gaterec::json::Json;
use crate::kernel::CancelProbe;
use crate::solver::lp::Row;
use crate::solver::lp::rawmix::outer::LotBox;
use crate::solver::lp::rawmix::{Band, Lot, Member};
use std::cell::Cell;

/// A small generator with a fixed start, so that every run sees the same cases.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 ^ (self.0 >> 29)).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 16
    }

    fn below(&mut self, end: u64) -> i128 {
        i128::from(self.next() % end)
    }

    /// Up to `bits` bits, either sign, often short or a round power of two.
    fn number(&mut self, bits: u32) -> i128 {
        let size = u32::try_from(self.below(u64::from(bits) + 1)).unwrap();
        let wide = (u128::from(self.next()) << 80) ^ (u128::from(self.next()) << 40) ^ u128::from(self.next());
        let kept = if size == 0 { 0 } else { wide & (u128::MAX >> (128 - size)) };
        let value = i128::try_from(if self.below(5) == 0 && size > 0 { 1 << (size - 1) } else { kept }).unwrap();
        if self.below(2) == 0 { value } else { -value }
    }
}

#[test]
fn whole_numbers_agree_with_i128_and_divide_evenly_beyond_it() {
    let mut draw = Draw(7);
    for _ in 0..20_000 {
        let (a, b) = (draw.number(62), draw.number(62));
        let (x, y) = (Int::new(a), Int::new(b));
        assert_eq!(x.to_i128(), Some(a));
        assert_eq!(x.times(&y), Int::new(a * b), "{a} x {b}");
        assert_eq!(x.minus(&y), Int::new(a - b), "{a} - {b}");
        assert_eq!(x.clone().negated(), Int::new(-a));
        assert_eq!((x.negative, x.is_positive(), x.is_zero()), (a < 0, a > 0, a == 0));
        if b != 0 {
            assert_eq!(Int::new(a * b).over(&y), x, "{a} x {b} / {b}");
        }
        let (mut p, mut q) = (a.unsigned_abs(), b.unsigned_abs());
        while q != 0 {
            (p, q) = (q, p % q);
        }
        assert_eq!(x.common(&y), Int::new(i128::try_from(p).unwrap()), "{a} and {b}");
    }
    for _ in 0..4_000 {
        let [a, b, c, d] = [120, 127, 90, 40].map(|bits| Int::new(draw.number(bits)));
        let long = a.times(&b).times(&c);
        assert_eq!(long.minus(&d).minus(&long), d.clone().negated());
        assert_eq!(long.minus(&d), d.minus(&long).negated());
        for divisor in [&a, &b, &c].into_iter().filter(|divisor| !divisor.is_zero()) {
            let others = long.over(divisor);
            assert_eq!(others.times(divisor), long);
            // The divisor goes into both, so their greatest common divisor is a multiple of it.
            let shared = long.common(&d.times(divisor));
            assert_eq!(shared.over(divisor).times(divisor), shared);
        }
    }
    assert_eq!(Int::new(i128::MAX).to_i128(), Some(i128::MAX));
    assert_eq!(Int::new(i128::MAX).minus(&Int::new(-1)).to_i128(), None);
    let half = Long::new(&Int::new(-6), &Int::new(12)).short().unwrap();
    assert_eq!((half.num(), half.den()), (-1, 2));
    let long = Int::new(i128::MAX).times(&Int::new(3));
    assert_eq!(Long::new(&long, &Int::new(6)).short().unwrap(), R::new(i128::MAX, 2).unwrap());
    assert_eq!(Long::new(&long, &Int::new(7)).short().unwrap_err().code, RefusalCode::QuantityOverflow);
}

fn small_program(draw: &mut Draw) -> Program {
    let (n, m) = (1 + draw.below(4) as usize, draw.below(6) as usize);
    let mut value = |spread: u64, less: i128| {
        let den = [1, 1, 2, 3, 10][draw.below(5) as usize];
        R::new(draw.below(spread) - less, den).unwrap()
    };
    Program {
        cost: (0..n).map(|_| value(9, 2)).collect(),
        rows: (0..m).map(|_| Row { a: (0..n).map(|_| value(9, 4)).collect(), limit: value(13, 6) }).collect(),
    }
}

/// A proof with one number moved. Now and then it still holds: the program's own check says so.
fn moved(proof: &Certificate, draw: &mut Draw) -> Certificate {
    let mut proof = proof.clone();
    let mut nudge = |values: &mut Vec<R>| {
        if !values.is_empty() {
            let at = draw.below(values.len() as u64) as usize;
            values[at] = values[at].checked_add(R::new(draw.below(3) * 2 - 1, 7).unwrap()).unwrap();
        }
    };
    match &mut proof {
        Certificate::Optimal { point, weights, cost } => match cost.num().rem_euclid(3) {
            0 => nudge(point),
            1 => nudge(weights),
            _ => *cost = cost.checked_add(R::ONE).unwrap(),
        },
        Certificate::Infeasible { weights } => nudge(weights),
        Certificate::Unbounded { point, direction } => {
            nudge(if point.iter().any(|value| *value > R::ZERO) { point } else { direction });
        }
    }
    proof
}

#[test]
fn fractions_are_ordered_and_rounded_as_i128_would_do_it() {
    let mut draw = Draw(11);
    for _ in 0..5_000 {
        let [a, c] = [draw.number(50), draw.number(50)];
        let [b, d] = [draw.number(40), draw.number(40)].map(|den| den.abs().max(1));
        let (x, y) = (Long::ratio(a, b), Long::ratio(c, d));
        assert_eq!(x.cmp(&y), (a * d).cmp(&(c * b)), "{a}/{b} and {c}/{d}");
        assert_eq!(x.minus(&y), Long::ratio(a * d - c * b, b * d));
        // Half goes away from 0, and the decimals say the same number.
        let size = (2_000 * a.abs() + b) / (2 * b);
        let nearest = if a < 0 { -size } else { size };
        assert_eq!(x.rounded(3), Some(nearest), "{a}/{b}");
        assert_eq!(x.decimal(3).replace('.', "").parse::<i128>().unwrap(), nearest, "{a}/{b}");
    }
    assert_eq!(Long::ratio(1, 3).rounded(40), None);
    assert!(Long::ratio(-1, 3) < Long::ratio(0, 1) && Long::ratio(2, 6) == Long::ratio(1, 3));
}

/// The same answer, incumbent or refusal at every number of pivots, not only the same least cost at the end.
#[test]
fn both_solvers_walk_the_same_way() {
    let mut draw = Draw(11);
    let mut seen = [0usize; 5];
    let mut spoiled = [0usize; 2];
    for _ in 0..3_000 {
        let program = small_program(&mut draw);
        for budget in 0..40 {
            let (old, new) = (program.solve_with_budget(budget), solve_wide(&program, budget));
            match (old, new) {
                (Ok(SolveOutcome::Complete(old)), Ok(SolveOutcome::Complete(new))) => {
                    assert_eq!(old, new, "{program:?}");
                    assert!(proven(&program, &Proof::from(&new)), "{program:?}");
                    let moved = moved(&new, &mut draw);
                    let holds = program.verify(&moved).is_ok();
                    assert_eq!(proven(&program, &Proof::from(&moved)), holds, "{program:?} {moved:?}");
                    spoiled[usize::from(holds)] += 1;
                    seen[match new {
                        Certificate::Optimal { .. } => 0,
                        Certificate::Infeasible { .. } => 1,
                        Certificate::Unbounded { .. } => 2,
                    }] += 1;
                    break;
                }
                (Ok(SolveOutcome::Budget(old)), Ok(SolveOutcome::Budget(new))) => {
                    assert_eq!((&old.point, old.cost), (&new.point, new.cost), "{program:?}");
                    // With a negative cost the older solver may find a bound in single-column rows; this one gives none.
                    if program.cost.iter().all(|cost| *cost >= R::ZERO) {
                        assert_eq!(old.lower_bound, new.lower_bound);
                    } else {
                        assert_eq!(new.lower_bound, None);
                    }
                    seen[3] += 1;
                }
                (Err(old), Err(new)) => {
                    assert_eq!(
                        (old.code, new.code),
                        (RefusalCode::SolveBudgetExhausted, RefusalCode::SolveBudgetExhausted)
                    );
                    seen[4] += 1;
                }
                (old, new) => panic!("{budget} pivots: {old:?} and {new:?} for {program:?}"),
            }
        }
    }
    assert_eq!(seen[..3].iter().sum::<usize>(), 3_000, "a program did not end within 40 pivots");
    assert!(seen.iter().all(|count| *count > 200), "{seen:?}");
    assert!(spoiled[0] > 1_500 && spoiled[1] > 50, "{spoiled:?}");
}

/// Says stop before the pivot after so many.
struct After(Cell<u32>);

impl CancelProbe for After {
    fn should_stop(&self) -> bool {
        let left = self.0.get();
        self.0.set(left.saturating_sub(1));
        left == 0
    }
}

/// Whoever stops the solver gets the point that a budget of as many pivots gives, or the same refusal.
#[test]
fn a_stop_from_outside_is_like_the_end_of_the_budget() {
    let mut draw = Draw(23);
    let mut seen = [0usize; 3];
    for _ in 0..400 {
        let program = small_program(&mut draw);
        for most in 0..8 {
            let probe = After(Cell::new(most));
            let told = solve_long(&program, &KernelCtl::new(WorkBudget::UNLIMITED, &probe));
            seen[match &told {
                Ok(SolveOutcome::Complete(_)) => 0,
                Ok(SolveOutcome::Budget(_)) => 1,
                Err(_) => 2,
            }] += 1;
            assert_eq!(told, solve_long(&program, &pivots(most)), "{most} pivots of {program:?}");
        }
    }
    assert!(seen.iter().all(|count| *count > 50), "{seen:?}");
}

fn number(value: &Json) -> R {
    let Json::Str(text) = value else { panic!("words, not {}", value.encode()) };
    let (num, den) = text.split_once('/').unwrap_or((text, "1"));
    R::new(num.parse().unwrap(), den.parse().unwrap()).unwrap()
}

fn numbers(value: &Json) -> Vec<R> {
    let Json::Arr(values) = value else { panic!("a list, not {}", value.encode()) };
    values.iter().map(number).collect()
}

/// `tools/recomp/wide_lp.py` worked these out with Python's fractions.
#[test]
fn raw_mixes_that_were_refused_have_the_answers_of_another_solver() {
    let text = include_str!("../../../../fixtures/solver/wide.json");
    let file = Json::parse(text).unwrap();
    let Some(Json::Arr(problems)) = file.get("problems") else { panic!("problems") };
    let (mut refused_before, mut optimal, mut stopped) = (0, 0, 0);
    for problem in problems {
        let name = problem.get("name").unwrap().encode();
        let Some(Json::Arr(rows)) = problem.get("rows") else { panic!("rows") };
        let program = Program {
            cost: numbers(problem.get("cost").unwrap()),
            rows: rows
                .iter()
                .map(|row| Row { a: numbers(row.get("a").unwrap()), limit: number(row.get("limit").unwrap()) })
                .collect(),
        };
        refused_before += usize::from(outgrown(&program.solve_with_budget(2_048)));
        let SolveOutcome::Complete(proof) = solve(&program, 2_048).unwrap() else { panic!("{name} did not end") };
        assert_eq!(proof, {
            let SolveOutcome::Complete(alone) = solve_wide(&program, 2_048).unwrap() else { panic!("{name}") };
            alone
        });
        match (problem.get("kind"), proof) {
            (Some(kind), Certificate::Optimal { point, cost, .. }) if *kind == Json::str("Optimal") => {
                assert_eq!(cost, number(problem.get("least_cost").unwrap()), "{name}");
                assert_eq!(point, numbers(problem.get("point").unwrap()), "{name}");
                optimal += 1;
            }
            (Some(kind), Certificate::Infeasible { .. }) if *kind == Json::str("Infeasible") => {}
            (kind, proof) => panic!("{name}: {kind:?} and {proof:?}"),
        }
        // Stopped at any step it shows a feasible mix or none, and never one that costs less than the least.
        if let Some(least) = problem.get("least_cost").filter(|least| **least != Json::Null).map(number) {
            let shown = (0..60).filter_map(|budget| match solve(&program, budget) {
                Ok(SolveOutcome::Budget(incumbent)) => Some(incumbent),
                Ok(SolveOutcome::Complete(_)) => None,
                Err(error) => {
                    assert_eq!(error.code, RefusalCode::SolveBudgetExhausted, "{name}");
                    None
                }
            });
            let shown: Vec<_> = shown.collect();
            stopped += shown.len();
            for incumbent in shown {
                assert!(program.inspect(&incumbent.point).unwrap().feasible && incumbent.cost >= least, "{name}");
            }
        }
    }
    assert!(refused_before >= 6 && optimal >= 6 && stopped >= 9, "{refused_before} {optimal} {stopped}");
}

fn lots(draw: &mut Draw) -> Vec<Lot> {
    ["limestone", "clay", "iron"]
        .iter()
        .zip([5, 8, 50])
        .map(|(id, cost)| Lot {
            id: (*id).into(),
            tonnes: R::integer(800 + draw.below(400)),
            cost: R::new(cost * 10 + draw.below(9), 10).unwrap(),
            custody: "pile".into(),
            loi_ref: "loi".into(),
        })
        .collect()
}

fn assays(draw: &mut Draw) -> BTreeMap<String, Assay> {
    let mut near = |tenths: i128| R::new(tenths * 10 + draw.below(9), 100).unwrap();
    BTreeMap::from([
        ("limestone".to_owned(), Assay { cao: near(480), sio2: near(60), al2o3: near(11), fe2o3: near(4) }),
        ("clay".to_owned(), Assay { cao: near(20), sio2: near(620), al2o3: near(170), fe2o3: near(60) }),
        ("iron".to_owned(), Assay { cao: near(10), sio2: near(80), al2o3: near(30), fe2o3: near(820) }),
    ])
}

/// Where both can answer, the way around `Blend`'s own solver gives the same rows, proof, ratios and bound.
#[test]
fn a_blend_reads_the_same_on_both_ways() {
    let mut draw = Draw(5);
    let (mut finite, mut boxed, mut stopped, mut outgrew) = (0, 0, 0, 0);
    for _ in 0..60 {
        let member = |id: &str, assays| Member { id: id.into(), support: "week".into(), assays };
        let mut blend = Blend {
            tonnes: R::integer(1_000),
            windows: [(900, 980), (20, 32), (11, 30)]
                .map(|(low, high)| Band { low: R::new(low, 10).unwrap(), high: R::new(high, 10).unwrap() }),
            floor_pct: [R::ONE; 3],
            lots: lots(&mut draw),
            members: vec![member("a", assays(&mut draw)), member("b", assays(&mut draw))],
        };
        for budget in [3, 12, 14, 15, 16, 17, 200] {
            match (blend.solve_with_budget(budget), blend_wide(&blend, budget)) {
                (Ok(SolveOutcome::Complete(old)), Ok(SolveOutcome::Complete(new))) => {
                    assert_eq!((&old.rows, Proof::from(&old.certificate)), (&new.rows, new.proof.clone()));
                    let long =
                        |member: &[(R, R); 3]| member.map(|(value, below)| (Long::from(value), Long::from(below)));
                    assert_eq!(old.checks.iter().map(long).collect::<Vec<_>>(), new.checks);
                    finite += new.checks.len();
                }
                (Ok(SolveOutcome::Budget(old)), Ok(SolveOutcome::Budget(new))) => {
                    assert_eq!(old, new);
                    assert!(new.lower_bound.unwrap().value > R::ZERO);
                    stopped += 1;
                }
                (Err(old), Ok(_)) if old.code == RefusalCode::QuantityOverflow => outgrew += 1,
                (Err(old), Err(new)) => assert_eq!(old.code, new.code),
                (old, new) => panic!("{:?} and {:?}", old.map(|_| ()), new.map(|_| ())),
            }
        }
        let low = std::mem::take(&mut blend.members).remove(0).assays;
        let wider = |value: R| value.checked_mul(R::new(101, 100).unwrap()).unwrap();
        let ranges = low.into_iter().map(|(lot, low)| {
            let high =
                Assay { cao: wider(low.cao), sio2: wider(low.sio2), al2o3: wider(low.al2o3), fe2o3: wider(low.fe2o3) };
            (lot, LotBox { low, high })
        });
        let outer = OuterBox { support: "a year".into(), assays: ranges.collect() };
        match (blend.solve_outer_with_budget(&outer, 200), blend_in_box_wide(&blend, &outer, 200)) {
            (Ok(SolveOutcome::Complete(old)), Ok(SolveOutcome::Complete(new))) => {
                assert_eq!((&old.rows, Proof::from(&old.certificate)), (&new.rows, new.proof.clone()));
                boxed += usize::from(new.checks.is_some());
                let faces = old.checks.map(|faces| {
                    faces.map(|face| [face.minimum, face.maximum, face.min_denominator_pct].map(Long::from))
                });
                let wide = new.checks.map(|faces| faces.map(|f| [f.minimum, f.maximum, f.min_denominator_pct]));
                assert_eq!(faces, wide);
            }
            (Err(old), Ok(_)) if old.code == RefusalCode::QuantityOverflow => outgrew += 1,
            (Err(old), Err(new)) => assert_eq!(old.code, new.code),
            (old, new) => panic!("{:?} and {:?}", old.map(|_| ()), new.map(|_| ())),
        }
    }
    assert!(finite > 20 && boxed > 10 && stopped > 10 && outgrew < 30, "{finite} {boxed} {stopped} {outgrew}");
}

#[test]
fn long_fractions_are_written_read_and_rounded() {
    let mut draw = Draw(3);
    let two_thirds = Long::from(R::new(2, 3).unwrap());
    for _ in 0..4_000 {
        let (a, b, c) = (draw.number(100), draw.number(60), draw.number(60));
        assert_eq!(Int::new(a).to_string(), a.to_string());
        assert_eq!(Int::read(&a.to_string()), Some(Int::new(a)));
        // A number times 10^45 has the same digits and 45 noughts.
        let noughts = Int::new(10i128.pow(30)).times(&Int::new(10i128.pow(15)));
        let long = Int::new(a).times(&noughts);
        let text = if a == 0 { "0".to_owned() } else { format!("{a}{}", "0".repeat(45)) };
        assert_eq!((long.to_string(), Int::read(&text)), (text, Some(long)));
        if c > 0 {
            let value = Long::new(&Int::new(b), &Int::new(c));
            let steps = (2 * b.abs() * 1_000 + c) / (2 * c);
            let sign = if b < 0 && steps > 0 { "-" } else { "" };
            assert_eq!(value.decimal(3), format!("{sign}{}.{:03}", steps / 1_000, steps % 1_000), "{b}/{c}");
            let short = R::new(b, c).unwrap();
            assert_eq!((Long::from(short), value.short().unwrap()), (value.clone(), short));
            let more = value.plus(&Long::from(R::ONE));
            assert_eq!(more, Long::from(R::new(b + c, c).unwrap()));
            assert_eq!(more.plus(&value.negated()), Long::from(R::ONE));
            let product = value.times(&more);
            assert_eq!(product.over(&two_thirds).unwrap().times(&two_thirds), product);
            let (above, below) = product.digits();
            assert_eq!(Long::read(&above, &below).unwrap(), product);
        }
    }
    let tiny = Long::new(&Int::new(1), &Int::new(i128::MAX).times(&Int::new(i128::MAX)));
    assert_eq!(tiny.short().unwrap_err().code, RefusalCode::QuantityOverflow);
    assert_eq!((tiny.decimal(3), tiny.digits().1.len()), ("0.000".to_owned(), 77));
    assert_eq!(tiny.negated().decimal(0), "0");
    let huge = Long::from(R::ONE).over(&tiny).unwrap();
    assert_eq!(huge.decimal(2), format!("{}.00", tiny.digits().1));
    assert!(tiny.over(&Long::from(R::ZERO)).is_err());
    for (above, below) in
        [("2", "4"), ("1", "0"), ("1", "-2"), ("01", "2"), ("-0", "1"), ("+1", "2"), ("", "1"), ("1 ", "2")]
    {
        let refused = Long::read(above, below).unwrap_err();
        assert_eq!(refused.code, RefusalCode::NonCanonicalExactInteger, "{above}/{below}");
    }
    let endless = Long::read(&"9".repeat(MOST_DIGITS + 1), "1").unwrap_err();
    assert_eq!(endless.code, RefusalCode::QuantityOverflow);
}

#[test]
fn malformed_programs_refuse_as_before() {
    let row = |a: &[i128], limit| Row { a: a.iter().map(|v| R::integer(*v)).collect(), limit: R::integer(limit) };
    let none = Program { cost: Vec::new(), rows: Vec::new() };
    let uneven = Program { cost: vec![R::ONE; 2], rows: vec![row(&[1], 1)] };
    for program in [none, uneven] {
        assert_eq!(solve_wide(&program, 9).unwrap_err().code, RefusalCode::SolverInputRefused);
        assert_eq!(solve(&program, 9).unwrap_err().code, RefusalCode::SolverInputRefused);
    }
    // Without rows the origin is the least; nothing needs a pivot.
    let free = Program { cost: vec![R::ONE], rows: Vec::new() };
    let SolveOutcome::Complete(Certificate::Optimal { point, cost, .. }) = solve_wide(&free, 0).unwrap() else {
        panic!("an optimum")
    };
    assert_eq!((point, cost), (vec![R::ZERO], R::ZERO));
}
