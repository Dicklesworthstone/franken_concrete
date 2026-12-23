//! Supplied source-rights admission, ancestry and operation-specific regression tests.
use fconc_core::blake3::ContentHash;
use fconc_core::conf::{Compartment, ConfLabel, RestrictionTag, TenantRef};
use fconc_core::ids::IdMint;
use fconc_core::refusal::RefusalCode;
use fconc_core::source_rights::{
    AuditReport, CellValue, InheritedObligation, LicenceObligations, Obligation, Operation, PermissionGrant, Purpose,
    Right, RightKind, SourceKey, SourceRights, UseRequest, WorkKind,
};
use std::collections::{BTreeMap, BTreeSet};

fn h(n: u8) -> [u8; 32] {
    [n; 32]
}

fn key(name: &str) -> SourceKey {
    SourceKey::new(name).unwrap()
}

fn source(name: &str, right: Right) -> LicenceObligations {
    declared(name, right, Some(h(7)), ConfLabel::public())
}

fn declared(name: &str, right: Right, terms: Option<[u8; 32]>, conf: ConfLabel) -> LicenceObligations {
    let matrix = Operation::ALL.into_iter().map(|operation| (operation, right.clone())).collect();
    LicenceObligations::from_source(
        SourceRights::new(key(name), matrix, WorkKind::SourceMaterial, terms, conf).unwrap(),
    )
}

fn with(name: &str, obligation: Obligation) -> LicenceObligations {
    source(name, Right::GrantedWith(BTreeSet::from([obligation])))
}

fn join(inputs: &[&LicenceObligations], kind: WorkKind) -> LicenceObligations {
    LicenceObligations::derive(inputs, kind).unwrap()
}

fn grant(name: &str, operation: Operation, reference: [u8; 32]) -> PermissionGrant {
    PermissionGrant { reference, source: key(name), operation, terms_sha256: h(7), waived_obligations: BTreeSet::new() }
}

fn has(report: &AuditReport, code: RefusalCode) -> bool {
    report.violations.iter().any(|violation| violation.code == code)
}

#[test]
fn schema_has_exactly_the_nine_registered_operations() {
    let names: Vec<_> = Operation::ALL.iter().map(|operation| operation.as_str()).collect();
    assert_eq!(
        names,
        [
            "Access",
            "InternalAnalysis",
            "CommercialAnalysis",
            "Adaptation",
            "CacheForReuse",
            "RedistributeSource",
            "PublishProducedWork",
            "RedistributeDatabase",
            "RedistributeDerivedDatabase",
        ],
    );
    assert_eq!(Operation::ALL.iter().filter(|op| op.is_sharing()).count(), 4);
}

#[test]
fn rights_are_operation_specific_and_omitted_cells_stay_unknown() {
    let matrix = BTreeMap::from([
        (Operation::Access, Right::Granted),
        (Operation::InternalAnalysis, Right::Granted),
        (Operation::CommercialAnalysis, Right::Denied { basis: "terms section 2".into() }),
    ]);
    let item = LicenceObligations::from_source(
        SourceRights::new(key("private"), matrix, WorkKind::SourceMaterial, Some(h(7)), ConfLabel::public()).unwrap(),
    );
    assert!(item.audit(&UseRequest::new(Operation::InternalAnalysis)).admitted());
    assert_eq!(item.effective(Operation::CacheForReuse).kind, RightKind::Unknown);
    let report = item.audit(&UseRequest::new(Operation::CommercialAnalysis));
    assert_eq!(report.effective.kind, RightKind::Denied);
    assert!(has(&report, RefusalCode::LicenceScreenFailed));
    assert!(!has(&report, RefusalCode::RightUnknownForOperation));
    assert_eq!(item.sources()[&key("private")].matrix().len(), 9);
}

