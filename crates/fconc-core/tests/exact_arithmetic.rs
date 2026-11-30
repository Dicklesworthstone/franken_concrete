//! Known answers for ADR-UNIT-13/14 and boundary cases for the checked arithmetic size budget.

use fconc_core::refusal::RefusalCode;
use fconc_core::units::exact::{
    ExactError, QuantRule, Rational, Resolution, apportion, format_i128, format_json_i128, mul_div, mul_div_exact,
    parse_i128, parse_json_i128, verify_allocation,
};
use std::cmp::Ordering;

fn r(num: i128, den: i128) -> Rational {
    Rational::new(num, den).unwrap()
}

#[test]
fn normalization_and_checked_boundaries_include_i128_min() {
    assert_eq!(r(-6, -8), r(3, 4));
    assert_eq!(r(0, i128::MIN), Rational::from_integer(0));
    assert_eq!(r(i128::MIN, i128::MIN), Rational::from_integer(1));
    assert_eq!(r(2, i128::MIN), r(-1, 1i128 << 126));
    assert_eq!(Rational::new(1, i128::MIN), Err(ExactError::Overflow));
    assert_eq!(Rational::new(i128::MIN, -1), Err(ExactError::Overflow));
    assert_eq!(Rational::new(0, 0), Err(ExactError::DivisionByZero));
    assert_eq!(r(1, 1).checked_div(r(0, 1)), Err(ExactError::DivisionByZero));
    assert_eq!(r(i128::MIN, 1).checked_neg(), Err(ExactError::Overflow));
    assert_eq!(r(i128::MAX, 1).checked_add(r(1, 1)), Err(ExactError::Overflow));
    assert_eq!(r(i128::MIN, 1).checked_sub(r(1, 1)), Err(ExactError::Overflow));
    assert_eq!(r(i128::MAX, 1).checked_add(r(i128::MIN, 1)).unwrap(), r(-1, 1));
    assert_eq!(r(i128::MIN, 1).checked_sub(r(i128::MIN, 1)).unwrap(), r(0, 1));
    assert_eq!(r(i128::MAX, 2).checked_add(r(i128::MAX, 2)).unwrap(), r(i128::MAX, 1));
    assert_eq!(r(1, i128::MAX).checked_add(r(1, i128::MAX - 1)), Err(ExactError::Overflow));
    assert_eq!(r(1, 3).to_integer_exact(), Err(ExactError::QuantizationRequired));
    assert_eq!(ExactError::Overflow.refusal_code(), RefusalCode::QuantityOverflow);
    assert_eq!(ExactError::QuantizationRequired.refusal_code(), RefusalCode::QuantizationUnreceipted);
    assert_eq!(ExactError::NonCanonicalInteger.refusal_code(), RefusalCode::NonCanonicalExactInteger);
}

#[test]
fn overflowing_products_are_reduced_before_the_size_check() {
    let a = r(i128::MAX, i128::MAX - 1);
    let b = r(i128::MAX - 1, i128::MAX);
    assert_eq!(a.checked_mul(b).unwrap(), r(1, 1));
    assert_eq!(a.checked_add(a.checked_neg().unwrap()).unwrap(), r(0, 1));
    assert_eq!(a.checked_div(a).unwrap(), r(1, 1));
    assert_eq!(r(i128::MIN, i128::MAX).checked_div(r(i128::MIN, i128::MAX)).unwrap(), r(1, 1));
    assert_eq!(a.checked_cmp(b).unwrap(), Ordering::Greater);
    assert_eq!(a.checked_neg().unwrap().checked_cmp(b.checked_neg().unwrap()).unwrap(), Ordering::Less);
    assert_eq!(mul_div_exact(i128::MAX, i128::MAX, i128::MAX).unwrap(), i128::MAX);
    assert_eq!(mul_div_exact(i128::MIN, i128::MIN, i128::MIN).unwrap(), i128::MIN);
    assert_eq!(mul_div_exact(i128::MAX, 2, 2).unwrap(), i128::MAX);
    assert_eq!(mul_div_exact(i128::MAX, 2, 1), Err(ExactError::Overflow));
    assert_eq!(mul_div_exact(1, 1, 2), Err(ExactError::QuantizationRequired));
    assert_eq!(mul_div(i128::MAX, i128::MAX - 1, i128::MAX).unwrap(), r(i128::MAX - 1, 1));
}

