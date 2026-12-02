use super::*;
use fconc_core::units::HeatingValue;
use fconc_core::units::balance::Element;
use fconc_core::units::rational::{Resolution, quantize_half_even};
use std::collections::BTreeMap;

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn cause(n: u8) -> ContentHash {
    ContentHash([n; 32])
}

fn key(compartment: &str, species: &str) -> StockKey {
    StockKey { compartment: compartment.into(), species: species.into() }
}

fn stock(compartment: &str, species: &str, moles: Rational) -> Stock {
    Stock { key: key(compartment, species), moles }
}

fn formula(id: &str, atoms: &[(Element, u32)]) -> Species {
    Species { id: id.into(), atoms: atoms.iter().copied().collect() }
}

fn chemistry() -> Chemistry {
    use Element::{C, Ca, O};
    Chemistry::new(
        vec![
            formula("CaCO3", &[(Ca, 1), (C, 1), (O, 3)]),
            formula("CaO", &[(Ca, 1), (O, 1)]),
            formula("CO2", &[(C, 1), (O, 2)]),
        ],
        vec![Reaction {
            id: "calcination".into(),
            stoichiometry: [("CaCO3".into(), -1), ("CaO".into(), 1), ("CO2".into(), 1)].into(),
            enthalpy_claim: cause(200),
        }],
    )
    .unwrap()
}

fn event(n: u8) -> Transition {
    Transition {
        cause: cause(n),
        flows: vec![],
        transfers: vec![],
        reactions: vec![],
        closing: vec![],
        energy: vec![],
        deliveries: vec![],
        journals: vec![],
    }
}

fn calcination(n: u8, amount: Rational) -> Transition {
    let mut transition = event(n);
    transition.reactions.push(ReactionExtent {
        reaction: "calcination".into(),
        compartment: "kiln".into(),
        moles: amount,
    });
    transition.closing =
        vec![stock("kiln", "CaCO3", Rational::ZERO), stock("kiln", "CaO", amount), stock("kiln", "CO2", amount)];
    transition
}

#[test]
fn exact_calcination_uses_the_plans_single_atomic_weight_table() {
    // 1000 kg / (40.078 + 12.0107 + 3*15.9994) g/mol.
    let amount = r(10_000_000_000, 1_000_869);
    let mut ledger = ConservedLedger::new(chemistry(), vec![stock("kiln", "CaCO3", amount)]).unwrap();
    let checked = ledger.apply(&calcination(1, amount)).unwrap();
    assert_eq!(checked.species.len(), 3);
    assert_eq!(checked.elements.len(), 3);
    for element in checked.elements {
        assert_eq!(element.opening, element.closing);
        assert_eq!(element.input, Rational::ZERO);
        assert_eq!(element.output, Rational::ZERO);
        if element.element == Element::O {
            assert_eq!(element.opening, amount.checked_mul(Rational::integer(3)).unwrap());
        }
    }
    let cao_kg = amount.checked_mul(r(560_774, 10_000_000)).unwrap();
    let co2_kg = amount.checked_mul(r(440_095, 10_000_000)).unwrap();
    let carbon_kg = amount.checked_mul(r(120_107, 10_000_000)).unwrap();
    assert_eq!(cao_kg.checked_add(co2_kg).unwrap(), Rational::integer(1000));
    let rounded = |value: Rational, places| {
        quantize_half_even(value.checked_mul(Rational::integer(places)).unwrap(), Resolution { quantum: 1 })
            .unwrap()
            .output
    };
    assert_eq!(rounded(cao_kg, 100), 56029);
    assert_eq!(rounded(co2_kg, 100), 43971);
    assert_eq!(rounded(carbon_kg, 1000), 120003);
    assert_eq!(rounded(co2_kg.checked_div(cao_kg).unwrap(), 100000), 78480);
}

#[test]
fn every_reaction_element_is_checked_even_when_carbon_and_calcium_close() {
    use Element::{C, Ca, O};
    let reaction = Reaction {
        id: "bad".into(),
        enthalpy_claim: cause(1),
        stoichiometry: [("feed".into(), -1), ("lime".into(), 1), ("gas".into(), 1)].into(),
    };
    let error = Chemistry::new(
        vec![
            formula("feed", &[(Ca, 1), (C, 1), (O, 2)]),
            formula("lime", &[(Ca, 1), (O, 1)]),
            formula("gas", &[(C, 1), (O, 2)]),
        ],
        vec![reaction],
    )
    .unwrap_err();
    assert_eq!(error.code, RefusalCode::ConservationViolation);
}