#[test]
fn missing_terms_never_grant_beyond_access_and_do_not_erase_denial() {
    let item = declared("unhashed", Right::Granted, None, ConfLabel::public());
    assert!(item.audit(&UseRequest::new(Operation::Access)).admitted());
    for operation in Operation::ALL.into_iter().filter(|op| *op != Operation::Access) {
        let mut request = UseRequest::new(operation);
        request.grants.push(grant("unhashed", operation, h(1)));
        let report = item.audit(&request);
        assert_eq!(report.effective.kind, RightKind::Unknown);
        assert!(has(&report, RefusalCode::RightUnknownForOperation));
    }
    assert_eq!(item.sources()[&key("unhashed")].matrix()[&Operation::CommercialAnalysis], Right::Granted);
    let denied =
        declared("denied", Right::Denied { basis: "explicit denying terms".into() }, None, ConfLabel::public());
    assert_eq!(denied.effective(Operation::CommercialAnalysis).kind, RightKind::Denied);
}

#[test]
fn fx_data_rights_01_retains_four_ancestors_and_every_obligation() {
    let public = with("USGS-01", Obligation::KeepNotice { text: h(1) });
    let canada = with("CA-10", Obligation::Attribution { notice: h(2) });
    let osm = with("IND-11", Obligation::ShareAlike { licence: "ODbL-1.0".into(), scope: WorkKind::DerivedDatabase });
    let contract = with("contract", Obligation::ContractualUse { contract: h(4) });
    let intermediate = join(&[&public, &canada], WorkKind::CollectiveDatabase);
    let output = join(&[&intermediate, &osm, &contract], WorkKind::DerivedDatabase);
    assert_eq!(output.sources().len(), 4);
    assert_eq!(output.obligations().len(), 4);
    let mut request = UseRequest::new(Operation::RedistributeDerivedDatabase);
    request.output_licence = Some("ODbL-1.0".into());
    request.notice = output.obligations().clone();
    request.accepted_contracts.insert(h(4));
    assert!(output.audit(&request).admitted());
    assert_eq!(output.effective(request.operation).kind, RightKind::GrantedWith);
    assert_eq!(intermediate.sources().len(), 2);
    assert_eq!(public.obligations().len(), 1);
}

#[test]
fn identical_notice_bytes_do_not_merge_different_sources() {
    let a = with("a", Obligation::Attribution { notice: h(1) });
    let b = with("b", Obligation::Attribution { notice: h(1) });
    let output = join(&[&a, &b], WorkKind::ProducedWork);
    assert_eq!(output.obligations().len(), 2);
    let mut request = UseRequest::new(Operation::PublishProducedWork);
    request.notice = a.obligations().clone();
    let report = output.audit(&request);
    assert_eq!(report.violations.len(), 1);
    assert_eq!(report.violations[0].source, Some(key("b")));
    assert_eq!(report.violations[0].code, RefusalCode::ObligationDropped);
    request.notice = output.obligations().clone();
    assert!(output.audit(&request).admitted());
}

#[test]
fn duplicate_ancestors_are_idempotent_but_conflicting_records_refuse() {
    let a = source("a", Right::Granted);
    let repeated = join(&[&a, &a], WorkKind::SourceMaterial);
    assert_eq!(repeated, a);
    let changed = declared("a", Right::Granted, Some(h(9)), ConfLabel::public());
    assert_eq!(
        LicenceObligations::derive(&[&a, &changed], WorkKind::Database).unwrap_err().code,
        RefusalCode::DigestMismatch,
    );
    assert_eq!(
        LicenceObligations::derive(&[], WorkKind::Database).unwrap_err().refusal_code(),
        RefusalCode::MissingProvenance,
    );
    assert_eq!(a.sources()[&key("a")].terms_sha256(), Some(h(7)));
}