#[test]
fn fx_qty_alloc_01_thirds_conserve_quanta_with_key_order_ties() {
    let weights = vec![("c".into(), r(1, 3)), ("a".into(), r(1, 3)), ("b".into(), r(1, 3))];
    let parts = apportion(1, &weights, "allocation:1").unwrap();
    assert_eq!(parts.iter().map(|p| p.event.output).collect::<Vec<_>>(), [0, 1, 0]);
    assert_eq!(parts.iter().map(|p| p.event.residual).collect::<Vec<_>>(), [r(-1, 3), r(2, 3), r(-1, 3)]);
    for part in &parts {
        assert_eq!(part.event.rule, QuantRule::LargestRemainder);
        assert_eq!(part.event.resolution.quantum(), 1);
        part.event.verify().unwrap();
    }
    verify_allocation(1, &weights, "allocation:1", &parts).unwrap();
    let negative = apportion(-1, &weights, "allocation:1").unwrap();
    for (positive, negative) in parts.iter().zip(&negative) {
        assert_eq!(positive.key, negative.key);
        assert_eq!(positive.event.output, -negative.event.output);
        assert_eq!(positive.event.residual, negative.event.residual.checked_neg().unwrap());
    }
    let reordered = vec![weights[1].clone(), weights[2].clone(), weights[0].clone()];
    let sorted = apportion(1, &reordered, "allocation:1").unwrap();
    assert_eq!(sorted.iter().map(|p| p.event.output).collect::<Vec<_>>(), [1, 0, 0]);
    let mut forged = parts.clone();
    forged[0].event.output = 1;
    forged[0].event.residual = r(2, 3);
    forged[1].event.output = 0;
    forged[1].event.residual = r(-1, 3);
    // All local receipt identities still hold; the complete split must also enforce the deterministic tie rule.
    assert!(forged.iter().all(|p| p.event.verify().is_ok()));
    assert_eq!(verify_allocation(1, &weights, "allocation:1", &forged), Err(ExactError::InvalidReceipt));
}

#[test]
fn fx_qty_moist_01_preserves_the_exact_residual_on_both_conversions() {
    let wet = r(1_000_000_000_000, 1);
    let dry = wet.checked_mul(r(100, 106)).unwrap();
    assert_eq!(dry, r(50_000_000_000_000, 53));
    let dry_event = dry.quantize(Resolution::UNIT, "moisture:dry").unwrap();
    assert_eq!(dry_event.output, 943_396_226_415);
    // Residual is output minus input: the table's unsigned 5/53 magnitude cannot be used as a positive sign.
    assert_eq!(dry_event.residual, r(-5, 53));
    dry_event.verify().unwrap();
    let reconstructed = Rational::from_integer(dry_event.output).checked_mul(r(106, 100)).unwrap();
    assert_eq!(reconstructed, r(9_999_999_999_999, 10));
    let wet_event = reconstructed.quantize(Resolution::UNIT, "moisture:wet").unwrap();
    assert_eq!(wet_event.output, wet.to_integer_exact().unwrap());
    assert_eq!(wet_event.residual, r(1, 10));
    assert_eq!(dry_event.residual.checked_mul(r(106, 100)).unwrap().checked_add(wet_event.residual).unwrap(), r(0, 1));
    wet_event.verify().unwrap();
}

