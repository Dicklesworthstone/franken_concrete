//! Canonical physical projections shared by solving and independent recipe checking.
use super::{Json, Kind, LIMITATION, Mix, WATER_MODEL, exact};
use fconc_core::solver::lp::mix::Batch;

fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Cement => "Cement",
        Kind::Scm => "Scm",
        Kind::Filler => "Filler",
        Kind::Aggregate { .. } => "Aggregate",
    }
}

pub(super) fn common(mix: &Mix, digest: &str, year: u16) -> Vec<(&'static str, Json)> {
    vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::str(digest)),
        ("nominal_usd_year", Json::Str(year.to_string())),
        ("water_model", Json::str(WATER_MODEL)),
        (
            "limits",
            Json::obj(vec![
                ("volume_m3", exact(mix.volume_m3)),
                ("air_fraction", exact(mix.air_fraction)),
                ("dosage_water_kg", exact(mix.dosage_water_kg)),
                ("water_density_kg_m3", exact(mix.water_density_kg_m3)),
                ("water_usd_per_kg", exact(mix.water_usd_per_kg)),
                ("minimum_cementitious_kg", exact(mix.minimum_cementitious_kg)),
                ("max_water_cementitious_ratio", exact(mix.max_water_cementitious_ratio)),
                ("max_scm_fraction", exact(mix.max_scm_fraction)),
            ]),
        ),
        ("limitation", Json::str(LIMITATION)),
    ]
}

pub(super) fn batch(mix: &Mix, batch: &Batch) -> Json {
    let draws = batch
        .draws
        .iter()
        .zip(&mix.materials)
        .map(|(draw, material)| {
            let aggregate = matches!(material.kind, Kind::Aggregate { .. });
            let (moisture, absorption) = match material.kind {
                Kind::Aggregate { moisture, absorption } => (exact(moisture), exact(absorption)),
                _ => (Json::Null, Json::Null),
            };
            Json::obj(vec![
                ("material", Json::str(&draw.material)),
                ("source", Json::str(&material.source)),
                ("kind", Json::str(kind(material.kind))),
                ("mass_basis", Json::str(if aggregate { "OvenDry" } else { "DryPowder" })),
                ("density_basis", Json::str(if aggregate { "SSD" } else { "DryParticle" })),
                ("density_kg_m3", exact(material.density_kg_m3)),
                ("minimum_dry_kg", exact(material.minimum_dry_kg)),
                ("available_dry_kg", exact(material.available_dry_kg)),
                ("usd_per_dry_kg", exact(material.usd_per_dry_kg)),
                ("moisture", moisture),
                ("absorption", absorption),
                ("dry_kg", exact(draw.dry_kg)),
                ("batched_kg", exact(draw.batched_kg)),
                ("ssd_kg", draw.ssd_kg.map_or(Json::Null, exact)),
                ("free_water_kg", exact(draw.free_water_kg)),
                ("absolute_volume_m3", exact(draw.absolute_volume_m3)),
                ("cost_usd", exact(draw.cost_usd)),
            ])
        })
        .collect();
    Json::obj(vec![
        ("draws", Json::Arr(draws)),
        ("metered_water_kg", exact(batch.metered_water_kg)),
        ("dosage_water_kg", exact(batch.dosage_water_kg)),
        ("total_water_kg", exact(batch.total_water_kg)),
        ("cementitious_kg", exact(batch.cementitious_kg)),
        ("water_cementitious_ratio", exact(batch.water_cementitious_ratio)),
        ("scm_fraction", exact(batch.scm_fraction)),
        ("batched_mass_kg", exact(batch.batched_mass_kg)),
        ("volume_m3", exact(batch.volume_m3)),
        ("cost_usd", exact(batch.cost_usd)),
    ])
}