#[test]
fn all_permission_ancestors_need_their_own_exactly_scoped_grants() {
    let operation = Operation::CommercialAnalysis;
    let a = source("a", Right::RequiresPermission { grant: Some(h(1)) });
    let b = source("b", Right::RequiresPermission { grant: Some(h(2)) });
    let output = join(&[&a, &b], WorkKind::Database);
    let mut request = UseRequest::new(operation);
    request.grants.push(grant("a", operation, h(1)));
    let report = output.audit(&request);
    assert_eq!(report.effective.permissions.len(), 2);
    assert_eq!(report.violations.len(), 1);
    assert_eq!(report.violations[0].source, Some(key("b")));
    request.grants.push(grant("b", operation, h(2)));
    assert!(output.audit(&request).admitted());

    for axis in 0..4 {
        let mut wrong = request.clone();
        match axis {
            0 => wrong.grants[1].source = key("a"),
            1 => wrong.grants[1].operation = Operation::InternalAnalysis,
            2 => wrong.grants[1].terms_sha256 = h(99),
            3 => wrong.grants[1].reference = h(99),
            _ => unreachable!(),
        }
        assert!(has(&output.audit(&wrong), RefusalCode::LicenceScreenFailed));
    }
    let no_reference = source("unset", Right::RequiresPermission { grant: None });
    let mut guessed = UseRequest::new(operation);
    guessed.grants.push(grant("unset", operation, h(3)));
    assert!(has(&no_reference.audit(&guessed), RefusalCode::LicenceScreenFailed));
}

#[test]
fn conflicting_permission_declarations_cannot_be_resolved_by_input_order() {
    let operation = Operation::InternalAnalysis;
    let item = source("a", Right::RequiresPermission { grant: Some(h(1)) });
    let mut request = UseRequest::new(operation);
    let good = grant("a", operation, h(1));
    let mut different = good.clone();
    different.terms_sha256 = h(2);
    request.grants = vec![good, different];
    for _ in 0..2 {
        let report = item.audit(&request);
        assert!(has(&report, RefusalCode::DigestMismatch));
        assert!(has(&report, RefusalCode::LicenceScreenFailed));
        request.grants.reverse();
    }
    request.grants.truncate(1);
    request.grants[0].terms_sha256 = h(7);
    request.grants.push(request.grants[0].clone());
    assert!(item.audit(&request).admitted());
}

#[test]
fn fx_data_rights_02_internal_simulation_is_not_a_noncommercial_exemption() {
    let item = with("NC", Obligation::NonCommercialPurpose);
    let mut request = UseRequest::new(Operation::InternalAnalysis);
    assert!(item.audit(&request).admitted());
    request.purpose = Purpose::Commercial;
    assert!(has(&item.audit(&request), RefusalCode::LicenceScreenFailed));
    request.operation = Operation::CommercialAnalysis;
    let mut permission = grant("NC", Operation::CommercialAnalysis, h(1));
    request.grants.push(permission.clone());
    assert!(!item.audit(&request).admitted(), "an unspecified permission does not waive an obligation");
    permission.waived_obligations.insert(Obligation::NonCommercialPurpose);
    request.grants = vec![permission];
    assert!(item.audit(&request).admitted());
    assert_eq!(item.obligations().len(), 1, "waivers never erase provenance obligations");

    let commercial = UseRequest::new(Operation::CommercialAnalysis);
    assert_eq!(commercial.purpose, Purpose::NonCommercial);
    assert!(!item.audit(&commercial).admitted(), "the operation itself states a commercial purpose");
    let denied = source("EC3", Right::Denied { basis: "commercial use denied".into() });
    assert!(has(&denied.audit(&commercial), RefusalCode::LicenceScreenFailed));
}