#[test]
fn fx_qty_price_01_large_mass_and_foreign_exchange_stay_exact() {
    // Money has 10^6 quanta per dollar: 100 minor units times 10^4.
    let mass = r(100_000_000_000_000_000_000, 1);
    let usd_per_microgram = r(150_000_000, 1_000_000_000_000);
    let cad_per_usd = r(1_362_345_678_912, 1_000_000_000_000);
    let cad = mass.checked_mul(usd_per_microgram).unwrap().checked_mul(cad_per_usd).unwrap();
    assert_eq!(cad.to_integer_exact().unwrap(), 20_435_185_183_680_000);
    let receipt = cad.quantize(Resolution::UNIT, "price:1").unwrap();
    assert_eq!(receipt.residual, r(0, 1));
    receipt.verify().unwrap();
}

#[test]
fn fx_qty_neg_01_half_even_is_sign_symmetric_and_resolution_aware() {
    for (num, rounded) in [(1, 0), (3, 2), (5, 2), (7, 4), (9, 4)] {
        let positive = r(num, 2).quantize(Resolution::UNIT, "round:positive").unwrap();
        let negative = r(-num, 2).quantize(Resolution::UNIT, "round:negative").unwrap();
        assert_eq!(positive.output, rounded);
        assert_eq!(negative.output, -rounded);
        assert_eq!(positive.residual, negative.residual.checked_neg().unwrap());
    }
    assert_eq!(r(25, 1).quantize(Resolution::new(10).unwrap(), "round:25").unwrap().output, 20);
    assert_eq!(r(35, 1).quantize(Resolution::new(10).unwrap(), "round:35").unwrap().output, 40);
    assert_eq!(r(-25, 1).quantize(Resolution::new(10).unwrap(), "round:-25").unwrap().output, -20);
    assert_eq!(r(i128::MIN, 1).quantize(Resolution::UNIT, "min").unwrap().output, i128::MIN);
    assert_eq!(r(i128::MAX, 1).quantize(Resolution::new(2).unwrap(), "overflow"), Err(ExactError::Overflow));
    assert_eq!(r(1, i128::MAX).quantize(Resolution::new(i128::MAX).unwrap(), "wide").unwrap().output, 0);
    assert_eq!(Resolution::new(0), Err(ExactError::InvalidResolution));
    assert_eq!(Resolution::new(-1), Err(ExactError::InvalidResolution));
    assert_eq!(r(1, 2).quantize(Resolution::UNIT, "  "), Err(ExactError::MissingCause));
    let mut forged = r(5, 2).quantize(Resolution::UNIT, "forged").unwrap();
    forged.output = 3;
    forged.residual = r(1, 2);
    assert_eq!(forged.verify(), Err(ExactError::InvalidReceipt));
}

#[test]
fn fx_wire_int_01_extremes_round_trip_as_canonical_strings() {
    for value in [(1i128 << 53) + 1, i128::from(u64::MAX) + 1, i128::MIN, i128::MAX, -1, 0] {
        let token = format_json_i128(value);
        assert_eq!(parse_json_i128(&token).unwrap(), value);
        assert_eq!(format_json_i128(parse_json_i128(&token).unwrap()), token);
        assert_eq!(parse_i128(&format_i128(value)).unwrap(), value);
    }
    for malformed in ["", "-", "-0", "007", "+1", "1e3", " 1", "1 ", "1.0", "1\n", "١"] {
        assert_eq!(parse_i128(malformed), Err(ExactError::NonCanonicalInteger), "{malformed:?}");
    }
    for malformed in ["1", "\"-0\"", "\"007\"", "\"+1\"", "\"1e3\"", " \"1\"", "\"\\u0031\""] {
        assert_eq!(parse_json_i128(malformed), Err(ExactError::NonCanonicalInteger), "{malformed:?}");
    }
    assert_eq!(parse_i128("170141183460469231731687303715884105728"), Err(ExactError::Overflow));
    assert_eq!(parse_i128("-170141183460469231731687303715884105729"), Err(ExactError::Overflow));
}

