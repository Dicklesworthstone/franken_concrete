//! Two hours of a mill on a tariff, worked out by hand (plan §44.56, BD-143). `crates/fconc-cli/tests/mill_bill.rs` has
//! whole years.

use fconc_core::kernel::{By, KernelCtl, Never, Stopped, WorkBudget};
use fconc_world::mill_bill::{Hour, Mean, Mill, ONE, Period, Rule, work_out};

/// It has to run half of the time, and its silo holds 12 hours of its output, or 1,200. A start costs $2. It breaks once
/// in 10 hours and then stands for that hour only. An hour's lack costs $10.
const MILL: Mill = Mill { share: 50, days: 1, start: 200_000, gap: 10, repair: 1, lost: 1_000_000 };
/// An hour of running costs $1 and a month's first one $5 more.
const TARIFF: [Period; 1] = [Period { energy: 100_000, month: 500_000 }];

fn year(months: &[u8], rule: Rule) -> Mean {
    let hours: Vec<Hour> = months.iter().map(|&month| Hour { period: 0, month }).collect();
    work_out(&MILL, &hours, &TARIFF, rule, &[], &KernelCtl::free()).unwrap().0
}

fn mean(cost: i64, starts: i64, hours: i64, months: i64) -> Mean {
    Mean { cost, starts, short: 0, hours: vec![hours], months: vec![months] }
}

/// The silo begins with 600, worth $6. Running costs 1 + 2 + 5 and leaves 650, worth $6.50: $1.50. If the mill breaks,
/// 550 are left: -$5.50. Nine tenths of the one and a tenth of the other are $0.80.
#[test]
fn one_hour_by_hand() {
    assert_eq!(year(&[1], Rule::UntilFull), mean(80_000, 9 * ONE / 10, 9 * ONE / 10, 9 * ONE / 10));
    // To stand costs less, for what is left is worth less than the charge.
    assert_eq!(year(&[1], Rule::Best), mean(-550_000, 0, 0, 0));
    assert_eq!(year(&[1], Rule::NeverIn(0)), mean(-550_000, 0, 0, 0));
}

/// In the same month the second hour costs no charge if the first one has paid it. In the next month it does.
#[test]
fn a_month_is_paid_once() {
    assert_eq!(year(&[1, 1], Rule::UntilFull), mean(193_000, 990_000, 1_800_000, 990_000));
    assert_eq!(year(&[1, 2], Rule::UntilFull), mean(598_000, 990_000, 1_800_000, 1_800_000));
}

/// With an empty silo in the second hour, an hour that lacks half of its output costs $5. That is less than a charge that
/// nothing else needs, and more than an hour in a month that is paid.
#[test]
fn the_silo_says_when_to_run() {
    let hours = [Hour { period: 0, month: 1 }; 2];
    let asked = [(0, 0), (0, 1), (1, 0), (1, 1)];
    let (_, found) = work_out(&MILL, &hours, &TARIFF, Rule::Best, &asked, &KernelCtl::free()).unwrap();
    assert_eq!(found, [vec![(0, 0)], vec![(0, 1)], vec![], vec![(0, 0)]]);
    // Whoever may never run lacks the second hour's half too.
    let empty = Mill { days: 1, share: 50, ..MILL };
    let never = |ctl: &KernelCtl| work_out(&empty, &[hours[0]; 13], &TARIFF, Rule::NeverIn(0), &[], ctl);
    let (told, _) = never(&KernelCtl::new(WorkBudget::steps(13), &Never)).unwrap();
    assert_eq!((told.cost, told.short), (500_000, ONE / 2));
    // Thirteen hours are thirteen steps. With fewer there is no answer.
    let stopped = never(&KernelCtl::new(WorkBudget::steps(12), &Never));
    assert_eq!(stopped.unwrap_err(), Stopped { done: 12, by: By::Budget });
}
