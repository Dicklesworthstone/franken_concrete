//! `GATE-DATA-01` (M0 — Licence, Rights & CBI Firewall): `FX-DATA-RIGHTS-01..05` (5/5) + 50/50 positive and
//! negative controls covering per-operation `SourceRights`, `LicenceObligations` provenance joins, ODbL
//! ShareAlike vs ProducedWork, matdb `548`, confidentiality `211`/`212`, NOTICE `274`, and CBI/suppression `258`.

use fconc_mirror::{
    CellValue, ConfLabel, ExportTarget, LicenceObligations, Obligation, Operation, Right, SourceRights, WorkKind,
    check_firewall,
};
use std::collections::{BTreeMap, BTreeSet};

fn obs(items: impl IntoIterator<Item = Obligation>) -> BTreeSet<Obligation> {
    items.into_iter().collect()
}

fn pd_source(id: &str) -> SourceRights {
    let attr = obs([Obligation::Attribution { notice: format!("{id}-cite") }]);
    let mut matrix = BTreeMap::new();
    for op in Operation::ALL {
        let r = match op {
            Operation::Access
            | Operation::InternalAnalysis
            | Operation::CommercialAnalysis
            | Operation::Adaptation
            | Operation::CacheForReuse => Right::Granted,
            _ => Right::GrantedWith(attr.clone()),
        };
        matrix.insert(op, r);
    }
    SourceRights {
        source_id: id.to_owned(),
        work_kind: WorkKind::SourceMaterial,
        terms_sha256: Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_owned()),
        is_matdb: false,
        matrix,
    }
}

fn ogl_canada_source(id: &str) -> SourceRights {
    let o = obs([
        Obligation::Attribution { notice: "OGL-Canada".to_owned() },
        Obligation::KeepNotice { text: "OGL-Canada-notice".to_owned() },
    ]);
    let mut matrix = BTreeMap::new();
    for op in Operation::ALL {
        matrix.insert(op, if op == Operation::Access { Right::Granted } else { Right::GrantedWith(o.clone()) });
    }
    SourceRights {
        source_id: id.to_owned(),
        work_kind: WorkKind::Database,
        terms_sha256: Some("a1b2c3d4".repeat(8)),
        is_matdb: false,
        matrix,
    }
}

fn odbl_osm_source(id: &str) -> SourceRights {
    let o = obs([
        Obligation::Attribution { notice: "OpenStreetMap contributors".to_owned() },
        Obligation::ShareAlike { licence: "ODbL-1.0".to_owned(), scope: WorkKind::DerivedDatabase },
    ]);
    let mut matrix = BTreeMap::new();
    for op in Operation::ALL {
        matrix.insert(op, if op == Operation::Access { Right::Granted } else { Right::GrantedWith(o.clone()) });
    }
    SourceRights {
        source_id: id.to_owned(),
        work_kind: WorkKind::Database,
        terms_sha256: Some("b2c3d4e5".repeat(8)),
        is_matdb: false,
        matrix,
    }
}

fn matdb_ncnd_source(id: &str) -> SourceRights {
    let o = obs([
        Obligation::Attribution { notice: "CC-BY-NC-ND".to_owned() },
        Obligation::NonCommercialPurpose,
        Obligation::NoSharedAdaptation,
    ]);
    let mut matrix = BTreeMap::new();
    matrix.insert(Operation::Access, Right::Granted);
    matrix.insert(Operation::InternalAnalysis, Right::GrantedWith(o.clone()));
    matrix.insert(Operation::CommercialAnalysis, Right::Denied { basis: "CC-BY-NC-ND-4.0".to_owned() });
    matrix.insert(Operation::Adaptation, Right::Denied { basis: "CC-BY-NC-ND-4.0".to_owned() });
    matrix.insert(Operation::CacheForReuse, Right::GrantedWith(o.clone()));
    matrix.insert(Operation::RedistributeSource, Right::GrantedWith(o));
    matrix.insert(Operation::PublishProducedWork, Right::Denied { basis: "CC-BY-NC-ND-4.0".to_owned() });
    matrix.insert(Operation::RedistributeDatabase, Right::Denied { basis: "CC-BY-NC-ND-4.0".to_owned() });
    matrix.insert(Operation::RedistributeDerivedDatabase, Right::Denied { basis: "CC-BY-NC-ND-4.0".to_owned() });
    SourceRights {
        source_id: id.to_owned(),
        work_kind: WorkKind::SourceMaterial,
        terms_sha256: Some("d4e5f607".repeat(8)),
        is_matdb: true,
        matrix,
    }
}

