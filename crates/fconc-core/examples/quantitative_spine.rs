//! Run with `cargo run -p fconc-core --example quantitative_spine`.
//! Illustrative inputs only: evidence hashes identify these toy fixture strings.
use fconc_core::blake3::hash_bytes;
use fconc_core::money::{Currency, FxQuote, MaterialPrice, Money, PriceBasis, PricePerTon, PriceYear};
use fconc_core::time::{ConcreteTime, Interval};
use fconc_core::units::bridge::to_oven_dry;
use fconc_core::units::measure::{FractionBasis, MoistureFraction, TonBasis};
use fconc_core::units::rational::{Rational, Resolution};
use fconc_core::units::{Mass, MassBasis, Material, MoistureState, Quantity, Spatial, Support, Temporal};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let support = Support { spatial: Spatial::Plant, temporal: Temporal::Period };
    let wet =
        Quantity::<Mass>::from_units(1, "t", MassBasis::new(Material::Aggregate, MoistureState::AsBatched, support)?)?;
    let moisture = MoistureFraction { value: Rational::new(6, 100)?, basis: FractionBasis::DryBasis };
    let (dry, mass_receipt) = to_oven_dry(&wet, moisture, Resolution { quantum: 1 })?;
    let price = MaterialPrice::new(
        PricePerTon {
            price: Money::from_major(
                Rational::integer(150),
                Currency::Usd,
                PriceYear::Nominal { year: 2024 },
                PriceBasis::Delivered,
            )?,
            ton: TonBasis::Metric,
        },
        dry.basis().clone(),
        hash_bytes(b"toy: USD 150 per oven-dry metric tonne, 2024 delivered"),
    )?;
    let (usd, price_receipt) = price.cost(&dry, Some(Resolution { quantum: 1 }))?;
    // 2024-01-01 through 2025-01-01 UTC, with a toy rate of 1.362345678912 CAD/USD.
    let start = ConcreteTime::from_micros(1_704_067_200_000_000);
    let fx = FxQuote::new(
        Currency::Usd,
        Currency::Cad,
        Rational::new(1_362_345_678_912, 1_000_000_000_000)?,
        2024,
        Interval::new(start, ConcreteTime::from_micros(1_735_689_600_000_000))?,
        hash_bytes(b"toy: 2024 nominal CAD/USD fixture rate"),
    )?;
    let (cad, fx_receipt) = fx.convert(&usd, start, Some(Resolution { quantum: 1 }))?;
    println!("Toy quantitative spine (no market-price or source-authentication claim)");
    println!("Wet mass: {} ug; oven-dry mass: {} ug", wet.quanta(), dry.quanta());
    println!(
        "Dry-mass receipt: exact={} ug, input-minus-output residual={} ug",
        mass_receipt.input, mass_receipt.residual
    );
    println!("USD cost: {} quanta; CAD cost: {} quanta (1,000,000 quanta per dollar)", usd.quanta(), cad.quanta());
    println!("Price receipt: {:?}", price_receipt);
    println!("FX receipt: {:?}", fx_receipt);
    println!("Evidence: price={}, FX={}", price.evidence().to_hex(), fx.evidence().to_hex());
    Ok(())
}
