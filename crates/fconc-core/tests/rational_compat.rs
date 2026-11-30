//! Regression tests for the existing units::rational API backed by widened exact arithmetic.

use fconc_core::refusal::RefusalCode;
use fconc_core::units::exact;
use fconc_core::units::rational::{QuantRule, Rational, Resolution, mul_div, quantize_half_even};

fn r(num: i128, den: i128) -> Rational {
    Rational::new(num, den).unwrap()
}

#[test]
fn reduced_sums_survive_overflowing_numerators_and_common_denominators() {
    assert_eq!(r(i128::MAX, 2).checked_add(r(i128::MAX, 2)).unwrap(), Rational::integer(i128::MAX));
    assert_eq!(r(i128::MAX, 2).checked_sub(r(i128::MAX, 3)).unwrap(), r(i128::MAX, 6));
    assert_eq!(r(i128::MAX, 2).checked_add(r(-i128::MAX, 3)).unwrap(), r(i128::MAX, 6));
    let p = (1i128 << 63) + 1;
    let q = p + 2;
    assert!(p.checked_mul(q).unwrap().checked_mul(2).is_none());
    assert_eq!(r(1, 2 * p).checked_add(r(1, 2 * q)).unwrap(), r((p + q) / 2, p * q));
}

#[test]
fn minimum_numerators_do_not_require_negation_or_an_intermediate_reciprocal() {
    let min = Rational::integer(i128::MIN);
    assert_eq!(min.checked_sub(min).unwrap(), Rational::ZERO);
    assert_eq!(min.checked_div(min).unwrap(), Rational::ONE);
    assert_eq!(r(i128::MIN, 7).checked_div(r(i128::MIN, 7)).unwrap(), Rational::ONE);
    assert_eq!(min.checked_add(Rational::integer(i128::MAX)).unwrap(), Rational::integer(-1));
    assert_eq!(r(i128::MIN, i128::MIN), Rational::ONE);
    assert_eq!(r(i128::MIN, -2), Rational::integer(1i128 << 126));
    assert_eq!(Rational::new(1, i128::MIN).unwrap_err().code, RefusalCode::QuantityOverflow);
}

#[test]
fn mul_div_reduces_the_whole_expression_before_checking_the_budget() {
    assert_eq!(mul_div(0, 1, i128::MIN).unwrap(), Rational::ZERO);
    assert_eq!(mul_div(i128::MIN, 1, i128::MIN).unwrap(), Rational::ONE);
    assert_eq!(mul_div(i128::MAX, i128::MIN, i128::MIN).unwrap(), Rational::integer(i128::MAX));
    assert_eq!(mul_div(i128::MIN, -1, -1).unwrap(), Rational::integer(i128::MIN));
    assert_eq!(mul_div(i128::MAX, i128::MAX, i128::MAX).unwrap(), Rational::integer(i128::MAX));
    assert_eq!(mul_div(i128::MAX, 2, 1).unwrap_err().code, RefusalCode::QuantityOverflow);
    assert_eq!(mul_div(1, 1, 0).unwrap_err().code, RefusalCode::QuantityOverflow);
}

#[test]
fn half_even_does_not_require_the_unrounded_step_fraction_to_fit() {
    let tiny = r(1, i128::MAX);
    let large_step = Resolution { quantum: i128::MAX };
    let event = quantize_half_even(tiny, large_step).unwrap();
    assert_eq!(event.output, 0);
    assert_eq!(event.residual, tiny);
    assert_eq!(event.resolution, large_step);
    assert_eq!(event.rule, QuantRule::HalfEven);

    // Legacy input-minus-output is representable; constructing the opposite signed residual first would fail.
    let negative = r(i128::MIN, i128::MAX);
    let event = quantize_half_even(negative, large_step).unwrap();
    assert_eq!(event.output, 0);
    assert_eq!(event.residual, negative);
    assert_eq!(Rational::integer(event.output).checked_add(event.residual).unwrap(), negative);
}

#[test]
fn existing_receipt_direction_and_struct_literals_are_preserved() {
    let input = r(50_000_000_000_000, 53);
    let event = quantize_half_even(input, Resolution { quantum: 1 }).unwrap();
    assert_eq!(event.output, 943_396_226_415);
    assert_eq!(event.residual, r(5, 53));
    assert_eq!(Rational::integer(event.output).checked_add(event.residual).unwrap(), input);

    let exact_input: exact::Rational = input.into();
    let exact_event = exact_input.quantize(exact::Resolution::UNIT, "compatibility-test").unwrap();
    assert_eq!(Rational::from(exact_event.residual), r(-5, 53));
    assert_eq!(event.output, exact_event.output);
    assert_eq!(Rational::from(exact_input), input);
    assert_eq!(format!("{input:?}"), "Rational { num: 50000000000000, den: 53 }");
}

#[test]
fn genuine_budget_failures_and_existing_invalid_resolution_code_remain() {
    for quantum in [0, -1, i128::MIN] {
        assert_eq!(
            quantize_half_even(Rational::ONE, Resolution { quantum }).unwrap_err().code,
            RefusalCode::QuantityOverflow
        );
    }
    assert_eq!(
        quantize_half_even(Rational::integer(i128::MAX), Resolution { quantum: 2 }).unwrap_err().code,
        RefusalCode::QuantityOverflow
    );
    assert_eq!(Rational::integer(i128::MIN).checked_neg().unwrap_err().code, RefusalCode::QuantityOverflow);
    assert_eq!(
        Rational::integer(i128::MAX).checked_add(Rational::ONE).unwrap_err().code,
        RefusalCode::QuantityOverflow
    );
    assert_eq!(Rational::ONE.checked_div(Rational::ZERO).unwrap_err().code, RefusalCode::QuantityOverflow);
}
