//! Additional exact arithmetic regressions, independent of the quantity basis implementation.
//!
//! The existing units/gate corpus stays unchanged. The Fraction oracle exercises
//! normalized results or checked refusals; these cases cover cancellation that
//! previously failed before a representable final result could be reduced.

use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::rational::{Resolution, mul_div, quantize_half_even};
use fconc_core::units::{QuantityError, Rational, parse_exact_integer};

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn assert_overflow<T: std::fmt::Debug>(result: Result<T, QuantityError>) {
    assert_eq!(result.unwrap_err().refusal_code(), RefusalCode::QuantityOverflow);
}

#[test]
fn normalized_endpoints_and_existing_accessors_agree() {
    assert_eq!(r(2, -4), r(-1, 2));
    assert_eq!(r(i128::MIN, i128::MIN), Rational::ONE);
    assert_eq!(r(0, i128::MIN), Rational::ZERO);
    assert_eq!(Rational::integer(i128::MIN), Rational::from_integer(i128::MIN));
    assert_eq!(r(3, 7).num(), r(3, 7).numerator());
    assert_eq!(r(3, 7).den(), r(3, 7).denominator());
    assert!(!r(3, 7).is_integer());
    assert_eq!(r(21, 7).exact_integer().unwrap(), 3);
    assert_eq!(r(1, 3).exact_integer().unwrap_err().code, RefusalCode::QuantizationUnreceipted);
    assert_overflow(Rational::new(1, i128::MIN));
    assert_overflow(Rational::new(i128::MIN, -1));
    assert_overflow(Rational::new(1, 0));
    assert_overflow(r(i128::MIN, 1).checked_neg());
}

#[test]
fn widened_sum_reduces_before_enforcing_the_final_budget() {
    let top = i128::MAX;
    // The unreduced numerator is 2 * MAX, but the result is MAX.
    assert_eq!(r(top, 2).checked_add(r(top, 2)).unwrap(), Rational::integer(top));
    // Even the least common denominator is too large; the reduced sum still fits.
    let g = (top / 15) * 5;
    assert_eq!(r(1, 2 * g).checked_add(r(1, 3 * g)).unwrap(), r(1, (g / 5) * 6));
    assert_eq!(r(top, top - 1).checked_mul(r(top - 1, top)).unwrap(), Rational::ONE);
    assert_overflow(r(top, 1).checked_add(Rational::ONE));
    assert_overflow(r(top, 1).checked_mul(r(2, 1)));
}

#[test]
fn subtraction_and_division_do_not_negate_or_invert_min_first() {
    let min = Rational::integer(i128::MIN);
    assert_eq!(min.checked_sub(min).unwrap(), Rational::ZERO);
    assert_eq!(min.checked_div(min).unwrap(), Rational::ONE);
    assert_eq!(Rational::ZERO.checked_div(min).unwrap(), Rational::ZERO);
    assert_overflow(Rational::integer(i128::MAX).checked_sub(min));
    assert_overflow(min.checked_div(Rational::integer(-1)));
    assert_overflow(min.checked_div(Rational::ZERO));
}

#[test]
fn multiply_then_divide_reduces_signed_denominator_endpoints_once() {
    assert_eq!(mul_div(2, 1, i128::MIN).unwrap(), r(-1, 1_i128 << 126));
    assert_eq!(mul_div(i128::MIN, -1, i128::MIN).unwrap(), Rational::integer(-1));
    assert_eq!(mul_div(0, 1, i128::MIN).unwrap(), Rational::ZERO);
    assert_overflow(mul_div(i128::MAX, i128::MAX, 1));
    assert_overflow(mul_div(1, 2, 0));
}

#[test]
fn independent_python_fraction_oracle_covers_arithmetic_and_ordering() {
    let mut checked = 0;
    for (line_no, line) in include_str!("golden/rational_oracle.tsv").lines().enumerate() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let columns: Vec<_> = line.split('\t').collect();
        let a = r(columns[1].parse().unwrap(), columns[2].parse().unwrap());
        let b = r(columns[3].parse().unwrap(), columns[4].parse().unwrap());
        checked += 1;
        if columns[0] == "cmp" {
            assert_eq!(a.cmp(&b) as i8, columns[5].parse::<i8>().unwrap(), "oracle line {}", line_no + 1);
            continue;
        }
        let actual = match columns[0] {
            "add" => a.checked_add(b),
            "sub" => a.checked_sub(b),
            "mul" => a.checked_mul(b),
            "div" => a.checked_div(b),
            other => panic!("unknown oracle operation {other}"),
        };
        if matches!(columns[5], "overflow" | "zero") {
            assert_eq!(actual.unwrap_err().code, RefusalCode::QuantityOverflow, "oracle line {}: {line}", line_no + 1);
        } else {
            assert_eq!(
                actual.unwrap(),
                r(columns[5].parse().unwrap(), columns[6].parse().unwrap()),
                "oracle line {}: {line}",
                line_no + 1
            );
        }
    }
    assert_eq!(checked, 2480, "the complete independent oracle corpus must run");
}