#[test]
fn omitted_reaction_product_or_a_plugged_closing_is_atomic() {
    let initial = vec![stock("kiln", "CaCO3", Rational::ONE)];
    let mut ledger = ConservedLedger::new(chemistry(), initial).unwrap();
    let before = ledger.clone();
    let mut bad = calcination(1, Rational::ONE);
    bad.closing.pop();
    assert_eq!(ledger.apply(&bad).unwrap_err().code, RefusalCode::ConservationViolation);
    assert_eq!(ledger, before);
    bad = calcination(1, Rational::ONE);
    bad.closing[1].moles = r(2, 1);
    assert_eq!(ledger.apply(&bad).unwrap_err().code, RefusalCode::ConservationViolation);
    assert_eq!(ledger, before);
    ledger.apply(&calcination(1, Rational::ONE)).unwrap();
    let after = ledger.clone();
    assert_eq!(ledger.apply(&calcination(1, Rational::ONE)).unwrap_err().code, RefusalCode::IdReuse);
    assert_eq!(ledger, after);
}

#[test]
fn capture_and_storage_transfer_carbon_instead_of_deleting_it() {
    let amount = r(10, 1);
    let mut ledger = ConservedLedger::new(chemistry(), vec![stock("Gas", "CO2", amount)]).unwrap();
    for (index, from, to) in [(1, "Gas", "Captured"), (2, "Captured", "Stored")] {
        let mut transition = event(index);
        transition.transfers.push(Transfer { species: "CO2".into(), from: from.into(), to: to.into(), moles: amount });
        transition.closing = vec![stock(from, "CO2", Rational::ZERO), stock(to, "CO2", amount)];
        let mut disappearing = transition.clone();
        disappearing.closing[1].moles = Rational::ZERO;
        let before = ledger.clone();
        assert_eq!(ledger.apply(&disappearing).unwrap_err().code, RefusalCode::ConservationViolation);
        assert_eq!(ledger, before);
        let checked = ledger.apply(&transition).unwrap();
        assert_eq!(checked.elements.len(), 4); // C and O in both compartments.
    }
    assert_eq!(ledger.inventory().iter().find(|stock| stock.key.compartment == "Stored").unwrap().moles, amount);
}

#[test]
fn external_flows_need_provenance_and_excessive_consumption_refuses() {
    let mut ledger = ConservedLedger::new(chemistry(), vec![]).unwrap();
    let before = ledger.clone();
    let mut transition = event(1);
    transition.flows.push(BoundaryFlow {
        key: key("feed", "CO2"),
        boundary: "inlet".into(),
        direction: Direction::Input,
        moles: Rational::ONE,
        evidence: cause(0),
    });
    transition.closing.push(stock("feed", "CO2", Rational::ONE));
    assert_eq!(ledger.apply(&transition).unwrap_err().code, RefusalCode::MissingProvenance);
    assert_eq!(ledger, before);
    transition.flows[0].evidence = cause(2);
    ledger.apply(&transition).unwrap();
    let before = ledger.clone();
    transition.cause = cause(3);
    transition.flows[0].direction = Direction::Output;
    transition.flows[0].moles = r(2, 1);
    transition.closing[0].moles = Rational::ZERO;
    assert_eq!(ledger.apply(&transition).unwrap_err().code, RefusalCode::ConservationViolation);
    assert_eq!(ledger, before);
}

fn energy(quanta: i128) -> EnergyAmount {
    EnergyAmount { quanta, basis: HeatingValue::Higher }
}

fn additional_event(n: u8) -> Transition {
    let mut transition = event(n);
    transition.energy.push(EnergyBalance {
        key: "kiln".into(),
        basis: HeatingValue::Higher,
        opening: energy(10),
        inputs: vec![energy(30)],
        outputs: vec![energy(20)],
        closing: energy(20),
    });
    transition.deliveries.push(DeliveryReconciliation {
        load: "load-1".into(),
        ticketed: 100,
        rejected: 10,
        returned: 20,
        delivered: 70,
    });
    transition.journals.push(BalancedJournalEntry {
        id: "entry-1".into(),
        currency: "USD".into(),
        price_year: 2026,
        postings: vec![
            Posting { account: "inventory".into(), debit: 100, credit: 0 },
            Posting { account: "payable".into(), debit: 0, credit: 100 },
        ],
    });
    transition
}

