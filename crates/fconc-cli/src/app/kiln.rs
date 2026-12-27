//! Kiln chemistry under explicit Sim assumptions.
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_core::kiln::{CarbonateFeed, ClinkerChemistry, OxidePartition};
use fconc_core::units::Rational;
use fconc_wire::output::JsonDocument;
use fconc_wire::quality::rational;
use fconc_wire::verbs::VerbOutput;

pub(super) fn clinker(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(
        args,
        &[
            "route",
            "cao-pct",
            "cao-residual-pct",
            "cao-noncarbonate-pct",
            "mgo-pct",
            "mgo-residual-pct",
            "mgo-noncarbonate-pct",
        ],
        &[],
    )?;
    let partition = |oxide: &str| -> Result<OxidePartition, CliError> {
        Ok(OxidePartition::new(
            opts.quantity(&format!("{oxide}-pct"))?,
            opts.quantity(&format!("{oxide}-residual-pct"))?,
            opts.quantity(&format!("{oxide}-noncarbonate-pct"))?,
        )?)
    };
    let cao = opts.quantity("cao-pct")?;
    if cao > Rational::ZERO && cao < Rational::ONE {
        return Err(CliError::usage("--cao-pct is in percent of the clinker: 65.5, not 0.655"));
    }
    let chemistry = ClinkerChemistry::new(partition("cao")?, partition("mgo")?)?;
    let factor = |value: Rational| rational(value.into(), "t_CO2/t_clinker");
    let route = opts.required("route")?;
    let result = match route {
        "h3" => {
            let h3 = chemistry.h3_factor()?;
            Json::obj(vec![
                ("cao_term", factor(h3.cao_term)),
                ("mgo_term", factor(h3.mgo_term)),
                ("process_factor", factor(h3.total)),
            ])
        }
        "carbonate-model" => {
            let model = chemistry.carbonate_model()?;
            Json::obj(vec![
                ("calcite_co2", factor(model.calcite_co2)),
                ("magnesite_co2", factor(model.magnesite_co2)),
                ("gross_co2", factor(model.gross_co2)),
                ("calcite_reaction_heat", rational(model.calcite_heat_gj_per_t.into(), "GJ/t_clinker")),
                ("magnesite_reaction_heat", rational(model.magnesite_heat_gj_per_t.into(), "GJ/t_clinker")),
            ])
        }
        _ => return Err(CliError::usage("--route requires h3 or carbonate-model")),
    };
    Ok(VerbOutput::KilnClinker(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("route", Json::str(route)),
        ("basis", Json::str("one tonne of clinker")),
        ("result", result),
        (
            "limitation",
            Json::str(
                "Assumed oxide partitions. Reaction heat covers carbonate decomposition only. Reporting requires a qualified method and source evidence.",
            ),
        ),
    ]))))
}

pub(super) fn calcine(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts =
        options(args, &["calcite-kg", "magnesite-kg", "calcite-extent", "magnesite-extent", "capture-fraction"], &[])?;
    let feed = CarbonateFeed::new(opts.quantity("calcite-kg")?, opts.quantity("magnesite-kg")?)?;
    let result = feed.calcine_and_capture(
        opts.quantity("calcite-extent")?,
        opts.quantity("magnesite-extent")?,
        opts.quantity("capture-fraction")?,
    )?;
    let kg = |value: Rational| rational(value.into(), "kg");
    Ok(VerbOutput::KilnCalcine(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        (
            "solids",
            Json::obj(vec![
                ("unreacted_calcite", kg(result.unreacted_calcite_kg)),
                ("unreacted_magnesite", kg(result.unreacted_magnesite_kg)),
                ("cao", kg(result.cao_kg)),
                ("mgo", kg(result.mgo_kg)),
            ]),
        ),
        (
            "co2",
            Json::obj(vec![
                ("gross", kg(result.gross_co2_kg)),
                ("stack", kg(result.stack_co2_kg)),
                ("stored", kg(result.stored_co2_kg)),
            ]),
        ),
        (
            "carbon",
            Json::obj(vec![
                ("residual", kg(result.residual_carbon_kg)),
                ("stack", kg(result.stack_carbon_kg)),
                ("stored", kg(result.stored_carbon_kg)),
            ]),
        ),
        (
            "limitation",
            Json::str("Carbonate process gas only. Stored mass assumes the stated capture fraction reaches storage."),
        ),
    ]))))
}
