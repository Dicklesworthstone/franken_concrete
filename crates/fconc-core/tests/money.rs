//! Material pricing and dated FX known answers and basis attacks.
use fconc_core::blake3::hash_bytes;
use fconc_core::money::{
    Currency, FxQuote, MaterialPrice, Money, PriceBasis, PricePerTon, PriceYear, QUANTA_PER_MINOR,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, Interval};
use fconc_core::units::measure::TonBasis;
use fconc_core::units::rational::{Rational, Resolution, quantize_half_even};
use fconc_core::units::{Mass, MassBasis, Material, MoistureState, Quantity, Spatial, Support, Temporal};

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}
fn basis() -> MassBasis {
    MassBasis::new(
        Material::Aggregate,
        MoistureState::OvenDry,
        Support { spatial: Spatial::Plant, temporal: Temporal::Period },
    )
    .unwrap()
}
fn usd(q: i128) -> Money {
    Money::from_quanta(q, Currency::Usd, PriceYear::Nominal { year: 2024 }, PriceBasis::Delivered)
}
fn price(q: i128) -> MaterialPrice {
    MaterialPrice::new(PricePerTon { price: usd(q), ton: TonBasis::Metric }, basis(), hash_bytes(b"price fixture"))
        .unwrap()
}
fn quote() -> FxQuote {
    FxQuote::new(
        Currency::Usd,
        Currency::Cad,
        r(1_362_345_678_912, 1_000_000_000_000),
        2024,
        Interval::new(ConcreteTime::from_micros(100), ConcreteTime::from_micros(200)).unwrap(),
        hash_bytes(b"FX fixture"),
    )
    .unwrap()
}

#[test]
fn wide_mass_price_and_fx_known_answer() {
    let mass = Quantity::<Mass>::from_quanta(100_000_000_000_000_000_000, basis());
    let p = price(150_000_000);
    let (cost, receipt) = p.cost(&mass, None).unwrap();
    assert!(receipt.is_none());
    assert_eq!(cost.quanta(), 15_000_000_000_000_000);
    let (cad, receipt) = quote().convert(&cost, ConcreteTime::from_micros(100), None).unwrap();
    assert!(receipt.is_none());
    assert_eq!(cad.quanta(), 20_435_185_183_680_000);
    assert_eq!(cad.currency, Currency::Cad);
    assert_eq!(cad.basis, cost.basis);
    assert_eq!(cad.year, cost.year);
    assert_eq!(p.evidence(), hash_bytes(b"price fixture"));
    assert_eq!(quote().evidence(), hash_bytes(b"FX fixture"));
}

/// The plan's ask UA-FDIS-3 is one table of money scales for all sibling projects. This is what works without it:
/// `franken_distributor` keeps whole cents in an `i128`, and this project 10⁻⁴ of a cent.
#[test]
fn a_siblings_cents_cross_exactly_and_finer_amounts_go_back_only_with_a_receipt() {
    let from_cents = |cents: i128| {
        Money::from_major(r(cents, 100), Currency::Usd, PriceYear::Nominal { year: 2024 }, PriceBasis::Delivered)
    };
    let to_cents = |money: &Money| {
        let whole = Resolution { quantum: QUANTA_PER_MINOR };
        let event = quantize_half_even(Rational::integer(money.quanta()), whole).unwrap();
        (event.output / QUANTA_PER_MINOR, event.residual)
    };
    let most = i128::MAX / QUANTA_PER_MINOR;
    for cents in [0, 1, -1, 12_345, -99, 9_007_199_254_740_993, most, -most] {
        let here = from_cents(cents).unwrap();
        assert_eq!(here.quanta(), cents * QUANTA_PER_MINOR);
        assert_eq!(to_cents(&here), (cents, Rational::integer(0)));
    }
    assert_eq!(from_cents(most + 1).unwrap_err().code, RefusalCode::QuantityOverflow);
    // Half a cent goes to the even neighbour, and the receipt says what was left over.
    assert_eq!(to_cents(&usd(123_455_000)), (12_346, Rational::integer(-5_000)));
    assert_eq!(to_cents(&usd(123_445_000)), (12_344, Rational::integer(5_000)));
}

#[test]
fn full_width_price_divides_before_landing() {
    let mass = Quantity::<Mass>::from_quanta(i128::MAX, basis());
    assert_eq!(price(1_000_000_000_000).cost_exact(&mass).unwrap(), Rational::integer(i128::MAX));
}