#[test]
fn private_adaptation_and_sharing_adapted_material_are_distinct() {
    let item = with("ND", Obligation::NoSharedAdaptation);
    assert!(item.audit(&UseRequest::new(Operation::Adaptation)).admitted());
    let report = join(&[&item], WorkKind::ProducedWork);
    let mut request = UseRequest::new(Operation::PublishProducedWork);
    request.notice = report.obligations().clone();
    assert!(report.audit(&request).admitted());
    request.shared_adaptation = true;
    assert!(!report.audit(&request).admitted());
    let mut permission = grant("ND", request.operation, h(3));
    permission.waived_obligations.insert(Obligation::NoSharedAdaptation);
    request.grants.push(permission);
    assert!(report.audit(&request).admitted());

    let database = join(&[&item], WorkKind::DerivedDatabase);
    let mut share_database = UseRequest::new(Operation::RedistributeDerivedDatabase);
    share_database.notice = database.obligations().clone();
    assert!(!share_database.shared_adaptation);
    assert!(!database.audit(&share_database).admitted(), "a derived database is adapted even without the flag");
}

#[test]
fn fx_data_rights_03_odbl_produced_work_and_derived_database_take_different_paths() {
    let obligation = Obligation::ShareAlike { licence: "ODbL-1.0".into(), scope: WorkKind::DerivedDatabase };
    let osm = with("OSM", obligation.clone());
    let report = join(&[&osm], WorkKind::ProducedWork);
    let mut publish = UseRequest::new(Operation::PublishProducedWork);
    publish.notice = report.obligations().clone();
    publish.output_licence = Some("MIT".into());
    assert!(report.audit(&publish).admitted());

    let database = join(&[&osm], WorkKind::DerivedDatabase);
    let mut redistribute = UseRequest::new(Operation::RedistributeDerivedDatabase);
    redistribute.notice = database.obligations().clone();
    redistribute.output_licence = Some("MIT".into());
    assert!(has(&database.audit(&redistribute), RefusalCode::OdblContamination));
    let mut alleged_waiver = grant("OSM", redistribute.operation, h(1));
    alleged_waiver.waived_obligations.insert(obligation);
    redistribute.grants.push(alleged_waiver);
    assert!(has(&database.audit(&redistribute), RefusalCode::OdblContamination));
    redistribute.output_licence = Some("ODbL-1.0".into());
    assert!(database.audit(&redistribute).admitted());
}

/// A share-alike licence is met only by itself: ODbL output does not satisfy CC BY-SA, nor the reverse.
#[test]
fn one_share_alike_licence_does_not_satisfy_another() {
    for (inherited, output, code) in [
        ("CC-BY-SA-4.0", "ODbL-1.0", RefusalCode::LicenceScreenFailed),
        ("ODbL-1.0", "CC-BY-SA-4.0", RefusalCode::OdblContamination),
    ] {
        let ob = Obligation::ShareAlike { licence: inherited.into(), scope: WorkKind::DerivedDatabase };
        let database = join(&[&with("SA", ob)], WorkKind::DerivedDatabase);
        let mut request = UseRequest::new(Operation::RedistributeDerivedDatabase);
        request.notice = database.obligations().clone();
        request.output_licence = Some(output.into());
        assert!(has(&database.audit(&request), code), "{inherited} released as {output}");
        request.output_licence = Some(inherited.into());
        assert!(database.audit(&request).admitted(), "{inherited} released as itself");
    }
}

/// The rules must also say yes: a public-domain source that asks only for attribution may be used in all nine ways,
/// eight of them commercially. The ninth, `InternalAnalysis`, is never commercial: that has its own operation.
#[test]
fn an_attributed_public_domain_source_may_be_used_for_every_operation() {
    let base = with("USGS-01", Obligation::Attribution { notice: h(3) });
    for operation in Operation::ALL {
        let kind = match operation {
            Operation::PublishProducedWork => WorkKind::ProducedWork,
            Operation::RedistributeDatabase => WorkKind::Database,
            Operation::RedistributeDerivedDatabase => WorkKind::DerivedDatabase,
            _ => WorkKind::SourceMaterial,
        };
        let item = if kind == WorkKind::SourceMaterial { base.clone() } else { join(&[&base], kind) };
        let mut request = UseRequest::new(operation);
        request.purpose = Purpose::Commercial;
        request.notice = item.obligations().clone();
        if operation == Operation::InternalAnalysis {
            assert!(has(&item.audit(&request), RefusalCode::LicenceScreenFailed));
            request.purpose = Purpose::NonCommercial;
        }
        let report = item.audit(&request);
        assert!(report.admitted(), "{operation:?}: {:?}", report.violations);
    }
}

