//! The audit renders full exact material checks and unadjusted measurements.

use super::exact;
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_ledger::conservation::carbon::{CarbonReport, ElementalCarbon, SpeciesMass};
use fconc_ledger::conservation::*;

pub(super) fn encode(audit: Audit, carbon: Option<&CarbonReport>, input_digest: ContentHash) -> Json {
    Json::obj(vec![
        ("scope", Json::str("SuppliedSimConservation")),
        ("input_digest", Json::Str(input_digest.to_hex())),
        ("writes_performed", Json::Bool(false)),
        ("molecular_unit", Json::str("mol")),
        ("elemental_unit", Json::str("mol_atoms")),
        ("energy_quantum", Json::str("1e-8J")),
        ("delivery_quantum", Json::str("ug")),
        ("inventory", Json::Arr(audit.inventory.iter().map(stock).collect())),
        ("transitions", Json::Arr(audit.transitions.iter().map(transition).collect())),
        ("quantizations", Json::Arr(audit.quantizations.iter().map(quantization).collect())),
        ("observations", Json::Arr(audit.observations.iter().map(observation).collect())),
        ("carbon", carbon.map_or(Json::Null, carbon_report)),
        ("limitations", Json::Arr([
            "Supplied Sim formulas, reaction rows, opening inventory and evidence references; no matdb admission or source authentication.",
            "Exact modeled balances and explicit delivery/posting identities; no physical feasibility, thermodynamic sufficiency, payment or settlement claim.",
            "Energy closes on declared HHV or LHV; enthalpy claim references do not automatically introduce reaction heat.",
            "Observational residuals have no causal attribution or statistical discrepancy-case admission; a separating-measurement model is required.",
            "The origins and states of carbon are the scenario's own statements. No credit, CO2e or avoided emission follows from them.",
            "No durable publication, operational action, independent certificate or real-world authority.",
        ].iter().map(|value| Json::str(value)).collect())),
    ])
}

fn carbon_report(report: &CarbonReport) -> Json {
    Json::obj(vec![
        ("mass_unit", Json::str("kg")),
        ("total", exact(report.total)),
        ("states", Json::Arr(report.states.iter().map(ElementalCarbon::to_json).collect())),
        ("flows", Json::Arr(report.flows.iter().map(SpeciesMass::to_json).collect())),
    ])
}

fn stock(value: &Stock) -> Json {
    Json::obj(vec![
        ("compartment", Json::Str(value.key.compartment.clone())),
        ("species", Json::Str(value.key.species.clone())),
        ("moles", exact(value.moles)),
    ])
}

fn transition(value: &TransitionAudit) -> Json {
    Json::obj(vec![
        ("cause", Json::Str(value.cause.to_hex())),
        (
            "species_balances",
            Json::Arr(
                value
                    .species
                    .iter()
                    .map(|balance| {
                        Json::obj(vec![
                            ("compartment", Json::Str(balance.key.compartment.clone())),
                            ("species", Json::Str(balance.key.species.clone())),
                            ("opening", exact(balance.opening)),
                            ("input", exact(balance.input)),
                            ("output", exact(balance.output)),
                            ("reaction_net", exact(balance.reaction_net)),
                            ("closing", exact(balance.closing)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "element_balances",
            Json::Arr(
                value
                    .elements
                    .iter()
                    .map(|balance| {
                        Json::obj(vec![
                            ("compartment", Json::Str(balance.compartment.clone())),
                            ("element", Json::str(balance.element.symbol())),
                            ("opening", exact(balance.opening)),
                            ("input", exact(balance.input)),
                            ("output", exact(balance.output)),
                            ("closing", exact(balance.closing)),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("energy_balances_checked", Json::Str(value.additional_checks[0].to_string())),
        ("delivery_reconciliations_checked", Json::Str(value.additional_checks[1].to_string())),
        ("balanced_journal_entries_checked", Json::Str(value.additional_checks[2].to_string())),
    ])
}

fn quantization(value: &Quantization) -> Json {
    Json::obj(vec![
        ("operation", Json::Str(value.operation.clone())),
        ("cause", Json::Str(value.cause.to_hex())),
        ("unit", Json::Str(value.unit.clone())),
        ("rule", Json::str("HalfEven")),
        ("input", exact(value.input)),
        ("quantum", Json::Str(value.quantum.to_string())),
        ("output", Json::Str(value.output.to_string())),
        ("residual_output_minus_input", exact(value.residual)),
    ])
}

fn reading(value: &Reading) -> Json {
    Json::obj(vec![
        ("raw", exact(value.raw)),
        ("quantization", value.quantization.as_ref().map_or(Json::Null, |id| Json::Str(id.clone()))),
    ])
}

fn observation(value: &ObservedResidual) -> Json {
    let observed = &value.observation;
    Json::obj(vec![
        ("id", Json::Str(observed.id.clone())),
        ("support", Json::Str(observed.support.clone())),
        ("unit", Json::Str(observed.unit.clone())),
        ("evidence", Json::Str(observed.evidence.to_hex())),
        ("opening", reading(&observed.opening)),
        ("inputs", Json::Arr(observed.inputs.iter().map(reading).collect())),
        ("outputs", Json::Arr(observed.outputs.iter().map(reading).collect())),
        ("closing", reading(&observed.closing)),
        ("raw_residual", exact(value.raw_residual)),
        ("quantization_contribution", exact(value.quantization_contribution)),
        ("physical_residual", exact(value.physical_residual)),
        (
            "attribution",
            Json::obj(vec![
                ("status", Json::str("Indeterminate")),
                ("reason", Json::str("NonIdentifiable")),
                ("required_next_evidence", Json::str("Registered separating measurement and measurement-error model")),
            ]),
        ),
    ])
}