#[test]
fn material_price_rejects_every_mass_axis() {
    let p = price(150_000_000);
    let mut variants = Vec::new();
    let mut b = basis();
    b.moisture = MoistureState::AsBatched;
    variants.push((b, RefusalCode::BasisMismatch));
    let mut b = basis();
    b.material = Material::Cement;
    variants.push((b, RefusalCode::BasisMismatch));
    let mut b = basis();
    b.support.spatial = Spatial::Nation;
    variants.push((b, RefusalCode::SupportMismatch));
    let mut b = basis();
    b.support.temporal = Temporal::Instant;
    variants.push((b, RefusalCode::SupportMismatch));
    for (b, code) in variants {
        assert_eq!(p.cost(&Quantity::from_quanta(1_000_000_000_000, b), None).unwrap_err().code, code);
    }
    let mut malformed = basis();
    malformed.material = Material::Co2;
    assert_eq!(
        MaterialPrice::new(p.per_ton().clone(), malformed, p.evidence()).unwrap_err().code,
        RefusalCode::BasisMismatch
    );
}

#[test]
fn price_requires_stated_ton_and_year() {
    let e = hash_bytes(b"p");
    assert_eq!(
        MaterialPrice::new(PricePerTon { price: usd(1), ton: TonBasis::Unstated }, basis(), e).unwrap_err().code,
        RefusalCode::TonBasisUnstated
    );
    let mut m = usd(1);
    m.year = PriceYear::Unstated;
    assert_eq!(
        MaterialPrice::new(PricePerTon { price: m, ton: TonBasis::Metric }, basis(), e).unwrap_err().code,
        RefusalCode::PriceYearUnstated
    );
}

#[test]
fn fractional_cost_requires_receipt_and_uses_half_even() {
    let p = price(1);
    let mass = Quantity::<Mass>::from_quanta(500_000_000_000, basis());
    assert_eq!(p.cost_exact(&mass).unwrap(), r(1, 2));
    assert_eq!(p.cost(&mass, None).unwrap_err().code, RefusalCode::QuantizationUnreceipted);
    let (m, ev) = p.cost(&mass, Some(Resolution { quantum: 1 })).unwrap();
    let ev = ev.unwrap();
    assert_eq!(m.quanta(), 0);
    assert_eq!(ev.input, r(1, 2));
    assert_eq!(ev.residual, r(1, 2)); // Legacy API records input - output.
    let negative = Quantity::<Mass>::from_quanta(-500_000_000_000, basis());
    let (m, ev) = p.cost(&negative, Some(Resolution { quantum: 1 })).unwrap();
    assert_eq!(m.quanta(), 0);
    assert_eq!(ev.unwrap().residual, r(-1, 2));
}

#[test]
fn declared_coarse_resolution_applies_to_integral_money() {
    let p = price(25_000);
    let mass = Quantity::<Mass>::from_quanta(1_000_000_000_000, basis());
    let (m, ev) = p.cost(&mass, Some(Resolution { quantum: 10_000 })).unwrap();
    assert_eq!(m.quanta(), 20_000);
    assert_eq!(ev.unwrap().residual, Rational::integer(5_000));
    assert_eq!(p.cost(&mass, Some(Resolution { quantum: 0 })).unwrap_err().code, RefusalCode::QuantityOverflow);
}

#[test]
fn fx_validity_is_half_open_and_year_and_direction_are_pinned() {
    let q = quote();
    for instant in [100, 199] {
        assert!(
            q.convert(&usd(1_000_000), ConcreteTime::from_micros(instant), Some(Resolution { quantum: 1 })).is_ok()
        );
    }
    for instant in [99, 200] {
        assert_eq!(
            q.convert(&usd(1_000_000), ConcreteTime::from_micros(instant), None).unwrap_err().code,
            RefusalCode::StaleEvidence
        );
    }
    let at = ConcreteTime::from_micros(150);
    let mut m = usd(1);
    m.currency = Currency::Cad;
    assert_eq!(q.convert(&m, at, None).unwrap_err().code, RefusalCode::BasisMismatch);
    for year in [PriceYear::Nominal { year: 2023 }, PriceYear::Real { base_year: 2024, deflator: "index".into() }] {
        m = usd(1);
        m.year = year;
        assert_eq!(q.convert(&m, at, None).unwrap_err().code, RefusalCode::BasisMismatch);
    }
    m = usd(1);
    m.year = PriceYear::Unstated;
    assert_eq!(q.convert(&m, at, None).unwrap_err().code, RefusalCode::PriceYearUnstated);
}

#[test]
fn positive_rate_and_distinct_currency_are_required() {
    for rate in [Rational::ZERO, Rational::integer(-1)] {
        assert_eq!(usd(1).convert(Currency::Cad, rate, None).unwrap_err().code, RefusalCode::BasisMismatch);
        assert_eq!(
            FxQuote::new(Currency::Usd, Currency::Cad, rate, 2024, quote().validity(), hash_bytes(b"x"))
                .unwrap_err()
                .code,
            RefusalCode::BasisMismatch
        );
    }
    assert!(
        FxQuote::new(Currency::Usd, Currency::Usd, Rational::ONE, 2024, quote().validity(), hash_bytes(b"x")).is_err()
    );
}