#[test]
fn fx_data_rights_04_cache_permission_is_per_source_and_age_is_exact() {
    let paid = with("paid", Obligation::CacheLimit { max_age_us: 100 });
    let mut request = UseRequest::new(Operation::CacheForReuse);
    assert!(!paid.audit(&request).admitted());
    request.cache_age_us = Some(100);
    assert!(paid.audit(&request).admitted());
    request.cache_age_us = Some(101);
    assert!(!paid.audit(&request).admitted());
    assert!(paid.audit(&UseRequest::new(Operation::InternalAnalysis)).admitted());

    let ec3 = source("EC3", Right::Denied { basis: "no reusable cache".into() });
    assert!(has(&ec3.audit(&request), RefusalCode::LicenceScreenFailed));
    let combined = join(&[&paid, &ec3], WorkKind::Database);
    request.cache_age_us = Some(0);
    let report = combined.audit(&request);
    assert_eq!(report.violations.len(), 1);
    assert_eq!(report.violations[0].source, Some(key("EC3")));
}

#[test]
fn credentials_are_checked_on_access_and_contracts_on_the_requested_use() {
    let keyed = with("keyed", Obligation::KeyHolderOnly { env: "FCONC_SOURCE_KEY".into() });
    let mut request = UseRequest::new(Operation::Access);
    assert!(has(&keyed.audit(&request), RefusalCode::MissingOperatorCredential));
    request.available_credentials.insert("FCONC_SOURCE_KEY".into());
    assert!(keyed.audit(&request).admitted());
    assert!(keyed.audit(&UseRequest::new(Operation::InternalAnalysis)).admitted());

    let contracted = with("contract", Obligation::ContractualUse { contract: h(1) });
    let mut analyze = UseRequest::new(Operation::InternalAnalysis);
    assert!(!contracted.audit(&analyze).admitted());
    analyze.accepted_contracts.insert(h(2));
    assert!(!contracted.audit(&analyze).admitted());
    analyze.accepted_contracts.insert(h(1));
    assert!(contracted.audit(&analyze).admitted());
}

#[test]
fn confidentiality_and_cbi_are_not_licence_decisions() {
    let tenant_label = ConfLabel::of([Compartment::Tenant(TenantRef(ContentHash(h(1))))], []);
    let tenant = declared("tenant", Right::Granted, Some(h(7)), tenant_label.clone());
    let mut request = UseRequest::new(Operation::InternalAnalysis);
    let report = tenant.audit(&request);
    assert_eq!(report.effective.kind, RightKind::Granted);
    assert!(has(&report, RefusalCode::ConfidentialityDowngrade));
    assert!(!has(&report, RefusalCode::LicenceScreenFailed));
    request.destination = tenant_label;
    assert!(tenant.audit(&request).admitted());

    let mut mint = IdMint::new(1).unwrap();
    let cbi_label = ConfLabel::of([], [RestrictionTag::Cbi { source: mint.mint().unwrap() }]);
    let cbi = declared("CBI", Right::Granted, Some(h(7)), cbi_label.clone());
    let combined = join(&[&tenant, &cbi], WorkKind::Database);
    assert!(has(&combined.audit(&request), RefusalCode::CbiField));
    request.destination = request.destination.join(&cbi_label);
    assert!(combined.audit(&request).admitted());
    assert_eq!(combined.conf().compartments.len(), 1);
    assert_eq!(combined.conf().restrictions.len(), 1);
}

