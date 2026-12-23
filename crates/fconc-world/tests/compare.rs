//! The paired comparison of two dispatchers, against days worked by hand.

use fconc_world::compare::{Both, Hundredths, Paired, paired};
use fconc_world::score::Money;

fn days(first: impl IntoIterator<Item = i64>, second: impl IntoIterator<Item = i64>) -> Vec<Both> {
    let money = |sales| Money { sales, ..Money::default() };
    first.into_iter().zip(second).zip(0..).map(|((a, b), seed)| (seed, [money(a), money(b)])).collect()
}

fn result(first: impl IntoIterator<Item = i64>, second: impl IntoIterator<Item = i64>) -> Paired {
    paired(&days(first, second)).expect("two days or more")
}

/// 15 days better by 100 and 15 by 300. The mean is 200, the variance 30 × 100² / 29 = 10,344.83, the deviation 101.71,
/// and 1.96 standard errors are 1.96 × 101.7095 / √30 = 36.40.
#[test]
fn thirty_days_by_hand() {
    let result = result([0; 30], (0..30).map(|day| if day < 15 { 100 } else { 300 }));
    assert_eq!(result.days, 30);
    assert_eq!(
        [result.first, result.second, result.difference],
        [Hundredths(0), Hundredths(20_000), Hundredths(20_000)]
    );
    assert_eq!(result.deviation, Hundredths(10_171));
    assert_eq!(result.interval, Some([Hundredths(16_360), Hundredths(23_640)]));
    assert_eq!(result.gain, Some(Hundredths(100)), "a first dispatcher that never varies takes nothing away");
}

/// The first dispatcher earns 0, 100, 200, 300 and the second 10 more on odd days: variance 16,666.67 and 17,366.67
/// apart, 33.33 paired.
#[test]
fn pairing_takes_away_what_the_days_share() {
    let result = result([0, 100, 200, 300], [0, 110, 200, 310]);
    assert_eq!((result.difference, result.deviation), (Hundredths(500), Hundredths(577)));
    assert_eq!(result.gain, Some(Hundredths(102_100)));
    assert_eq!(result.interval, None, "four days are too few for an interval");
}

#[test]
fn a_constant_difference_has_no_gain() {
    let result = result([7, 9, 30], [2, 4, 25]);
    assert_eq!((result.difference, result.deviation, result.gain), (Hundredths(-500), Hundredths(0), None));
}

/// Eighths of a cent: 0.125 goes to 0.12 and 0.375 to 0.38, and the same below zero.
#[test]
fn a_tie_goes_to_the_even_digit_and_prints_with_its_sign() {
    for (sum, text) in [(1, "0.12"), (3, "0.38"), (-1, "-0.12"), (-3, "-0.38"), (-8, "-1.00"), (12_345, "1543.12")] {
        let result = result([0; 8], [sum, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(result.difference.to_string(), text);
    }
}

#[test]
fn one_day_or_money_too_large_to_square_gives_nothing() {
    assert_eq!(paired(&days([1], [2])), None);
    assert_eq!(paired(&days([i64::MAX, 0], [i64::MIN + 1, 0])), None);
}
