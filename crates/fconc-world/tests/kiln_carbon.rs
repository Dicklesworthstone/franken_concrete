//! The equations of 40 CFR 98 on kilns that can be worked out by hand (plan §24, BD-035).
//! `crates/fconc-cli/tests/kiln_carbon.rs` holds whole answers to a second implementation.

use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational;
use fconc_world::kiln_carbon::{Burn, Fuel, Kiln, Kind, Lot, Rule, Wanted, Way, work_out};

fn n(text: &str) -> Rational {
    Rational::parse_decimal(text).unwrap()
}

fn rule() -> Rule {
    let table = Json::parse(include_str!("../../../archive/twin/carbon.json")).unwrap();
    Rule::read(table.get("rule").unwrap()).unwrap()
}

/// 2,205 short tons are 2,000 t by the rule's ratio. The clinker is the plan's KA-B6-CO2-01.
fn kiln(fuels: Option<Vec<Burn>>, size: Option<&str>) -> Kiln {
    let oxides = [Some(n("0.655")), Some(n("0.005")), Some(n("0.015")), None];
    let raw = vec![(n("4410"), None)];
    let clinker = vec![Lot { tons: n("2205"), oxides }];
    Kiln { clinker, dust: vec![], raw, fuels, size: size.map(n), measured: None }
}

/// A million Btu a ton, 100 kg of CO2, 2 kg of methane and 1 kg of nitrous oxide a million Btu.
fn burn(kind: Kind, waste: bool, heat: &str) -> Burn {
    let of = Fuel { kind, waste, heat: Rational::ONE, gases: ["100", "2", "1"].map(n), biogenic: Rational::ZERO };
    Burn { of, amount: n(heat), billed: false, heat: None, carbon: None, biogenic: None }
}

#[test]
fn stone_and_organic_carbon_by_hand() {
    let of = work_out(&rule(), &kiln(None, None)).unwrap();
    assert_eq!(of.clinker.co2, n("1053.26")); // 2,000 t x 0.52663
    assert_eq!(of.organic, Rational::new(88, 3).unwrap()); // 4,000 t x 0.002 x 44/12
    assert_eq!(of.stone, of.clinker.co2.checked_add(of.organic).unwrap());
    assert_eq!((of.whole, of.counts, of.fire), (None, None, None));
}

/// 1,000 t of a fuel by the rule's heat, by its own heat, by a bill and by its carbon.
#[test]
fn four_ways_to_know_a_fuel() {
    let plain = burn(Kind::Fossil, false, "1000");
    let of = |burn: Burn| {
        let [row] = work_out(&rule(), &kiln(Some(vec![burn]), Some("250"))).unwrap().fuels.unwrap()[..] else {
            panic!("one fuel")
        };
        (row.way, row.heat, row.gases)
    };
    assert_eq!(of(plain), (Way::Default, n("1000"), ["100", "2", "1"].map(n)));
    let own = Burn { heat: Some(n("1.5")), ..plain };
    assert_eq!(of(own), (Way::Heat, n("1500"), ["150", "3", "1.5"].map(n)));
    assert_eq!(of(Burn { billed: true, ..own }), (Way::Bill, n("1000"), ["100", "2", "1"].map(n)));
    // 1,000 short tons x 0.75 x 44/12 x 0.91. The heat still gives the other two gases.
    let coke = Burn { carbon: Some(n("0.75")), ..own };
    assert_eq!(of(coke), (Way::Carbon, n("1500"), ["2502.5", "3", "1.5"].map(n)));
}

/// 98.33(b): above 250 million Btu an hour coal needs its carbon and gas its heat, unless a fuel gives less than a tenth
/// of the heat. Tires may pass while waste-derived fuels give no more than a tenth.
#[test]
fn what_a_large_kiln_still_has_to_measure() {
    let wanted = |size: Option<&str>, fuels: &[(Kind, bool, &str)]| {
        let fuels = fuels.iter().map(|(kind, waste, heat)| burn(*kind, *waste, heat)).collect();
        let rows = work_out(&rule(), &kiln(Some(fuels), size)).unwrap().fuels.unwrap();
        rows.iter().map(|row| row.wanted).collect::<Vec<_>>()
    };
    let (coal, gas) = ((Kind::Fossil, false, "50"), (Kind::Clean, false, "50"));
    assert_eq!(wanted(Some("250"), &[coal, gas]), [Some(Wanted::Nothing); 2]);
    assert_eq!(wanted(Some("250.01"), &[coal, gas]), [Some(Wanted::Carbon), Some(Wanted::Heat)]);
    assert_eq!(wanted(None, &[coal, gas]), [None; 2]);
    let (most, little) = ((Kind::Fossil, false, "90.1"), (Kind::Fossil, false, "9.9"));
    assert_eq!(wanted(Some("300"), &[most, little]), [Some(Wanted::Carbon), Some(Wanted::Nothing)]);
    let (coal, tires) = ((Kind::Fossil, false, "90"), (Kind::Tires, true, "10"));
    assert_eq!(wanted(Some("300"), &[coal, tires])[1], Some(Wanted::Nothing));
    let more = (Kind::Tires, true, "10.1");
    assert_eq!(wanted(Some("300"), &[coal, more])[1], Some(Wanted::Carbon));
}

/// A stack that was measured takes the place of the sum, and the biogenic part of the fuels comes off.
#[test]
fn a_measured_stack() {
    let tires = Fuel { biogenic: n("0.24"), ..burn(Kind::Tires, true, "1").of };
    let fuel = Burn { of: tires, ..burn(Kind::Tires, true, "1000") };
    let measured = Kiln { measured: Some(n("1500")), ..kiln(Some(vec![fuel]), Some("900")) };
    let of = work_out(&rule(), &measured).unwrap();
    assert_eq!(of.counts, Some(n("1476")));
    assert_eq!(of.whole, Some(of.stone.checked_add(n("100")).unwrap()));
    assert_eq!(of.fuels.unwrap()[0].wanted, Some(Wanted::Nothing));
}
