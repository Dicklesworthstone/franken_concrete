//! Read the raw-mix outer-box support and report its tight per-modulus faces.
use super::{Assay, CliError, Json, MODULI, array, qty, s, text, whole};
use fconc_core::solver::lp::rawmix::outer::{LotBox, OuterBox};
use fconc_core::wide_lp::Face;
use std::collections::BTreeMap;

fn endpoint(obj: &Json) -> Result<Assay, CliError> {
    s::object(obj, "oxide bounds", &["cao", "sio2", "al2o3", "fe2o3"])?;
    Ok(Assay { cao: qty(obj, "cao")?, sio2: qty(obj, "sio2")?, al2o3: qty(obj, "al2o3")?, fe2o3: qty(obj, "fe2o3")? })
}

pub(super) fn read(obj: &Json) -> Result<OuterBox, CliError> {
    s::object(obj, "outer_box", &["support", "assays"])?;
    let mut assays = BTreeMap::new();
    for row in array(obj, "assays")? {
        s::object(row, "lot box", &["lot", "low", "high"])?;
        let bounds = LotBox { low: endpoint(s::required(row, "low")?)?, high: endpoint(s::required(row, "high")?)? };
        if assays.insert(text(row, "lot")?.to_string(), bounds).is_some() {
            return Err(CliError::usage("duplicate lot in outer box"));
        }
    }
    Ok(OuterBox { support: text(obj, "support")?.into(), assays })
}

pub(super) fn evidence(domain: &OuterBox, checks: Option<[Face; 3]>) -> Json {
    let names = [("cao", "sio2, al2o3, fe2o3"), ("sio2", "al2o3, fe2o3"), ("al2o3", "fe2o3")];
    let mut results = Vec::new();
    if let Some(checks) = checks {
        for ((name, check), (numerator, denominator)) in MODULI.iter().zip(checks).zip(names) {
            results.push((
                *name,
                Json::obj(vec![
                    ("minimum", whole(&check.minimum)),
                    ("maximum", whole(&check.maximum)),
                    ("min_denominator_pct", whole(&check.min_denominator_pct)),
                    ("lower_face", Json::str(&format!("low {numerator}; high {denominator}"))),
                    ("upper_face", Json::str(&format!("high {numerator}; low {denominator}"))),
                    ("floor_face", Json::str(&format!("low {denominator}"))),
                ]),
            ));
        }
    }
    Json::obj(vec![
        ("support", Json::str(&domain.support)),
        ("moduli", Json::obj(results)),
        (
            "warning",
            Json::str(
                "Independent oxide extrema can include physically impossible corners. The certificate covers the supplied enclosure. Physical coverage is conditional on the actual assays lying inside it.",
            ),
        ),
    ])
}