#[test]
fn all_blocked_sources_are_reported_without_losing_the_stronger_meet() {
    let unknown = source("a", Right::Unknown);
    let denied = source("b", Right::Denied { basis: "denied".into() });
    let permission = source("c", Right::RequiresPermission { grant: None });
    let output = join(&[&unknown, &denied, &permission], WorkKind::Database);
    let report = output.audit(&UseRequest::new(Operation::InternalAnalysis));
    assert_eq!(report.effective.kind, RightKind::Denied);
    assert_eq!(report.effective.unknown, vec![key("a")]);
    assert_eq!(report.effective.denied, vec![key("b")]);
    assert_eq!(report.effective.permissions.len(), 1);
    assert_eq!(report.violations.len(), 3);
    assert_eq!(
        report.violations.iter().map(|violation| violation.source.clone()).collect::<Vec<_>>(),
        vec![Some(key("a")), Some(key("b")), Some(key("c"))],
    );
}

#[test]
fn a_publication_cannot_choose_an_operation_for_a_different_work_kind() {
    let original = source("a", Right::Granted);
    for (operation, kind) in [
        (Operation::RedistributeSource, WorkKind::SourceMaterial),
        (Operation::PublishProducedWork, WorkKind::ProducedWork),
        (Operation::RedistributeDatabase, WorkKind::Database),
        (Operation::RedistributeDatabase, WorkKind::CollectiveDatabase),
        (Operation::RedistributeDerivedDatabase, WorkKind::DerivedDatabase),
    ] {
        let proper = join(&[&original], kind);
        assert!(proper.audit(&UseRequest::new(operation)).admitted());
        let wrong_kind = if kind == WorkKind::ProducedWork { WorkKind::Database } else { WorkKind::ProducedWork };
        let wrong = join(&[&original], wrong_kind);
        assert!(has(&wrong.audit(&UseRequest::new(operation)), RefusalCode::LicenceScreenFailed));
    }
}

#[test]
fn malformed_catalogue_and_obligation_metadata_is_not_admitted() {
    for name in ["", "source with spaces", "source\n", "é"] {
        assert_eq!(SourceKey::new(name).unwrap_err().code, RefusalCode::UnknownSourceId);
    }
    for obligation in [
        Obligation::ShareAlike { licence: "".into(), scope: WorkKind::DerivedDatabase },
        Obligation::KeyHolderOnly { env: "KEY=value".into() },
    ] {
        let matrix = BTreeMap::from([(Operation::Access, Right::GrantedWith(BTreeSet::from([obligation])))]);
        assert_eq!(
            SourceRights::new(key("a"), matrix, WorkKind::SourceMaterial, Some(h(7)), ConfLabel::public())
                .unwrap_err()
                .code,
            RefusalCode::LicenceScreenFailed,
        );
    }
    let matrix = BTreeMap::from([(Operation::Access, Right::Denied { basis: " ".into() })]);
    assert_eq!(
        SourceRights::new(key("a"), matrix, WorkKind::SourceMaterial, Some(h(7)), ConfLabel::public())
            .unwrap_err()
            .code,
        RefusalCode::LicenceScreenFailed,
    );
}

#[test]
fn permission_and_notice_never_override_a_denied_or_unknown_right() {
    for right in [Right::Unknown, Right::Denied { basis: "explicit".into() }] {
        let item = source("a", right);
        let mut request = UseRequest::new(Operation::InternalAnalysis);
        request.grants.push(grant("a", request.operation, h(1)));
        request.notice = item.obligations().clone();
        assert!(!item.audit(&request).admitted());
    }
}

