//! FX-DATA-RIGHTS-02 through this crate's own names. The full set of rules is tested in `fconc-core`
//! (`tests/source_rights.rs`) and by GATE-DATA-01 (`xtask check-data-rights`).

use fconc_mirror::conf::ConfLabel;
use fconc_mirror::source_rights::{
    LicenceObligations, Obligation, Operation, PermissionGrant, Right, SourceKey, SourceRights, UseRequest, WorkKind,
};
use std::collections::BTreeSet;

/// Plan §44.15, item 7: a recorded permission for commercial analysis allows it, although the source is otherwise
/// non-commercial. Without the permission the same use is refused.
#[test]
fn a_recorded_permission_allows_commercial_analysis_of_a_noncommercial_source() {
    let (terms, permission) = ([7; 32], [22; 32]);
    let key = SourceKey::new("NC-WITH-PERMISSION").unwrap();
    let noncommercial = BTreeSet::from([Obligation::NonCommercialPurpose]);
    let matrix = Operation::ALL
        .into_iter()
        .map(|operation| match operation {
            Operation::CommercialAnalysis => (operation, Right::RequiresPermission { grant: Some(permission) }),
            _ => (operation, Right::GrantedWith(noncommercial.clone())),
        })
        .collect();
    let source = LicenceObligations::from_source(
        SourceRights::new(key.clone(), matrix, WorkKind::SourceMaterial, Some(terms), ConfLabel::public()).unwrap(),
    );

    let mut request = UseRequest::new(Operation::CommercialAnalysis);
    let refused: BTreeSet<u16> = source.audit(&request).violations.iter().map(|v| v.code.number()).collect();
    assert_eq!(refused, BTreeSet::from([253]));
    request.grants.push(PermissionGrant {
        reference: permission,
        source: key,
        operation: Operation::CommercialAnalysis,
        terms_sha256: terms,
        waived_obligations: noncommercial,
    });
    let report = source.audit(&request);
    assert!(report.admitted(), "{:?}", report.violations);
}