#[test]
fn exact_ordering_does_not_subtract_or_overflow_cross_products() {
    let top = i128::MAX;
    assert!(r(top, top - 1) > Rational::ONE);
    assert!(r(-top, top - 1) < Rational::integer(-1));
    assert!(Rational::integer(i128::MIN) < Rational::integer(i128::MAX));
    assert_eq!(r(2, 6).cmp(&r(1, 3)), std::cmp::Ordering::Equal);
}

#[test]
fn decimal_parser_is_exact_without_float_or_integer_spelling_ambiguity() {
    assert_eq!(Rational::parse_decimal("5000.001").unwrap(), r(5_000_001, 1000));
    assert_eq!(Rational::parse_decimal("-2.500").unwrap(), r(-5, 2));
    assert_eq!(Rational::parse_decimal("0.00").unwrap(), Rational::ZERO);
    for value in [i128::MIN, i128::MAX, -1, 0, (1_i128 << 53) + 1] {
        assert_eq!(Rational::parse_decimal(&value.to_string()).unwrap(), Rational::integer(value));
        assert_eq!(parse_exact_integer(&value.to_string()).unwrap(), value);
    }
    for bad in ["", "+1", "01", "-0", "-0.0", ".5", "1.", "1e3", " 1", "1 ", "1.2.3", "NaN", "inf"] {
        assert_eq!(Rational::parse_decimal(bad).unwrap_err().code, RefusalCode::NonCanonicalExactInteger, "{bad}");
    }
    assert_overflow(Rational::parse_decimal("0.000000000000000000000000000000000000001"));
}

#[test]
fn decimal_reduction_precedes_the_storage_budget() {
    assert_eq!(Rational::parse_decimal("0.000000000000000000000000000000000000011754943508222875079687365372222456778186655567720875215087517062784172594547271728515625").unwrap(), r(1, 1_i128 << 126));
    assert_eq!(
        Rational::parse_decimal("0.000000000000000000000000000000000000018014398509481984").unwrap(),
        r(1, 5_i128.pow(54))
    );
    assert_eq!(Rational::parse_decimal(&format!("0.{}25", "0".repeat(37))).unwrap(), r(1, 4 * 10_i128.pow(37)));
    assert_eq!(Rational::parse_decimal(&format!("12.5{}", "0".repeat(500))).unwrap(), r(25, 2));
    assert_overflow(Rational::parse_decimal(&format!("0.{}1", "0".repeat(126))));
    assert_overflow(Rational::parse_decimal("170141183460469231731687303715884105728"));
}

#[test]
fn half_even_keeps_the_existing_receipt_contract_at_extreme_resolutions() {
    let huge = Resolution { quantum: i128::MAX };
    let tiny = r(1, i128::MAX);
    let event = quantize_half_even(tiny, huge).unwrap();
    assert_eq!(event.output, 0);
    assert_eq!(event.residual, tiny);
    assert_eq!(Rational::integer(event.output).checked_add(event.residual).unwrap(), event.input);
    let endpoint = quantize_half_even(Rational::integer(i128::MIN), Resolution { quantum: 1 }).unwrap();
    assert_eq!(endpoint.output, i128::MIN);
    assert_eq!(endpoint.residual, Rational::ZERO);
    assert_overflow(quantize_half_even(Rational::integer(i128::MAX), Resolution { quantum: 2 }));
    assert_overflow(quantize_half_even(Rational::ONE, Resolution { quantum: 0 }));
}

#[test]
fn half_even_is_sign_symmetric_and_receipts_reconstruct_the_exact_input() {
    for n in 0..50 {
        let input = r(2 * n + 1, 2);
        let pos = quantize_half_even(input, Resolution { quantum: 1 }).unwrap();
        let neg = quantize_half_even(input.checked_neg().unwrap(), Resolution { quantum: 1 }).unwrap();
        assert_eq!(pos.output + neg.output, 0);
        assert_eq!(pos.output % 2, 0);
        assert_eq!(pos.residual.checked_add(neg.residual).unwrap(), Rational::ZERO);
        assert_eq!(Rational::integer(pos.output).checked_add(pos.residual).unwrap(), pos.input);
    }
}

#[test]
fn time_accessors_preserve_existing_checked_utc_semantics() {
    let instant = ConcreteTime::from_micros(i64::MIN);
    assert_eq!(instant, ConcreteTime(i64::MIN));
    assert_eq!(instant.micros(), i64::MIN);
    assert_eq!(Span::from_micros(-20), Span(-20));
    assert_eq!(Span::from_micros(-20).micros(), -20);
    assert_eq!(
        ConcreteTime::from_micros(10).checked_sub(Span::from_micros(20)).unwrap(),
        ConcreteTime::from_micros(-10)
    );
    assert_eq!(instant.checked_sub(Span::from_micros(1)).unwrap_err().code, RefusalCode::TimeOverflow);
}

#[test]
fn receipt_formats_keep_their_documented_residual_directions() {
    use fconc_core::units::exact;
    let input = r(5, 2);
    let canonical = exact::Rational::from(input);
    assert_eq!(Rational::from(canonical), input);
    let legacy = quantize_half_even(input, Resolution { quantum: 1 }).unwrap();
    let caused = canonical.quantize(exact::Resolution::UNIT, "strength-report").unwrap();
    assert_eq!(legacy.output, caused.output);
    assert_eq!(legacy.residual, Rational::from(caused.residual).checked_neg().unwrap());
    caused.verify().unwrap();
}
