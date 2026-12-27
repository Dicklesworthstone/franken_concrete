//! Exchange on the existing Concrete lattice. The native half-even quantizer stays unchanged.

use super::{Error, Price, Receipt, Rule, STEP};
use crate::money::{Currency, Money, PriceBasis, PriceYear, QUANTA_PER_MINOR};

const _: () = assert!(QUANTA_PER_MINOR == STEP);

fn axes(price: &Price) -> Result<(Currency, PriceYear, PriceBasis), Error> {
    let currency = match price.currency() {
        "USD" => Currency::Usd,
        "CAD" => Currency::Cad,
        "EUR" => Currency::Eur,
        _ => return Err(Error::Currency),
    };
    if currency.quanta_per_major() != 1_000_000 {
        return Err(Error::Unit);
    }
    let (year, series, basis) = price.terms();
    let year = match series {
        None => PriceYear::Nominal { year },
        Some(s) => PriceYear::Real { base_year: year, deflator: s.to_owned() },
    };
    let basis = match basis {
        "mill_net" => PriceBasis::MillNet,
        "fob_plant" => PriceBasis::FobPlant,
        "fob_port" => PriceBasis::FobPort,
        "delivered" => PriceBasis::Delivered,
        "net_of_freight" => PriceBasis::NetOfFreight,
        "landed" => PriceBasis::Landed,
        _ => return Err(Error::Price),
    };
    Ok((currency, year, basis))
}

/// Receive exact cents or recover the original source of a previously settled receipt.
/// Recovery preserves the residual instead of re-expanding the rounded amount.
pub fn recover(wire: &str, price: &Price, rule: Rule) -> Result<(Money, Receipt), Error> {
    let receipt = Receipt::verify(wire, price, rule)?;
    let (currency, year, basis) = axes(price)?;
    Ok((Money::from_quanta(receipt.quanta, currency, year, basis), receipt))
}

/// Check the expected axes before projecting to cents. Choose HalfAwayV1 for new Distributor
/// records and EvenV1 for a Concrete half-even settlement. A mismatch refuses even on zero.
pub fn export(money: &Money, price: &Price, rule: Rule) -> Result<Receipt, Error> {
    let (currency, year, basis) = axes(price)?;
    if matches!(money.currency, Currency::Jpy | Currency::Mxn) {
        return Err(Error::Currency);
    }
    if matches!(money.year, PriceYear::Unstated) {
        return Err(Error::Price);
    }
    if money.currency != currency || money.year != year || money.basis != basis {
        return Err(Error::Mismatch);
    }
    Receipt::settle(money.quanta(), price, rule)
}

#[cfg(test)]
mod native {
    use super::*;
    use crate::units::exact;
    use crate::units::rational::{Rational, Resolution, quantize_half_even};

    #[test]
    fn fixture_and_native_quantizer_agree() {
        for line in include_str!("receipts.txt").lines() {
            let (rule, price) = super::super::tests::context(line);
            let (money, receipt) = recover(line, &price, rule).unwrap();
            assert_eq!(money.quanta(), receipt.quanta);
            if rule != Rule::ExactV1 {
                assert_eq!(export(&money, &price, rule).unwrap().wire(), line);
            }
            if rule == Rule::EvenV1 {
                let input = Rational::integer(money.quanta());
                let native = quantize_half_even(input, Resolution { quantum: STEP });
                if let Some(output) = receipt.cents.checked_mul(STEP) {
                    let event = native.unwrap();
                    assert_eq!(event.output, output);
                    assert_eq!(event.residual, Rational::integer(receipt.residual));
                    let exact = exact::Rational::from_integer(money.quanta());
                    let step = exact::Resolution::new(STEP).unwrap();
                    let newer = exact.quantize(step, "money.v1").unwrap();
                    assert_eq!(newer.output, output);
                    assert_eq!(newer.residual, exact::Rational::from_integer(-receipt.residual));
                } else {
                    // The event stores the rounded product as i128. Our receipt stores cents.
                    assert!(native.is_err());
                }
            }
        }
    }

    #[test]
    fn mismatch_on_any_axis_refuses_even_zero() {
        let price = Price::new("USD", 2026, None, "delivered").unwrap();
        let good = Money::from_quanta(0, Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered);
        let check = |m: Money| export(&m, &price, Rule::EvenV1);
        for c in [Currency::Jpy, Currency::Mxn, Currency::Cad] {
            let mut m = good.clone();
            m.currency = c;
            assert!(check(m).is_err());
        }
        for y in [
            PriceYear::Unstated,
            PriceYear::Nominal { year: 0 },
            PriceYear::Nominal { year: 2025 },
            PriceYear::Real { base_year: 2026, deflator: "CPI".into() },
        ] {
            let mut m = good.clone();
            m.year = y;
            assert!(check(m).is_err());
        }
        let mut m = good;
        m.basis = PriceBasis::Landed;
        assert_eq!(check(m), Err(Error::Mismatch));
    }
}