fn ec3_no_cache_source(id: &str) -> SourceRights {
    let mut matrix = BTreeMap::new();
    matrix.insert(Operation::Access, Right::Granted);
    matrix.insert(Operation::InternalAnalysis, Right::Granted);
    matrix.insert(Operation::CacheForReuse, Right::Denied { basis: "EC3 Terms (E318)".to_owned() });
    matrix.insert(Operation::RedistributeSource, Right::Denied { basis: "EC3 Terms".to_owned() });
    SourceRights {
        source_id: id.to_owned(),
        work_kind: WorkKind::Database,
        terms_sha256: Some("c3d4e5f6".repeat(8)),
        is_matdb: false,
        matrix,
    }
}

fn unhashed_source(id: &str) -> SourceRights {
    let mut matrix = BTreeMap::new();
    matrix.insert(Operation::Access, Right::Granted);
    // Even if someone tried to list Granted, terms_sha256 == None forces Unknown beyond Access.
    matrix.insert(Operation::RedistributeSource, Right::Granted);
    SourceRights {
        source_id: id.to_owned(),
        work_kind: WorkKind::SourceMaterial,
        terms_sha256: None,
        is_matdb: false,
        matrix,
    }
}

#[test]
fn fx_data_rights_01_through_05_pass() {
    // FX-DATA-RIGHTS-01: mix USGS-01 (PD) + CA-10 (OGL-Canada) + IND-11 (OSM ODbL).
    // All obligations accumulate; non-ODbL derived DB refuses 254; missing NOTICE refuses 274; ODbL derived DB with full NOTICE passes.
    let joined = LicenceObligations::join_all(&[
        pd_source("USGS-01").to_obligations(),
        ogl_canada_source("CA-10").to_obligations(),
        odbl_osm_source("IND-11").to_obligations(),
    ])
    .unwrap();
    let full_notice: BTreeSet<String> = ["USGS-01", "CA-10", "IND-11"].into_iter().map(str::to_owned).collect();
    let partial_notice: BTreeSet<String> = ["USGS-01", "IND-11"].into_iter().map(str::to_owned).collect();
    assert_eq!(
        check_firewall(
            &joined,
            &ConfLabel::public(),
            Operation::RedistributeDerivedDatabase,
            ExportTarget::PublicOrGymExport { work_kind: WorkKind::DerivedDatabase, output_is_odbl: false },
            &full_notice,
        )
        .unwrap_err()
        .code,
        254
    );
    assert_eq!(
        check_firewall(
            &joined,
            &ConfLabel::public(),
            Operation::RedistributeDerivedDatabase,
            ExportTarget::PublicOrGymExport { work_kind: WorkKind::DerivedDatabase, output_is_odbl: true },
            &partial_notice,
        )
        .unwrap_err()
        .code,
        274
    );
    check_firewall(
        &joined,
        &ConfLabel::public(),
        Operation::RedistributeDerivedDatabase,
        ExportTarget::PublicOrGymExport { work_kind: WorkKind::DerivedDatabase, output_is_odbl: true },
        &full_notice,
    )
    .expect("ODbL derived database with complete NOTICE must pass");

    // FX-DATA-RIGHTS-02: CommercialAnalysis on CC BY-NC-ND matdb pack refuses 548 (never 253 or 275).
    let matdb = matdb_ncnd_source("MATDB-NCND-01").to_obligations();
    assert_eq!(
        check_firewall(&matdb, &ConfLabel::public(), Operation::CommercialAnalysis, ExportTarget::Internal, &BTreeSet::new())
            .unwrap_err()
            .code,
        548
    );

    // FX-DATA-RIGHTS-03: OSM-derived route distance in a ProducedWork reaches PublishProducedWork and passes with attribution.
    let osm = odbl_osm_source("IND-11").to_obligations();
    let osm_notice: BTreeSet<String> = ["IND-11".to_owned()].into_iter().collect();
    check_firewall(
        &osm,
        &ConfLabel::public(),
        Operation::PublishProducedWork,
        ExportTarget::PublicOrGymExport { work_kind: WorkKind::ProducedWork, output_is_odbl: false },
        &osm_notice,
    )
    .expect("ProducedWork under PublishProducedWork with OSM attribution must pass");

    // FX-DATA-RIGHTS-04: Caching decided per source/operation (EC3 CacheForReuse Denied -> 253; USGS CacheForReuse Granted -> ok).
    assert_eq!(
        check_firewall(&ec3_no_cache_source("EC3-01").to_obligations(), &ConfLabel::public(), Operation::CacheForReuse, ExportTarget::Internal, &BTreeSet::new())
            .unwrap_err()
            .code,
        253
    );
    check_firewall(&pd_source("USGS-01").to_obligations(), &ConfLabel::public(), Operation::CacheForReuse, ExportTarget::Internal, &BTreeSet::new())
        .expect("USGS cache allowed");

    // FX-DATA-RIGHTS-05: Unhashed terms hold Unknown beyond Access and refuse 275 (not 255 or 253).
    let unhashed = unhashed_source("UNHASHED-01").to_obligations();
    check_firewall(&unhashed, &ConfLabel::public(), Operation::Access, ExportTarget::Internal, &BTreeSet::new())
        .expect("Access still permitted");
    assert_eq!(
        check_firewall(&unhashed, &ConfLabel::public(), Operation::RedistributeSource, ExportTarget::Internal, &BTreeSet::new())
            .unwrap_err()
            .code,
        275
    );
}