#[test]
fn jpy_scale_cancels_before_huge_amount_multiplication() {
    let (jpy, ev) = usd(i128::MAX).convert(Currency::Jpy, Rational::integer(100), None).unwrap();
    assert_eq!(jpy.quanta(), i128::MAX);
    assert!(ev.is_none());
    let jpy = Money::from_major(
        Rational::integer(100),
        Currency::Jpy,
        PriceYear::Nominal { year: 2024 },
        PriceBasis::Delivered,
    )
    .unwrap();
    assert_eq!(jpy.convert(Currency::Usd, r(1, 100), None).unwrap().0.quanta(), 1_000_000);
    for c in [Currency::Usd, Currency::Cad, Currency::Mxn, Currency::Eur] {
        assert_eq!(
            Money::from_major(Rational::ONE, c, PriceYear::Nominal { year: 2024 }, PriceBasis::MillNet)
                .unwrap()
                .quanta(),
            1_000_000
        );
    }
}

#[test]
fn subtraction_keeps_axes_and_handles_min_without_negating() {
    assert_eq!(usd(i128::MIN).checked_sub(&usd(i128::MIN)).unwrap().quanta(), 0);
    assert_eq!(usd(i128::MAX).checked_sub(&usd(-1)).unwrap_err().code, RefusalCode::QuantityOverflow);
    let mut mismatch = usd(1);
    mismatch.basis = PriceBasis::FobPlant;
    assert_eq!(usd(1).checked_sub(&mismatch).unwrap_err().code, RefusalCode::BasisMismatch);
}

#[test]
fn fx_cancels_across_amount_rate_and_scale_before_multiplication() {
    let resolution = Some(Resolution { quantum: 1 });
    // Building rate / 100 first would overflow its denominator, though q cancels 100.
    let tiny = r(1, i128::MAX);
    let (money, event) = usd(100).convert(Currency::Jpy, tiny, resolution).unwrap();
    assert_eq!(money.quanta(), 0);
    assert_eq!(event.unwrap().input, tiny);
    // Neither (q * rate) nor (rate / 100) fits, but the final reduced result does.
    let near_one = r(i128::MAX, i128::MAX - 1);
    let (money, event) = usd(100).convert(Currency::Jpy, near_one, resolution).unwrap();
    assert_eq!(money.quanta(), 1);
    let event = event.unwrap();
    assert_eq!(event.input, near_one);
    assert_eq!(event.residual, r(1, i128::MAX - 1));
    let (money, event) = usd(-100).convert(Currency::Jpy, near_one, resolution).unwrap();
    assert_eq!(money.quanta(), -1);
    assert_eq!(event.unwrap().input, r(-i128::MAX, i128::MAX - 1));
}

#[test]
fn zero_fx_amount_never_overflows_a_rate_or_currency_scale() {
    let rates = [r(1, i128::MAX), r(i128::MAX, i128::MAX - 1), Rational::integer(i128::MAX)];
    for rate in rates {
        let (zero, receipt) = usd(0).convert(Currency::Jpy, rate, None).unwrap();
        assert_eq!(zero.quanta(), 0);
        assert!(receipt.is_none());
        let zero_jpy = Money::from_quanta(0, Currency::Jpy, PriceYear::Nominal { year: 2024 }, PriceBasis::Delivered);
        assert_eq!(zero_jpy.convert(Currency::Usd, rate, None).unwrap().0.quanta(), 0);
    }
    // Zero still obeys the declared resolution and the positive-rate guard.
    assert!(usd(0).convert(Currency::Jpy, Rational::ONE, Some(Resolution { quantum: 0 })).is_err());
    assert!(usd(0).convert(Currency::Jpy, Rational::ZERO, None).is_err());
}

#[test]
fn signed_minimum_fx_identity_survives_minor_unit_cancellation() {
    let (jpy, receipt) = usd(i128::MIN).convert(Currency::Jpy, Rational::integer(100), None).unwrap();
    assert_eq!(jpy.quanta(), i128::MIN);
    assert!(receipt.is_none());
    let (usd, receipt) = jpy.convert(Currency::Usd, r(1, 100), None).unwrap();
    assert_eq!(usd.quanta(), i128::MIN);
    assert!(receipt.is_none());
}

#[test]
fn fx_refuses_only_when_the_reduced_result_is_out_of_range() {
    assert_eq!(
        usd(i128::MAX).convert(Currency::Jpy, Rational::integer(10_000), None).unwrap_err().code,
        RefusalCode::QuantityOverflow
    );
    assert_eq!(
        usd(1).convert(Currency::Jpy, r(1, i128::MAX), Some(Resolution { quantum: 1 })).unwrap_err().code,
        RefusalCode::QuantityOverflow
    );
}