#[test]
fn allocation_rejects_invalid_weights_and_handles_zero_and_minimum() {
    let a = "a".to_string();
    let b = "b".to_string();
    for weights in [
        vec![],
        vec![(a.clone(), r(1, 2))],
        vec![(a.clone(), r(1, 2)), (a.clone(), r(1, 2))],
        vec![(a.clone(), r(-1, 2)), (b.clone(), r(3, 2))],
        vec![("".into(), r(1, 1))],
    ] {
        assert_eq!(apportion(1, &weights, "bad"), Err(ExactError::InvalidAllocation));
    }
    let weights = vec![(a, r(1, 1)), (b, r(0, 1))];
    let minimum = apportion(i128::MIN, &weights, "min").unwrap();
    assert_eq!(minimum[0].event.output, i128::MIN);
    assert_eq!(minimum[1].event.output, 0);
    let zero = apportion(0, &weights, "zero").unwrap();
    assert!(zero.iter().all(|p| p.event.output == 0 && p.event.residual == r(0, 1)));
}

#[test]
fn seeded_allocation_moisture_and_price_chains_conserve_and_reconstruct() {
    let mut state = 0x8e4b_2941_a953_06fdu64;
    for step in 0..10_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let total = i128::from(state % 1_000_000_000_001) - 500_000_000_000;
        let denominator = 2 + i128::from(state % 997);
        let numerator = i128::from(state.rotate_left(19) % u64::try_from(denominator).unwrap());
        let weights =
            vec![("a".into(), r(numerator, denominator)), ("b".into(), r(denominator - numerator, denominator))];
        let parts = apportion(total, &weights, "chain:allocation").unwrap();
        assert_eq!(parts.iter().map(|p| p.event.output).sum::<i128>(), total, "step {step}");
        assert_eq!(parts[0].event.residual.checked_add(parts[1].event.residual).unwrap(), r(0, 1));
        let moisture_factor = r(100 + i128::from(state.rotate_right(17) % 21), 100);
        let dry = r(total, 1).checked_div(moisture_factor).unwrap();
        assert_eq!(dry.checked_mul(moisture_factor).unwrap(), r(total, 1));
        let event = dry.quantize(Resolution::UNIT, "chain:dry").unwrap();
        assert_eq!(r(event.output, 1).checked_sub(event.residual).unwrap(), dry);
        let price = r(100_000_000 + i128::from(state % 100_000_000), 1_000_000_000_000);
        let money = dry.checked_mul(price).unwrap();
        assert_eq!(money.checked_div(price).unwrap(), dry);
    }
}