#[test]
fn matching_permission_waivers_still_require_the_entire_publication_notice() {
    let item = with("a", Obligation::NonCommercialPurpose);
    let report = join(&[&item], WorkKind::ProducedWork);
    let mut request = UseRequest::new(Operation::PublishProducedWork);
    request.purpose = Purpose::Commercial;
    let mut permission = grant("a", request.operation, h(1));
    permission.waived_obligations.insert(Obligation::NonCommercialPurpose);
    request.grants.push(permission);
    let result = report.audit(&request);
    assert_eq!(result.violations.len(), 1);
    assert!(has(&result, RefusalCode::ObligationDropped));
    request.notice =
        BTreeSet::from([InheritedObligation { source: key("a"), obligation: Obligation::NonCommercialPurpose }]);
    assert!(report.audit(&request).admitted());
}

fn choice(kind: usize, n: u8) -> Right {
    match kind {
        0 => Right::Denied { basis: "denied".into() },
        1 => Right::Unknown,
        2 => Right::RequiresPermission { grant: Some(h(n)) },
        3 => Right::GrantedWith(BTreeSet::from([Obligation::Attribution { notice: h(n) }])),
        4 => Right::Granted,
        _ => unreachable!(),
    }
}

#[test]
fn small_domain_meet_and_union_laws_hold_for_every_three_source_combination() {
    for a in 0..5 {
        for b in 0..5 {
            for c in 0..5 {
                let left = source("a", choice(a, 1));
                let middle = source("b", choice(b, 2));
                let right = source("c", choice(c, 3));
                let direct = join(&[&left, &middle, &right], WorkKind::Database);
                let reverse = join(&[&right, &middle, &left], WorkKind::Database);
                let pair = join(&[&left, &middle], WorkKind::ProducedWork);
                let associative = join(&[&pair, &right], WorkKind::Database);
                assert_eq!(direct, reverse);
                assert_eq!(direct, associative);
                let expected = match a.min(b).min(c) {
                    0 => RightKind::Denied,
                    1 => RightKind::Unknown,
                    2 => RightKind::RequiresPermission,
                    3 => RightKind::GrantedWith,
                    4 => RightKind::Granted,
                    _ => unreachable!(),
                };
                let effective = direct.effective(Operation::InternalAnalysis);
                assert_eq!(effective.kind, expected);
                assert_eq!(effective.permissions.len(), [a, b, c].iter().filter(|x| **x == 2).count());
                assert_eq!(direct.obligations().len(), [a, b, c].iter().filter(|x| **x == 3).count());
                let idempotent = join(&[&direct, &direct], WorkKind::Database);
                assert_eq!(idempotent, direct);
            }
        }
    }
}

#[test]
fn commercial_internal_analysis_cannot_bypass_a_denied_commercial_right() {
    let matrix = BTreeMap::from([
        (Operation::Access, Right::Granted),
        (Operation::InternalAnalysis, Right::Granted),
        (Operation::CommercialAnalysis, Right::Denied { basis: "commercial use denied".into() }),
    ]);
    let item = LicenceObligations::from_source(
        SourceRights::new(key("source"), matrix, WorkKind::Database, Some(h(7)), ConfLabel::public()).unwrap(),
    );
    let mut request = UseRequest::new(Operation::InternalAnalysis);
    assert!(item.audit(&request).admitted());
    request.purpose = Purpose::Commercial;
    assert!(has(&item.audit(&request), RefusalCode::LicenceScreenFailed));
    request.operation = Operation::CommercialAnalysis;
    assert!(has(&item.audit(&request), RefusalCode::LicenceScreenFailed));
    request.operation = Operation::Access;
    assert!(item.audit(&request).admitted(), "commercial intent does not redefine source access");
}

#[test]
fn losing_both_a_tenant_compartment_and_cbi_reports_both_boundaries() {
    let mut mint = IdMint::new(1).unwrap();
    let label = ConfLabel::of(
        [Compartment::Tenant(TenantRef(ContentHash(h(1))))],
        [RestrictionTag::Cbi { source: mint.mint().unwrap() }],
    );
    let item = declared("restricted", Right::Granted, Some(h(7)), label);
    let report = item.audit(&UseRequest::new(Operation::InternalAnalysis));
    assert!(has(&report, RefusalCode::ConfidentialityDowngrade));
    assert!(has(&report, RefusalCode::CbiField));
}