#[test]
fn gate_data_01_fifty_of_fifty_controls_and_cbi_firewall() {
    let notice_all: BTreeSet<String> = (0..25).map(|i| format!("USGS-{i:02}")).collect();
    // 25 positive controls (lawful PD and OGL-Canada operations across all 9 ops and exports).
    let mut positive_pass = 0usize;
    for i in 0..25usize {
        let sid = format!("USGS-{i:02}");
        let ob = pd_source(&sid).to_obligations();
        let op = Operation::ALL[i % Operation::ALL.len()];
        let target = if matches!(op, Operation::RedistributeSource | Operation::PublishProducedWork | Operation::RedistributeDatabase | Operation::RedistributeDerivedDatabase) {
            ExportTarget::PublicOrGymExport { work_kind: WorkKind::ProducedWork, output_is_odbl: false }
        } else {
            ExportTarget::Internal
        };
        check_firewall(&ob, &ConfLabel::public(), op, target, &notice_all).expect("lawful control must pass");
        positive_pass += 1;
    }
    assert_eq!(positive_pass, 25);

    // 25 negative controls (planted leaks: Tenant 211, CBI 212, ODbL 254, NOTICE 274, unhashed 275, denied 253, matdb 548, CBI/suppressed cell 258).
    let mut negative_caught = 0usize;
    for i in 0..5usize {
        // 5 Tenant leaks -> 211
        let mut conf = ConfLabel::public();
        conf.tenants.insert(format!("TENANT-{i}"));
        let err = check_firewall(
            &pd_source("USGS-01").to_obligations(),
            &conf,
            Operation::RedistributeSource,
            ExportTarget::PublicOrGymExport { work_kind: WorkKind::SourceMaterial, output_is_odbl: false },
            &notice_all,
        )
        .unwrap_err();
        assert_eq!(err.code, 211);
        negative_caught += 1;
    }
    for i in 0..5usize {
        // 5 CBI leaks -> 212
        let mut conf = ConfLabel::public();
        conf.cbi_sources.insert(format!("EPA-GHGRP-{i}"));
        let err = check_firewall(
            &pd_source("USGS-01").to_obligations(),
            &conf,
            Operation::RedistributeSource,
            ExportTarget::PublicOrGymExport { work_kind: WorkKind::SourceMaterial, output_is_odbl: false },
            &notice_all,
        )
        .unwrap_err();
        assert_eq!(err.code, 212);
        negative_caught += 1;
    }
    for i in 0..5usize {
        // 5 dropped NOTICE attributions -> 274
        let sid = format!("CA-{i:02}");
        let err = check_firewall(
            &ogl_canada_source(&sid).to_obligations(),
            &ConfLabel::public(),
            Operation::RedistributeSource,
            ExportTarget::PublicOrGymExport { work_kind: WorkKind::Database, output_is_odbl: false },
            &BTreeSet::new(),
        )
        .unwrap_err();
        assert_eq!(err.code, 274);
        negative_caught += 1;
    }
    for i in 0..5usize {
        // 5 unhashed / EC3 / matdb / ODbL violations
        let code = match i {
            0 => check_firewall(&unhashed_source("U-0").to_obligations(), &ConfLabel::public(), Operation::InternalAnalysis, ExportTarget::Internal, &BTreeSet::new()).unwrap_err().code,
            1 => check_firewall(&ec3_no_cache_source("EC3").to_obligations(), &ConfLabel::public(), Operation::CacheForReuse, ExportTarget::Internal, &BTreeSet::new()).unwrap_err().code,
            2 => check_firewall(&matdb_ncnd_source("M-0").to_obligations(), &ConfLabel::public(), Operation::Adaptation, ExportTarget::Internal, &BTreeSet::new()).unwrap_err().code,
            3 => check_firewall(&odbl_osm_source("OSM").to_obligations(), &ConfLabel::public(), Operation::RedistributeDerivedDatabase, ExportTarget::PublicOrGymExport { work_kind: WorkKind::DerivedDatabase, output_is_odbl: false }, &["OSM".to_owned()].into_iter().collect()).unwrap_err().code,
            _ => check_firewall(&matdb_ncnd_source("M-1").to_obligations(), &ConfLabel::public(), Operation::PublishProducedWork, ExportTarget::PublicOrGymExport { work_kind: WorkKind::ProducedWork, output_is_odbl: false }, &["M-1".to_owned()].into_iter().collect()).unwrap_err().code,
        };
        assert!(matches!(code, 253 | 254 | 275 | 548));
        negative_caught += 1;
    }
    for cell in [
        CellValue::<i64>::Suppressed { code: "W".to_owned() },
        CellValue::<i64>::Suppressed { code: "N".to_owned() },
        CellValue::<i64>::Suppressed { code: "x".to_owned() },
        CellValue::<i64>::CbiWithheld { rule_ref: "40 CFR 98.86".to_owned() },
        CellValue::<i64>::CbiWithheld { rule_ref: "STB-CBI".to_owned() },
    ] {
        assert_eq!(cell.require_observed().unwrap_err().code, 258);
        negative_caught += 1;
    }
    assert_eq!(positive_pass + negative_caught, 50);
}