#[test]
fn distinct_energy_delivery_and_posting_checks_share_one_atomic_event() {
    let mut ledger = ConservedLedger::new(chemistry(), vec![]).unwrap();
    let before = ledger.clone();
    let good = additional_event(1);
    let mut bad = good.clone();
    bad.energy[0].inputs[0].basis = HeatingValue::Lower;
    assert_eq!(ledger.apply(&bad).unwrap_err().code, RefusalCode::BasisMismatch);
    assert_eq!(ledger, before);
    bad = good.clone();
    bad.deliveries[0].delivered = 71;
    assert_eq!(ledger.apply(&bad).unwrap_err().code, RefusalCode::ConservationViolation);
    assert_eq!(ledger, before);
    bad = good.clone();
    bad.journals[0].postings[1].credit = 99;
    assert_eq!(ledger.apply(&bad).unwrap_err().code, RefusalCode::ConservationViolation);
    assert_eq!(ledger, before);
    assert_eq!(ledger.apply(&good).unwrap().additional_checks, [1, 1, 1]);
    let before = ledger.clone();
    let mut repeated = additional_event(2);
    repeated.energy.clear();
    assert_eq!(ledger.apply(&repeated).unwrap_err().code, RefusalCode::IdReuse);
    assert_eq!(ledger, before);
    let mut discontinuity = event(3);
    discontinuity.energy = good.energy.clone(); // A second event must open at 20, not 10.
    assert_eq!(ledger.apply(&discontinuity).unwrap_err().code, RefusalCode::ConservationViolation);
    assert_eq!(ledger, before);
}

fn raw(value: Rational) -> Reading {
    Reading { raw: value, quantization: None }
}

fn observation() -> Observation {
    Observation {
        id: "monthly-scale".into(),
        support: "plant/month-1".into(),
        unit: "ug".into(),
        evidence: cause(50),
        opening: raw(Rational::ZERO),
        inputs: vec![raw(r(1007, 1))],
        outputs: vec![raw(r(1000, 1))],
        closing: raw(Rational::ZERO),
        attribution: None,
    }
}

fn rounding() -> Quantization {
    Quantization {
        operation: "round-scale-1".into(),
        cause: cause(60),
        unit: "ug".into(),
        input: r(201, 2),
        quantum: 1,
        output: 100,
        residual: r(-1, 2),
    }
}

#[test]
fn scale_bias_is_retained_and_residual_attribution_is_not_invented() {
    let observed = observation();
    let result = audit(chemistry(), vec![], &[], &[], std::slice::from_ref(&observed)).unwrap();
    assert_eq!(result.observations[0].observation, observed);
    assert_eq!(result.observations[0].raw_residual, r(7, 1));
    assert_eq!(result.observations[0].physical_residual, r(7, 1));
    let mut guessed = observed;
    guessed.attribution = Some("field water".into());
    assert_eq!(audit(chemistry(), vec![], &[], &[], &[guessed]).unwrap_err().code, RefusalCode::NonIdentifiable);
}

#[test]
fn cause_bound_rounding_is_removed_before_physical_residual_without_rewriting_readings() {
    let receipt = rounding();
    let mut observed = observation();
    observed.inputs = vec![Reading { raw: r(100, 1), quantization: Some(receipt.operation.clone()) }];
    observed.outputs = vec![raw(r(201, 2))];
    let result =
        audit(chemistry(), vec![], &[], std::slice::from_ref(&receipt), std::slice::from_ref(&observed)).unwrap();
    let result = &result.observations[0];
    assert_eq!(result.observation, observed);
    assert_eq!(result.raw_residual, r(-1, 2));
    assert_eq!(result.quantization_contribution, r(-1, 2));
    assert_eq!(result.physical_residual, Rational::ZERO);
    observed.inputs[0].raw = r(101, 1);
    assert_eq!(
        audit(chemistry(), vec![], &[], &[receipt], &[observed]).unwrap_err().code,
        RefusalCode::QuantizationAsPhysicalResidual
    );
}

#[test]
fn invalid_or_reused_arithmetic_evidence_cannot_hide_a_physical_discrepancy() {
    let mut receipt = rounding();
    receipt.residual = r(1, 2); // Wrong receipt convention.
    assert_eq!(
        audit(chemistry(), vec![], &[], &[receipt], &[]).unwrap_err().code,
        RefusalCode::QuantizationUnreceipted
    );
    let receipt = rounding();
    let mut observed = observation();
    let reading = Reading { raw: r(100, 1), quantization: Some(receipt.operation.clone()) };
    observed.inputs = vec![reading.clone()];
    observed.outputs = vec![reading];
    assert_eq!(
        audit(chemistry(), vec![], &[], &[receipt], &[observed]).unwrap_err().code,
        RefusalCode::QuantizationAsPhysicalResidual
    );
}