#[test]
fn matdb_pack_routes_all_rights_refusals_to_548_without_blaming_non_matdb_ancestors() {
    let mut matdb_matrix: BTreeMap<Operation, Right> =
        Operation::ALL.into_iter().map(|op| (op, Right::Granted)).collect();
    matdb_matrix.insert(Operation::CommercialAnalysis, Right::RequiresPermission { grant: Some(h(9)) });
    let matdb = LicenceObligations::from_source(
        SourceRights::new(key("MATDB-PACK"), matdb_matrix, WorkKind::SourceMaterial, Some(h(7)), ConfLabel::public())
            .unwrap()
            .with_matdb_pack(true),
    );
    let mut ec3_matrix: BTreeMap<Operation, Right> =
        Operation::ALL.into_iter().map(|op| (op, Right::Granted)).collect();
    ec3_matrix.insert(Operation::CacheForReuse, Right::Denied { basis: "EC3 free tier".into() });
    let ec3 = LicenceObligations::from_source(
        SourceRights::new(key("EC3"), ec3_matrix, WorkKind::SourceMaterial, Some(h(7)), ConfLabel::public()).unwrap(),
    );
    let mixed = join(&[&matdb, &ec3], WorkKind::Database);

    // CommercialAnalysis is blocked only by matdb -> 548, never 253.
    let comm = mixed.audit(&UseRequest::new(Operation::CommercialAnalysis));
    assert!(has(&comm, RefusalCode::MatdbRightNotPermitted));
    assert!(!has(&comm, RefusalCode::LicenceScreenFailed));

    // CacheForReuse is blocked only by EC3 -> 253, never 548.
    let cache = mixed.audit(&UseRequest::new(Operation::CacheForReuse));
    assert!(has(&cache, RefusalCode::LicenceScreenFailed));
    assert!(!has(&cache, RefusalCode::MatdbRightNotPermitted));

    // Unhashed matdb pack beyond Access also refuses 548 (sole matdb rights code per IR-27 F09).
    let unhashed_matdb = LicenceObligations::from_source(
        SourceRights::new(
            key("MATDB-UNHASHED"),
            Operation::ALL.into_iter().map(|op| (op, Right::Granted)).collect(),
            WorkKind::SourceMaterial,
            None,
            ConfLabel::public(),
        )
        .unwrap()
        .with_matdb_pack(true),
    );
    let unhash_rep = unhashed_matdb.audit(&UseRequest::new(Operation::InternalAnalysis));
    assert!(has(&unhash_rep, RefusalCode::MatdbRightNotPermitted));
    assert!(!has(&unhash_rep, RefusalCode::RightUnknownForOperation));

    // Work-kind mismatch on a pure matdb pack also routes exclusively to 548 (never 253).
    let kind_mismatch = matdb.audit(&UseRequest::new(Operation::RedistributeDerivedDatabase));
    assert!(has(&kind_mismatch, RefusalCode::MatdbRightNotPermitted));
    assert!(!has(&kind_mismatch, RefusalCode::LicenceScreenFailed));
}

#[test]
fn suppressed_and_cbi_cells_refuse_258_when_coerced_to_observed() {
    assert_eq!(CellValue::Observed(123_i64).require_observed(), Ok(&123_i64));
    let sup = CellValue::<i64>::Suppressed { reason: "(D)".into() }.require_observed().unwrap_err();
    assert_eq!((sup.code, sup.code.number(), sup.code.exit()), (RefusalCode::SuppressedOrCbiImputed, 258, 3));
    let cbi = CellValue::<i64>::CbiWithheld { tag: "EPA-CBI".into() }.require_observed().unwrap_err();
    assert_eq!((cbi.code, cbi.code.number(), cbi.code.exit()), (RefusalCode::SuppressedOrCbiImputed, 258, 3));
}
