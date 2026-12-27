use super::*;

pub(super) fn context(line: &str) -> (Rule, Price) {
    let fields: Vec<_> = line.split('|').collect();
    assert_eq!(fields.len(), 11);
    let rule = match fields[2] {
        "exact.v1" => Rule::ExactV1,
        "midpoint_nearest_even.v1" => Rule::EvenV1,
        "midpoint_away_from_zero.v1" => Rule::HalfAwayV1,
        _ => panic!("unknown fixture rule"),
    };
    let series = (fields[4] == "real").then_some(fields[6]);
    let year = fields[5].parse().unwrap();
    let price = Price::new(fields[3], year, series, fields[7]).unwrap();
    (rule, price)
}

#[test]
fn common_known_answers_and_canonical_wire() {
    let data = include_str!("receipts.txt");
    assert_eq!(data.lines().count(), 213);
    for line in data.lines() {
        let (rule, price) = context(line);
        let receipt = Receipt::verify(line, &price, rule).unwrap();
        assert_eq!(receipt.wire(), line);
        assert_eq!(receipt.context(), (rule, &price));
        assert!(receipt.residual.unsigned_abs() <= 5_000);
        if rule == Rule::ExactV1 {
            assert_eq!(receipt.residual, 0);
            for law in [Rule::EvenV1, Rule::HalfAwayV1] {
                let back = Receipt::settle(receipt.quanta, &price, law).unwrap();
                assert_eq!(back.amounts(), receipt.amounts());
            }
        }
    }
}

#[test]
fn reject_bad_receipts_including_valid_numbers_under_the_wrong_law() {
    let p = Price::new("USD", 2026, None, "delivered").unwrap();
    let valid = "money.v1|6>2|midpoint_nearest_even.v1|USD|nominal|2026||delivered|123445000|12344|5000";
    assert!(Receipt::verify(valid, &p, Rule::EvenV1).is_ok());
    let refusals = include_str!("refusals.txt");
    assert_eq!(refusals.lines().count(), 41);
    for bad in refusals.lines() {
        assert!(Receipt::verify(bad, &p, Rule::EvenV1).is_err(), "{bad}");
    }
    let zero = Receipt::settle(0, &p, Rule::EvenV1).unwrap().wire();
    assert!(Receipt::verify(&zero, &p, Rule::HalfAwayV1).is_err());
    assert!(Receipt::verify(&zero, &p, Rule::ExactV1).is_err());
    assert_eq!(Receipt::settle(0, &p, Rule::ExactV1), Err(Error::Rule));
    let real = Price::new("USD", 2026, Some("CPI"), "delivered").unwrap();
    let other = Price::new("USD", 2026, Some("PPI"), "delivered").unwrap();
    let wire = Receipt::expand(0, &real).unwrap().wire();
    assert!(Receipt::verify(&wire, &other, Rule::ExactV1).is_err());
    assert!(Receipt::verify(&wire, &p, Rule::ExactV1).is_err());
    assert!(Receipt::verify(&wire.replace("|0|0|0", "|1|0|0"), &real, Rule::ExactV1).is_err());
}

#[test]
fn no_guesses_or_currency_fallback() {
    for code in ["JPY", "MXN", "GBP", "KWD", "usd", " USD", ""] {
        assert_eq!(Price::new(code, 2026, None, "landed"), Err(Error::Currency));
    }
    for series in ["", " ", " CPI", "CPI ", "CPI|US", "CPI\nUS", &"a".repeat(129)] {
        assert!(Price::new("USD", 2026, Some(series), "landed").is_err());
    }
    for year in [None, Some("CPI")] {
        assert!(Price::new("USD", 0, year, "landed").is_err());
    }
    for basis in ["", "unknown", "Landed", "FOB", "delivered "] {
        assert!(Price::new("CAD", 2026, None, basis).is_err());
    }
}

#[test]
fn multiplication_is_checked_on_both_sides() {
    let p = Price::new("EUR", 2024, None, "fob_port").unwrap();
    for limit in [i128::MIN, i128::MAX] {
        let last = limit.checked_div(STEP).unwrap();
        assert!(Receipt::expand(last, &p).is_ok());
        let beyond = last.checked_add(limit.signum()).unwrap();
        assert_eq!(Receipt::expand(beyond, &p), Err(Error::Overflow));
        assert_eq!(Receipt::expand(limit, &p), Err(Error::Overflow));
        for rule in [Rule::EvenV1, Rule::HalfAwayV1] {
            let settled = Receipt::settle(limit, &p, rule).unwrap();
            assert_eq!(settled.cents, beyond);
            assert_eq!(Receipt::verify(&settled.wire(), &p, rule), Ok(settled));
        }
    }
}

#[test]
fn exhaustive_signed_remainder_conservation() {
    let price = Price::new("CAD", 2024, None, "mill_net").unwrap();
    for q in -30_000_i128..=30_000 {
        let even = Receipt::settle(q, &price, Rule::EvenV1).unwrap();
        let away = Receipt::settle(q, &price, Rule::HalfAwayV1).unwrap();
        for r in [&even, &away] {
            let out = r.cents.checked_mul(STEP).unwrap();
            assert_eq!(out.checked_add(r.residual), Some(q));
            assert!(r.residual.unsigned_abs() <= 5_000);
        }
        if even.residual.unsigned_abs() == 5_000 {
            assert_eq!(even.cents & 1, 0);
            assert_ne!(away.residual.signum(), q.signum());
        } else {
            assert_eq!(even.amounts(), away.amounts());
        }
    }
}
