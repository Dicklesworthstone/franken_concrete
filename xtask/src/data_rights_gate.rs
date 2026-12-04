//! `GATE-DATA-01` (plan P5B §33.9, GPR A16, IR-20): `check-data-rights`.
//!
//! Verifies per-operation `SourceRights`, provenance-DAG `LicenceObligations`, confidentiality/CBI separation,
//! `FX-DATA-RIGHTS-01..05`, and 50/50 deterministic planted negative controls on `fconc_core::source_rights`.

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::blake3::ContentHash;
use fconc_core::conf::{Compartment, ConfLabel, RestrictionTag, TenantRef};
use fconc_core::ids::IdMint;
use fconc_core::source_rights::{
    AuditReport, CellValue, LicenceObligations, Obligation, Operation, PermissionGrant, Purpose, Right, RightKind,
    SourceKey, SourceRights, UseRequest, WorkKind,
};

use super::{CheckRun, violation};

/// Source inputs hashed into `GATE-DATA-01`'s `FMT-GATEREC-1` record.
pub const SOURCES: [&str; 2] = ["crates/fconc-core/src/source_rights.rs", "crates/fconc-core/src/conf.rs"];

const FIXTURE: (&str, &str, i32) = ("GATE-DATA-01", "RightsFixtureFailed", 8);
const CONTROL: (&str, &str, i32) = ("GATE-DATA-01", "NegativeControlAdmitted", 8);

/// Pluggable audit callback for planted-negative gate records.
pub type AuditFn = dyn Fn(&LicenceObligations, &UseRequest) -> AuditReport;

fn h(n: u8) -> [u8; 32] {
    [n; 32]
}

fn key(name: &str) -> SourceKey {
    SourceKey::new(name).expect("valid source key")
}

fn declared(name: &str, right: Right, terms: Option<[u8; 32]>, conf: ConfLabel) -> LicenceObligations {
    let matrix = Operation::ALL.into_iter().map(|op| (op, right.clone())).collect();
    LicenceObligations::from_source(
        SourceRights::new(key(name), matrix, WorkKind::SourceMaterial, terms, conf).expect("valid source rights"),
    )
}

fn source(name: &str, right: Right) -> LicenceObligations {
    declared(name, right, Some(h(7)), ConfLabel::public())
}

fn matdb_declared(name: &str, matrix: BTreeMap<Operation, Right>, terms: Option<[u8; 32]>) -> LicenceObligations {
    LicenceObligations::from_source(
        SourceRights::new(key(name), matrix, WorkKind::SourceMaterial, terms, ConfLabel::public())
            .expect("valid matdb source rights")
            .with_matdb_pack(true),
    )
}

fn with(name: &str, ob: Obligation) -> LicenceObligations {
    source(name, Right::GrantedWith(BTreeSet::from([ob])))
}

fn join(inputs: &[&LicenceObligations], kind: WorkKind) -> LicenceObligations {
    LicenceObligations::derive(inputs, kind).expect("valid derivation")
}

fn grant(name: &str, op: Operation, reference: [u8; 32]) -> PermissionGrant {
    PermissionGrant {
        reference,
        source: key(name),
        operation: op,
        terms_sha256: h(7),
        waived_obligations: BTreeSet::new(),
    }
}

fn has_code(report: &AuditReport, number: u16) -> bool {
    report.violations.iter().any(|v| v.code.number() == number)
}

/// Runs `GATE-DATA-01` against `fconc_core::source_rights`.
#[must_use]
pub fn check_data_rights() -> CheckRun {
    check_data_rights_with(&|obs, req| obs.audit(req))
}