#[test]
fn omitted_arithmetic_link_cannot_turn_known_rounding_into_physical_nonclosure() {
    let receipt = rounding();
    let mut observed = observation();
    observed.inputs = vec![raw(r(100, 1))];
    observed.outputs = vec![raw(r(201, 2))];
    // The receipt is present, but its producing-reading link was omitted. Returning -1/2 as
    // physical nonclosure here would classify a known arithmetic remainder as a physical loss.
    assert_eq!(
        audit(chemistry(), vec![], &[], std::slice::from_ref(&receipt), std::slice::from_ref(&observed))
            .unwrap_err()
            .code,
        RefusalCode::QuantizationAsPhysicalResidual,
    );
    observed.inputs[0].quantization = Some(receipt.operation.clone());
    let checked = audit(chemistry(), vec![], &[], &[receipt], &[observed]).unwrap();
    assert_eq!(checked.observations[0].raw_residual, r(-1, 2));
    assert_eq!(checked.observations[0].physical_residual, Rational::ZERO);
}

#[test]
fn receipt_only_audits_and_unlinked_zero_residuals_remain_valid() {
    let receipt = rounding();
    let checked = audit(chemistry(), vec![], &[], std::slice::from_ref(&receipt), &[]).unwrap();
    assert_eq!(checked.quantizations, vec![receipt.clone()]);
    assert!(checked.observations.is_empty());

    let exact_receipt =
        Quantization { input: Rational::integer(100), output: 100, residual: Rational::ZERO, ..receipt };
    let checked = audit(chemistry(), vec![], &[], &[exact_receipt], &[observation()]).unwrap();
    assert_eq!(checked.observations[0].physical_residual, Rational::integer(7));
}

#[test]
fn negative_exact_arithmetic_cannot_underlie_a_nonnegative_physical_reading() {
    let receipt = Quantization { input: r(-1, 2), output: 0, residual: r(1, 2), ..rounding() };
    // This is a valid signed arithmetic operation outside the physical observation context.
    audit(chemistry(), vec![], &[], std::slice::from_ref(&receipt), &[]).unwrap();
    let mut observed = observation();
    observed.inputs = vec![Reading { raw: Rational::ZERO, quantization: Some(receipt.operation.clone()) }];
    observed.outputs = vec![raw(Rational::ZERO)];
    assert_eq!(
        audit(chemistry(), vec![], &[], &[receipt], &[observed]).unwrap_err().code,
        RefusalCode::QuantizationAsPhysicalResidual,
    );
}

#[test]
fn checked_overflow_and_late_refusals_do_not_publish_partial_material_state() {
    let mut ledger = ConservedLedger::new(chemistry(), vec![stock("kiln", "CaCO3", Rational::ONE)]).unwrap();
    let before = ledger.clone();
    let mut transition = calcination(1, Rational::ONE);
    let mut extra = additional_event(2);
    extra.energy[0].opening = energy(i128::MAX);
    transition.energy = extra.energy;
    assert_eq!(ledger.apply(&transition).unwrap_err().code, RefusalCode::QuantityOverflow);
    assert_eq!(ledger, before);
    let mut second = calcination(2, Rational::ONE);
    second.closing.pop();
    assert!(
        audit(
            chemistry(),
            vec![stock("kiln", "CaCO3", Rational::ONE)],
            &[calcination(1, Rational::ONE), second],
            &[],
            &[],
        )
        .is_err()
    );
}

#[test]
fn deterministic_fractional_transfers_preserve_all_atoms() {
    let amount = r(1, 3);
    let mut ledger = ConservedLedger::new(chemistry(), vec![stock("a", "CO2", amount)]).unwrap();
    for n in 0..200u16 {
        let (from, to) = if n % 2 == 0 { ("a", "b") } else { ("b", "a") };
        let mut transition = event(1);
        transition.cause = ContentHash([0; 32]);
        transition.cause.0[..2].copy_from_slice(&(n + 1).to_le_bytes());
        transition.transfers.push(Transfer { species: "CO2".into(), from: from.into(), to: to.into(), moles: amount });
        transition.closing = vec![stock(from, "CO2", Rational::ZERO), stock(to, "CO2", amount)];
        ledger.apply(&transition).unwrap();
        let total =
            ledger.inventory().iter().try_fold(Rational::ZERO, |sum, stock| sum.checked_add(stock.moles)).unwrap();
        assert_eq!(total, amount);
    }
    assert_eq!(ledger.inventory().iter().map(|s| (&s.key.compartment, s.moles)).collect::<BTreeMap<_, _>>().len(), 2);
}