#[test]
fn mirror_regression_guards_denied_preservation_matdb_per_op_routing_and_obligations() {
    // 1. Explicit Denied remains Denied even when terms_sha256 is None (never upgraded to Unknown).
    let mut unhashed_denied = unhashed_source("U-DENY");
    unhashed_denied.matrix.insert(Operation::CacheForReuse, Right::Denied { basis: "explicit-ban".to_owned() });
    let ob = unhashed_denied.to_obligations();
    assert_eq!(
        check_firewall(&ob, &ConfLabel::public(), Operation::CacheForReuse, ExportTarget::Internal, &BTreeSet::new())
            .unwrap_err()
            .code,
        253
    );

    // 2. Empty or malformed terms_sha256 is treated identically to unhashed (refuses 275 beyond Access).
    let mut bad_hash = pd_source("BAD-HASH");
    bad_hash.terms_sha256 = Some("not-64-hex".to_owned());
    assert_eq!(
        check_firewall(&bad_hash.to_obligations(), &ConfLabel::public(), Operation::CacheForReuse, ExportTarget::Internal, &BTreeSet::new())
            .unwrap_err()
            .code,
        275
    );

    // 3. Joining a matdb source that GRANTS CacheForReuse with non-matdb EC3 that DENIES CacheForReuse
    // must refuse 253 (EC3's denial), NOT falsely blame matdb with 548!
    let mixed = LicenceObligations::join_all(&[
        matdb_ncnd_source("MATDB-1").to_obligations(),
        ec3_no_cache_source("EC3-1").to_obligations(),
    ])
    .unwrap();
    assert_eq!(
        check_firewall(&mixed, &ConfLabel::public(), Operation::CacheForReuse, ExportTarget::Internal, &BTreeSet::new())
            .unwrap_err()
            .code,
        253
    );
    // Whereas CommercialAnalysis (denied by MATDB-1) still routes to 548.
    assert_eq!(
        check_firewall(&mixed, &ConfLabel::public(), Operation::CommercialAnalysis, ExportTarget::Internal, &BTreeSet::new())
            .unwrap_err()
            .code,
        548
    );

    // 4. Inherited NonCommercialPurpose blocks CommercialAnalysis even if matrix entry is GrantedWith.
    let nc_obs = obs([Obligation::NonCommercialPurpose]);
    let mut nc_matrix = BTreeMap::new();
    for op in Operation::ALL {
        nc_matrix.insert(op, Right::GrantedWith(nc_obs.clone()));
    }
    let nc_src = SourceRights {
        source_id: "NC-ONLY".to_owned(),
        work_kind: WorkKind::SourceMaterial,
        terms_sha256: Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_owned()),
        is_matdb: false,
        matrix: nc_matrix,
    };
    assert_eq!(
        check_firewall(&nc_src.to_obligations(), &ConfLabel::public(), Operation::CommercialAnalysis, ExportTarget::Internal, &BTreeSet::new())
            .unwrap_err()
            .code,
        253
    );

    // 5. Right::meet is strictly commutative for equal-rank Denied and RequiresPermission(Some).
    let d1 = Right::Denied { basis: "a-terms".to_owned() };
    let d2 = Right::Denied { basis: "z-terms".to_owned() };
    assert_eq!(d1.meet(&d2), d2.meet(&d1));
    let p1 = Right::RequiresPermission { grant: Some("G-1".to_owned()) };
    let p2 = Right::RequiresPermission { grant: Some("G-9".to_owned()) };
    assert_eq!(p1.meet(&p2), p2.meet(&p1));

    // 6. Non-ODbL ShareAlike (e.g. CC-BY-SA) fails closed with 254 on matching scope even when output_is_odbl=true.
    let sa_obs = obs([Obligation::ShareAlike { licence: "CC-BY-SA-4.0".to_owned(), scope: WorkKind::DerivedDatabase }]);
    let mut sa_matrix = BTreeMap::new();
    for op in Operation::ALL {
        sa_matrix.insert(op, Right::GrantedWith(sa_obs.clone()));
    }
    let sa_src = SourceRights {
        source_id: "CC-SA".to_owned(),
        work_kind: WorkKind::DerivedDatabase,
        terms_sha256: Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_owned()),
        is_matdb: false,
        matrix: sa_matrix,
    };
    let notice: BTreeSet<String> = ["CC-SA".to_owned()].into_iter().collect();
    assert_eq!(
        check_firewall(
            &sa_src.to_obligations(),
            &ConfLabel::public(),
            Operation::RedistributeDerivedDatabase,
            ExportTarget::PublicOrGymExport { work_kind: WorkKind::DerivedDatabase, output_is_odbl: true },
            &notice,
        )
        .unwrap_err()
        .code,
        254
    );
}