#[test]
fn wide_fraction_results_match_independent_big_integer_oracle_vectors() {
    // Frozen results computed with JavaScript BigInt (unbounded integer gcd and cross-products), not U256.
    // Each expected result follows normalization and the public reduced i128 numerator/denominator budget.
    type Parts = (i128, i128);
    type Vector = (Parts, Parts, [Option<Parts>; 4]);
    let vectors: &[Vector] = &[
        (
            (170141183460469231731687303715884105727, 170141183460469231731687303715884105726),
            (170141183460469231731687303715884105726, 170141183460469231731687303715884105727),
            [None, None, Some((1, 1)), None],
        ),
        (
            (-170141183460469231731687303715884105727, 170141183460469231731687303715884105726),
            (170141183460469231731687303715884105727, 170141183460469231731687303715884105726),
            [
                Some((0, 1)),
                Some((-170141183460469231731687303715884105727, 85070591730234615865843651857942052863)),
                None,
                Some((-1, 1)),
            ],
        ),
        (
            (-170141183460469231731687303715884105728, 170141183460469231731687303715884105727),
            (-170141183460469231731687303715884105728, 170141183460469231731687303715884105727),
            [None, Some((0, 1)), None, Some((1, 1))],
        ),
        (
            (170141183460469231731687303715884105727, 2),
            (170141183460469231731687303715884105727, 2),
            [Some((170141183460469231731687303715884105727, 1)), Some((0, 1)), None, Some((1, 1))],
        ),
        (
            (170141183460469231731687303715884105727, 3),
            (-170141183460469231731687303715884105726, 3),
            [
                Some((1, 3)),
                None,
                None,
                Some((-170141183460469231731687303715884105727, 170141183460469231731687303715884105726)),
            ],
        ),
        (
            (1, 170141183460469231731687303715884105727),
            (1, 170141183460469231731687303715884105726),
            [
                None,
                None,
                None,
                Some((170141183460469231731687303715884105726, 170141183460469231731687303715884105727)),
            ],
        ),
        (
            (170141183460469231731687303715884105727, 1),
            (-170141183460469231731687303715884105728, 1),
            [Some((-1, 1)), None, None, None],
        ),
        (
            (-170141183460469231731687303715884105728, 1),
            (1, 2),
            [None, None, Some((-85070591730234615865843651857942052864, 1)), None],
        ),
        (
            (79940697325997887472513698063679954352, 6709),
            (-79940697325997887472513698063679947643, 6709),
            [
                Some((1, 1)),
                Some((159881394651995774945027396127359901995, 6709)),
                None,
                Some((-79940697325997887472513698063679954352, 79940697325997887472513698063679947643)),
            ],
        ),
        (
            (-5553989221696491685992361375542774179, 17698),
            (5553989221696491685992361375542756481, 17698),
            [
                Some((-1, 1)),
                Some((-5553989221696491685992361375542765330, 8849)),
                None,
                Some((-5553989221696491685992361375542774179, 5553989221696491685992361375542756481)),
            ],
        ),
        (
            (10932664505805139917725355521405854456, 15421),
            (10932664505805139917725355521405839035, 15421),
            [
                Some((21865329011610279835450711042811693491, 15421)),
                Some((1, 1)),
                None,
                Some((10932664505805139917725355521405854456, 10932664505805139917725355521405839035)),
            ],
        ),
        (
            (-8121108782389248510673774994190899907, 78616),
            (8121108782389248510673774994190821291, 78616),
            [
                Some((-1, 1)),
                Some((-8121108782389248510673774994190860599, 39308)),
                None,
                Some((-8121108782389248510673774994190899907, 8121108782389248510673774994190821291)),
            ],
        ),
        (
            (10975882827178081239085498333760429969, 22240),
            (10975882827178081239085498333760407729, 22240),
            [
                Some((10975882827178081239085498333760418849, 11120)),
                Some((1, 1)),
                None,
                Some((10975882827178081239085498333760429969, 10975882827178081239085498333760407729)),
            ],
        ),
        (
            (-28686043818212622489693595725360903217, 37049),
            (-28686043818212622489693595725360866168, 37049),
            [
                Some((-57372087636425244979387191450721769385, 37049)),
                Some((-1, 1)),
                None,
                Some((28686043818212622489693595725360903217, 28686043818212622489693595725360866168)),
            ],
        ),
        (
            (8954693704267418465749916411433973691, 15974),
            (-8954693704267418465749916411433957717, 15974),
            [
                Some((1, 1)),
                Some((8954693704267418465749916411433965704, 7987)),
                None,
                Some((-8954693704267418465749916411433973691, 8954693704267418465749916411433957717)),
            ],
        ),
        (
            (-27010913130600652015750938150533841388, 62825),
            (27010913130600652015750938150533778563, 62825),
            [
                Some((-1, 1)),
                Some((-54021826261201304031501876301067619951, 62825)),
                None,
                Some((-27010913130600652015750938150533841388, 27010913130600652015750938150533778563)),
            ],
        ),
        (
            (280019982843520471519983835971555331, 497),
            (280019982843520471519983835971554834, 497),
            [
                Some((560039965687040943039967671943110165, 497)),
                Some((1, 1)),
                None,
                Some((280019982843520471519983835971555331, 280019982843520471519983835971554834)),
            ],
        ),
        (
            (-55187413460663567369921201098057274153, 49775),
            (55187413460663567369921201098057224378, 49775),
            [
                Some((-1, 1)),
                Some((-110374826921327134739842402196114498531, 49775)),
                None,
                Some((-55187413460663567369921201098057274153, 55187413460663567369921201098057224378)),
            ],
        ),
        (
            (27673081766150958460421960799475602031, 94475),
            (27673081766150958460421960799475507556, 94475),
            [
                Some((55346163532301916920843921598951109587, 94475)),
                Some((1, 1)),
                None,
                Some((27673081766150958460421960799475602031, 27673081766150958460421960799475507556)),
            ],
        ),
        (
            (-40249467500732448065301286950630432575, 27089),
            (40249467500732448065301286950630405486, 27089),
            [
                Some((-1, 1)),
                Some((-80498935001464896130602573901260838061, 27089)),
                None,
                Some((-40249467500732448065301286950630432575, 40249467500732448065301286950630405486)),
            ],
        ),
        (
            (11040014769384658046795178324443540113, 32294),
            (-11040014769384658046795178324443507819, 32294),
            [
                Some((1, 1)),
                Some((11040014769384658046795178324443523966, 16147)),
                None,
                Some((-11040014769384658046795178324443540113, 11040014769384658046795178324443507819)),
            ],
        ),
        (
            (-10585265786718895649451789364930220181, 4790),
            (10585265786718895649451789364930215391, 4790),
            [
                Some((-1, 1)),
                Some((-10585265786718895649451789364930217786, 2395)),
                None,
                Some((-10585265786718895649451789364930220181, 10585265786718895649451789364930215391)),
            ],
        ),
        (
            (43586303596699746246647246651804288881, 64063),
            (-43586303596699746246647246651804224818, 64063),
            [
                Some((1, 1)),
                Some((87172607193399492493294493303608513699, 64063)),
                None,
                Some((-43586303596699746246647246651804288881, 43586303596699746246647246651804224818)),
            ],
        ),
        (
            (-23430949496312581217102561085975334489, 21701),
            (-23430949496312581217102561085975312788, 21701),
            [
                Some((-46861898992625162434205122171950647277, 21701)),
                Some((-1, 1)),
                None,
                Some((23430949496312581217102561085975334489, 23430949496312581217102561085975312788)),
            ],
        ),
        (
            (8219101033802523911148436305333080715, 39376),
            (8219101033802523911148436305333041339, 39376),
            [
                Some((8219101033802523911148436305333061027, 19688)),
                Some((1, 1)),
                None,
                Some((8219101033802523911148436305333080715, 8219101033802523911148436305333041339)),
            ],
        ),
        (
            (-41698233212905982616712771223687983597, 49296),
            (41698233212905982616712771223687934301, 49296),
            [
                Some((-1, 1)),
                Some((-41698233212905982616712771223687958949, 24648)),
                None,
                Some((-41698233212905982616712771223687983597, 41698233212905982616712771223687934301)),
            ],
        ),
        (
            (66534666170987839449382994514917178649, 49507),
            (-66534666170987839449382994514917129142, 49507),
            [
                Some((1, 1)),
                Some((133069332341975678898765989029834307791, 49507)),
                None,
                Some((-66534666170987839449382994514917178649, 66534666170987839449382994514917129142)),
            ],
        ),
        (
            (-53753930221992078176226680175998632888, 90833),
            (-53753930221992078176226680175998542055, 90833),
            [
                Some((-107507860443984156352453360351997174943, 90833)),
                Some((-1, 1)),
                None,
                Some((53753930221992078176226680175998632888, 53753930221992078176226680175998542055)),
            ],
        ),
    ];
    for &(a, b, expected) in vectors {
        let a = r(a.0, a.1);
        let b = r(b.0, b.1);
        let actual = [a.checked_add(b), a.checked_sub(b), a.checked_mul(b), a.checked_div(b)];
        for (actual, expected) in actual.into_iter().zip(expected) {
            let expected = expected.map(|(n, d)| r(n, d)).ok_or(ExactError::Overflow);
            assert_eq!(actual, expected, "a={a}, b={b}");
        }
    }
}