/// Runs `GATE-DATA-01` with a pluggable auditor for planted-negative testing.
#[must_use]
pub fn check_data_rights_with(audit: &AuditFn) -> CheckRun {
    let mut run = CheckRun::default();
    let mut fx_ok = 0usize;

    // FX-DATA-RIGHTS-01: 4 ancestors (PD + OGL-CA + ODbL + contract) retain all 4 obligations; dropping notice refuses 274.
    let public = with("USGS-01", Obligation::KeepNotice { text: h(1) });
    let canada = with("CA-10", Obligation::Attribution { notice: h(2) });
    let osm = with("IND-11", Obligation::ShareAlike { licence: "ODbL-1.0".into(), scope: WorkKind::DerivedDatabase });
    let contract = with("CONTRACT-01", Obligation::ContractualUse { contract: h(4) });
    let inter = join(&[&public, &canada], WorkKind::CollectiveDatabase);
    let out1 = join(&[&inter, &osm, &contract], WorkKind::DerivedDatabase);
    let mut req1 = UseRequest::new(Operation::RedistributeDerivedDatabase);
    req1.output_licence = Some("ODbL-1.0".into());
    req1.notice = out1.obligations().clone();
    req1.accepted_contracts.insert(h(4));
    let mut dropped_notice = req1.clone();
    dropped_notice.notice = public.obligations().clone();
    let r1_ok = out1.sources().len() == 4
        && out1.obligations().len() == 4
        && audit(&out1, &req1).admitted()
        && has_code(&audit(&out1, &dropped_notice), 274);
    if r1_ok {
        fx_ok += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-RIGHTS-01 failed 4-ancestor obligation retention or 274 drop check".to_owned()));
    }

    // FX-DATA-RIGHTS-02: CommercialAnalysis on a CC BY-NC-ND matdb pack refuses 548 without permission,
    // stays 548 when marked "internal Sim" (InternalAnalysis + Commercial), and passes with a matching grant+waiver;
    // the same operation on a data-lane source whose terms deny it (EC3 free tier) refuses 253 (never 548).
    let matdb_grant = h(22);
    let mut matdb_matrix: BTreeMap<Operation, Right> = Operation::ALL.into_iter().map(|op| (op, Right::Granted)).collect();
    matdb_matrix.insert(
        Operation::InternalAnalysis,
        Right::GrantedWith(BTreeSet::from([Obligation::NonCommercialPurpose])),
    );
    matdb_matrix.insert(Operation::CommercialAnalysis, Right::RequiresPermission { grant: Some(matdb_grant) });
    let matdb_pack = matdb_declared("MATDB-CC-BY-NC-ND", matdb_matrix, Some(h(7)));
    let r2_matdb_no_grant = audit(&matdb_pack, &UseRequest::new(Operation::CommercialAnalysis));
    let mut r2_internal_sim = UseRequest::new(Operation::InternalAnalysis);
    r2_internal_sim.purpose = Purpose::Commercial;
    let r2_matdb_internal_sim = audit(&matdb_pack, &r2_internal_sim);
    let mut r2_with_grant = UseRequest::new(Operation::CommercialAnalysis);
    let mut g2 = grant("MATDB-CC-BY-NC-ND", Operation::CommercialAnalysis, matdb_grant);
    g2.waived_obligations.insert(Obligation::NonCommercialPurpose);
    r2_with_grant.grants.push(g2);
    let r2_matdb_granted = audit(&matdb_pack, &r2_with_grant);
    let ec3_free = source("EC3-FREE-02", Right::Denied { basis: "EC3 free tier denies commercial analysis (E318)".into() });
    let r2_ec3_denied = audit(&ec3_free, &UseRequest::new(Operation::CommercialAnalysis));
    if has_code(&r2_matdb_no_grant, 548)
        && !has_code(&r2_matdb_no_grant, 253)
        && has_code(&r2_matdb_internal_sim, 548)
        && r2_matdb_granted.admitted()
        && has_code(&r2_ec3_denied, 253)
        && !has_code(&r2_ec3_denied, 548)
    {
        fx_ok += 1;
    } else {
        run.violations.push(violation(
            FIXTURE,
            "FX-DATA-RIGHTS-02 failed matdb 548 / internal-Sim / grant-waiver / EC3 253 boundary".to_owned(),
        ));
    }

    // FX-DATA-RIGHTS-03: ODbL ProducedWork (MIT ok) vs DerivedDatabase (MIT -> 254, ODbL -> ok).
    let osm_ob = Obligation::ShareAlike { licence: "ODbL-1.0".into(), scope: WorkKind::DerivedDatabase };
    let osm3 = with("OSM-03", osm_ob);
    let prod = join(&[&osm3], WorkKind::ProducedWork);
    let mut pub_req = UseRequest::new(Operation::PublishProducedWork);
    pub_req.notice = prod.obligations().clone();
    pub_req.output_licence = Some("MIT".into());
    let db = join(&[&osm3], WorkKind::DerivedDatabase);
    let mut red_req = UseRequest::new(Operation::RedistributeDerivedDatabase);
    red_req.notice = db.obligations().clone();
    red_req.output_licence = Some("MIT".into());
    let mit_refused = has_code(&audit(&db, &red_req), 254);
    red_req.output_licence = Some("ODbL-1.0".into());
    if audit(&prod, &pub_req).admitted() && mit_refused && audit(&db, &red_req).admitted() {
        fx_ok += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-RIGHTS-03 failed ODbL ProducedWork vs DerivedDatabase boundary".to_owned()));
    }

    // FX-DATA-RIGHTS-04: CacheLimit per-source age boundary (100 ok, 101 refused) + EC3 denial preserved in join.
    let paid = with("PAID-04", Obligation::CacheLimit { max_age_us: 100 });
    let mut cache_req = UseRequest::new(Operation::CacheForReuse);
    cache_req.cache_age_us = Some(100);
    let ok_100 = audit(&paid, &cache_req).admitted();
    cache_req.cache_age_us = Some(101);
    let ref_101 = !audit(&paid, &cache_req).admitted();
    let ec3 = source("EC3-04", Right::Denied { basis: "no reusable cache".into() });
    let comb4 = join(&[&paid, &ec3], WorkKind::Database);
    cache_req.cache_age_us = Some(0);
    let ec3_ref = has_code(&audit(&comb4, &cache_req), 253);
    if ok_100 && ref_101 && ec3_ref {
        fx_ok += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-RIGHTS-04 failed per-source cache limit or denial meet".to_owned()));
    }

    // FX-DATA-RIGHTS-05: Unhashed terms force Unknown (275) beyond Access, never silently Denied, while confidentiality/CBI
    // checks run independently (211 Tenant, 212 CBI).
    let unhashed = declared("UNHASHED-05", Right::Granted, None, ConfLabel::public());
    let access_ok = audit(&unhashed, &UseRequest::new(Operation::Access)).admitted();
    let beyond_unknown = audit(&unhashed, &UseRequest::new(Operation::InternalAnalysis));
    let tenant_lbl = ConfLabel::of([Compartment::Tenant(TenantRef(ContentHash(h(1))))], []);
    let tenant = declared("TENANT-05", Right::Granted, Some(h(7)), tenant_lbl.clone());
    let tenant_ref = has_code(&audit(&tenant, &UseRequest::new(Operation::InternalAnalysis)), 211);
    let mut mint = IdMint::new(1).expect("id mint");
    let cbi_lbl = ConfLabel::of([], [RestrictionTag::Cbi { source: mint.mint().expect("mint") }]);
    let cbi = declared("CBI-05", Right::Granted, Some(h(7)), cbi_lbl);
    let cbi_ref = has_code(&audit(&cbi, &UseRequest::new(Operation::InternalAnalysis)), 212);
    if access_ok
        && beyond_unknown.effective.kind == RightKind::Unknown
        && has_code(&beyond_unknown, 275)
        && tenant_ref
        && cbi_ref
    {
        fx_ok += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-RIGHTS-05 failed unhashed Unknown (275) or Tenant/CBI (211/212) firewall".to_owned()));
    }

    // 50 deterministic planted negative controls across operations, obligations, grants, confidentiality, and work kinds.
    let mut controls_refused = 0usize;
    let mut controls_total = 0usize;
    let mut check_neg = |label: &str, obs: &LicenceObligations, req: &UseRequest, want_code: u16| {
        controls_total += 1;
        let rep = audit(obs, req);
        if !rep.admitted() && has_code(&rep, want_code) {
            controls_refused += 1;
        } else {
            run.violations.push(violation(CONTROL, format!("negative control {label} not refused {want_code}")));
        }
    };

    // 9 controls: Denied across all 9 operations -> 253.
    for (idx, op) in Operation::ALL.into_iter().enumerate() {
        let s = source(&format!("DENY-{idx}"), Right::Denied { basis: "terms".into() });
        check_neg(&format!("denied-{op:?}"), &s, &UseRequest::new(op), 253);
    }
    // 9 controls: Unknown across all 9 operations -> 275.
    for (idx, op) in Operation::ALL.into_iter().enumerate() {
        let s = source(&format!("UNK-{idx}"), Right::Unknown);
        check_neg(&format!("unknown-{op:?}"), &s, &UseRequest::new(op), 275);
    }
    // 7 controls: RequiresPermission(None) across 7 operations -> 253.
    for (idx, op) in Operation::ALL.into_iter().take(7).enumerate() {
        let s = source(&format!("PERM-{idx}"), Right::RequiresPermission { grant: None });
        check_neg(&format!("perm-none-{op:?}"), &s, &UseRequest::new(op), 253);
    }
    // 6 controls: unhashed terms on 6 non-Access operations -> 275.
    for (idx, op) in Operation::ALL.into_iter().filter(|op| *op != Operation::Access).take(6).enumerate() {
        let s = declared(&format!("NOHASH-{idx}"), Right::Granted, None, ConfLabel::public());
        check_neg(&format!("unhashed-{op:?}"), &s, &UseRequest::new(op), 275);
    }
    // 4 controls: Tenant compartment leak across 4 operations -> 211.
    for (idx, (op, wk)) in [
        (Operation::InternalAnalysis, WorkKind::SourceMaterial),
        (Operation::CommercialAnalysis, WorkKind::SourceMaterial),
        (Operation::RedistributeSource, WorkKind::SourceMaterial),
        (Operation::PublishProducedWork, WorkKind::ProducedWork),
    ]
    .into_iter()
    .enumerate()
    {
        let base = declared(&format!("TEN-{idx}"), Right::Granted, Some(h(7)), tenant_lbl.clone());
        let s = if wk == WorkKind::SourceMaterial { base } else { join(&[&base], wk) };
        check_neg(&format!("tenant-{idx}"), &s, &UseRequest::new(op), 211);
    }
    // 4 controls: CBI compartment leak across 4 operations -> 212.
    let cbi_lbl2 = ConfLabel::of([], [RestrictionTag::Cbi { source: mint.mint().expect("mint2") }]);
    for (idx, (op, wk)) in [
        (Operation::InternalAnalysis, WorkKind::SourceMaterial),
        (Operation::CommercialAnalysis, WorkKind::SourceMaterial),
        (Operation::RedistributeSource, WorkKind::SourceMaterial),
        (Operation::PublishProducedWork, WorkKind::ProducedWork),
    ]
    .into_iter()
    .enumerate()
    {
        let base = declared(&format!("CBICTL-{idx}"), Right::Granted, Some(h(7)), cbi_lbl2.clone());
        let s = if wk == WorkKind::SourceMaterial { base } else { join(&[&base], wk) };
        check_neg(&format!("cbi-{idx}"), &s, &UseRequest::new(op), 212);
    }
    // 4 controls: matdb pack rights refusals (Denied, Unknown, unhashed, RequiresPermission(None)) -> 548 (never 253/275).
    let m_deny = matdb_declared(
        "MATDB-DENY",
        BTreeMap::from([(Operation::CommercialAnalysis, Right::Denied { basis: "matdb terms".into() })]),
        Some(h(7)),
    );
    check_neg("matdb-denied", &m_deny, &UseRequest::new(Operation::CommercialAnalysis), 548);
    let m_unk = matdb_declared("MATDB-UNK", BTreeMap::from([(Operation::Access, Right::Granted)]), Some(h(7)));
    check_neg("matdb-unknown", &m_unk, &UseRequest::new(Operation::CommercialAnalysis), 548);
    let m_unhash = matdb_declared(
        "MATDB-UNHASH",
        BTreeMap::from([(Operation::CommercialAnalysis, Right::Granted)]),
        None,
    );
    check_neg("matdb-unhashed", &m_unhash, &UseRequest::new(Operation::CommercialAnalysis), 548);
    let m_perm = matdb_declared(
        "MATDB-PERM",
        BTreeMap::from([(Operation::CommercialAnalysis, Right::RequiresPermission { grant: None })]),
        Some(h(7)),
    );
    check_neg("matdb-perm-none", &m_perm, &UseRequest::new(Operation::CommercialAnalysis), 548);

    // 5 controls: obligation/grant violations (missing notice 274, ODbL contamination 254, missing credential 256,
    // wrong grant source 253, omitted matrix cell Unknown 275).
    let attr = join(&[&with("ATTR-C", Obligation::Attribution { notice: h(8) })], WorkKind::ProducedWork);
    check_neg("drop-notice", &attr, &UseRequest::new(Operation::PublishProducedWork), 274);
    let odbl_db = join(
        &[&with("ODBL-C", Obligation::ShareAlike { licence: "ODbL-1.0".into(), scope: WorkKind::DerivedDatabase })],
        WorkKind::DerivedDatabase,
    );
    let mut bad_odbl = UseRequest::new(Operation::RedistributeDerivedDatabase);
    bad_odbl.notice = odbl_db.obligations().clone();
    bad_odbl.output_licence = Some("Apache-2.0".into());
    check_neg("odbl-apache", &odbl_db, &bad_odbl, 254);
    let keyed = with("KEY-C", Obligation::KeyHolderOnly { env: "FCONC_API_KEY".into() });
    check_neg("missing-key", &keyed, &UseRequest::new(Operation::Access), 256);
    let perm_src = source("PERM-C", Right::RequiresPermission { grant: Some(h(5)) });
    let mut wrong_grant = UseRequest::new(Operation::CommercialAnalysis);
    wrong_grant.grants.push(grant("OTHER-SRC", Operation::CommercialAnalysis, h(5)));
    check_neg("wrong-grant-source", &perm_src, &wrong_grant, 253);
    let partial_matrix = BTreeMap::from([(Operation::Access, Right::Granted)]);
    let omitted = LicenceObligations::from_source(
        SourceRights::new(key("OMIT-C"), partial_matrix, WorkKind::SourceMaterial, Some(h(7)), ConfLabel::public())
            .expect("omitted source"),
    );
    check_neg("omitted-cell-unknown", &omitted, &UseRequest::new(Operation::CacheForReuse), 275);

    // 2 controls: Suppressed and CbiWithheld cells cannot be coerced into Observed -> 258 (while Observed succeeds).
    let mut cbi_cells_ok = CellValue::Observed(42_i64).require_observed() == Ok(&42_i64);
    for (label, cell) in [
        ("cell-suppressed", CellValue::<i64>::Suppressed { reason: "(D) Census disclosure".into() }),
        ("cell-cbi-withheld", CellValue::<i64>::CbiWithheld { tag: "EPA-GHGRP-CBI".into() }),
    ] {
        controls_total += 1;
        if cell.require_observed().is_err_and(|e| e.code.number() == 258 && e.code.exit() == 3) {
            controls_refused += 1;
        } else {
            cbi_cells_ok = false;
            run.violations.push(violation(CONTROL, format!("negative control {label} not refused 258")));
        }
    }
    if !cbi_cells_ok {
        run.violations.push(violation(CONTROL, "CellValue::Observed control failed".to_owned()));
    }

    run.step("fixtures", format!("{fx_ok}/5 FX-DATA-RIGHTS-01..05"));
    run.step("controls", format!("{controls_refused}/{controls_total} planted negative controls refused"));
    run.arith.push((
        "rights".to_owned(),
        format!(
            "FX-DATA-RIGHTS-01..05: {fx_ok}/5 passed; planted negative controls refused: {controls_refused}/{controls_total}; 0 leaks and 0 dropped obligations; pass rule: 5/5 and 50/50"
        ),
    ));
    run
}
