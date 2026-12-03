//! Read-only replay of supplied source clocks, archive coverage and scoped availability assertions.

use super::{CliError, scenario::*};
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::source_availability::{
    ArchiveAvailability, ArchiveKind, AvailabilityAssertionSpec, AvailabilityAssertions, AvailabilityClaim,
    AvailabilityEvent, AvailabilityRecord, CoverageFacet, FetchOutcome, FetchResponse, FirstPrintCapture,
    PublicationDelayPolicy, SourceClocks, SourceHistory, SourceLifecycle, TimeWindow,
};
use fconc_core::time::ConcreteTime;
use fconc_core::units::UnitError;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

pub(super) fn inspect(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = load(args)?;
    let value = &input.value;
    object(
        value,
        "source availability",
        &["schema", "source", "as_of_us", "clocks", "events", "archive", "support_requests", "assertions"],
    )?;
    if text(required(value, "schema")?, "schema")? != "fconc.sources.availability.v1" {
        return Err(CliError::usage("schema must be fconc.sources.availability.v1"));
    }
    let source = label(required(value, "source")?, "source")?;
    let as_of = instant(required(value, "as_of_us")?, "as_of_us")?;
    let mut history = source_history(required(value, "clocks")?, as_of)?;
    for event in array(required(value, "events")?, "events")? {
        apply_event(&mut history, event, as_of)?;
    }
    let archive = archive(required(value, "archive")?, as_of)?;
    let requests = array(required(value, "support_requests")?, "support_requests")?
        .iter()
        .map(|request| support_request(&archive, request, as_of))
        .collect::<Result<Vec<_>, _>>()?;
    let mut assertions = AvailabilityAssertions::default();
    for assertion in array(required(value, "assertions")?, "assertions")? {
        append_assertion(&mut assertions, assertion, source, as_of)?;
    }
    let assertion_records = assertions
        .records()
        .iter()
        .map(|record| {
            Json::obj(vec![
                ("digest", Json::str(&record.digest().to_hex())),
                ("digest_algorithm", Json::str("BLAKE3")),
                ("digest_domain", Json::str("org.frankenconcrete.source-availability.assertion.v1")),
                (
                    "canonical_json",
                    Json::str(std::str::from_utf8(record.canonical_bytes()).expect("core JSON is UTF-8")),
                ),
            ])
        })
        .collect();
    let heads = [
        CoverageFacet::Identity,
        CoverageFacet::Capacity,
        CoverageFacet::RealizedProduction,
        CoverageFacet::Flows,
        CoverageFacet::OwnershipStatus,
    ]
    .into_iter()
    .filter_map(|facet| {
        assertions.latest(source, facet).map(|record| {
            Json::obj(vec![("facet", Json::str(facet.as_str())), ("digest", Json::str(&record.digest().to_hex()))])
        })
    })
    .collect();
    let clocks = history.clocks();
    Ok(VerbOutput::SourcesAvailability(JsonDocument(Json::obj(vec![
        ("schema", Json::str("fconc.sources.availability.audit.v1")),
        ("scope", Json::str("SuppliedMetadataAudit")),
        ("provenance_status", Json::str("SuppliedUnverified")),
        ("input_digest", Json::str(&input.digest.to_hex())),
        ("input_digest_algorithm", Json::str("BLAKE3")),
        ("writes_performed", Json::Bool(false)),
        ("source", Json::str(source)),
        ("as_of_us", time_json(as_of)),
        (
            "lifecycle",
            Json::str(match history.lifecycle_at(as_of) {
                SourceLifecycle::Active => "Active",
                SourceLifecycle::AtRisk => "AtRisk",
                SourceLifecycle::Retired => "Retired",
            }),
        ),
        ("clocks_through_us", history.records().last().map_or(Json::Null, |record| time_json(record.at))),
        (
            "clocks",
            Json::obj(vec![
                ("regulatory_effective_us", optional_time_json(clocks.regulatory_effective())),
                ("reporting_deadline_us", optional_time_json(clocks.reporting_deadline())),
                ("expected_publication", clocks.expected_publication().map_or(Json::Null, window_json)),
                ("last_successful_fetch_us", optional_time_json(clocks.last_successful_fetch())),
                ("observed_release_us", optional_time_json(clocks.observed_release())),
            ]),
        ),
        ("history", Json::Arr(history.records().iter().map(record_json).collect())),
        ("archive", archive_json(&archive)),
        ("support_results", Json::Arr(requests)),
        ("assertions", Json::Arr(assertion_records)),
        ("current_assertions", Json::Arr(heads)),
        ("input", value.clone()),
        (
            "limitations",
            Json::Arr(vec![
                Json::str(
                    "Source status, policy registration, archive audits, capture markers and evidence references are supplied metadata; this command authenticates none of them.",
                ),
                Json::str(
                    "Support bounds are exact half-open UTC reporting intervals. A reporting deadline never sets publication or retirement by itself.",
                ),
                Json::str(
                    "First-print support does not confer counted forecast skill, source admission, real-world authority or permission to fetch.",
                ),
                Json::str(
                    "History and assertions are replayed in memory. No archive, source, ledger, policy or file is modified.",
                ),
            ]),
        ),
    ]))))
}

fn label<'a>(value: &'a Json, context: &str) -> Result<&'a str, CliError> {
    let value = text(value, context)?;
    if value.is_empty() || value.len() > 512 || value.trim() != value || value.chars().any(char::is_control) {
        return Err(CliError::usage(format!("{context} needs a nonempty trimmed label of at most 512 bytes")));
    }
    Ok(value)
}

fn instant(value: &Json, context: &str) -> Result<ConcreteTime, CliError> {
    let micros = i64::try_from(integer(value, context)?)
        .map_err(|_| CliError::usage(format!("{context} exceeds i64 microseconds")))?;
    Ok(ConcreteTime::from_micros(micros))
}

fn optional_time(value: &Json, context: &str) -> Result<Option<ConcreteTime>, CliError> {
    if value == &Json::Null { Ok(None) } else { instant(value, context).map(Some) }
}

fn unsigned(value: &Json, context: &str) -> Result<u64, CliError> {
    u64::try_from(integer(value, context)?)
        .map_err(|_| CliError::usage(format!("{context} exceeds a nonnegative u64 count")))
}

fn boolean(value: &Json, context: &str) -> Result<bool, CliError> {
    match value {
        Json::Bool(value) => Ok(*value),
        _ => Err(CliError::usage(format!("{context} must be a boolean"))),
    }
}

fn digest(value: &Json, context: &str) -> Result<ContentHash, CliError> {
    let value = text(value, context)?;
    if value.len() != 64 || !value.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err(CliError::usage(format!("{context} requires 64 lowercase hexadecimal digits")));
    }
    Ok(ContentHash::from_hex(value).expect("validated hexadecimal digest"))
}

fn optional_digest(value: &Json, context: &str) -> Result<Option<ContentHash>, CliError> {
    if value == &Json::Null { Ok(None) } else { digest(value, context).map(Some) }
}

fn support(value: &Json, context: &str) -> Result<TimeWindow, CliError> {
    object(value, context, &["start_us", "end_us"])?;
    Ok(TimeWindow::new(
        instant(required(value, "start_us")?, "start_us")?,
        instant(required(value, "end_us")?, "end_us")?,
    )?)
}

fn source_history(value: &Json, as_of: ConcreteTime) -> Result<SourceHistory, CliError> {
    object(value, "clocks", &["regulatory_effective_us", "reporting_deadline_us", "publication_policy"])?;
    let regulatory = optional_time(required(value, "regulatory_effective_us")?, "regulatory_effective_us")?;
    let deadline = optional_time(required(value, "reporting_deadline_us")?, "reporting_deadline_us")?;
    let raw_policy = required(value, "publication_policy")?;
    let policy = if raw_policy == &Json::Null {
        None
    } else {
        object(raw_policy, "publication_policy", &["registered_at_us", "window", "evidence"])?;
        let registered_at = instant(required(raw_policy, "registered_at_us")?, "registered_at_us")?;
        if registered_at > as_of {
            return Err(CliError::domain(
                RefusalCode::EmptyResultMisclassified,
                "publication policy is later than as_of_us",
            ));
        }
        let deadline = deadline.ok_or_else(|| {
            CliError::domain(
                RefusalCode::EmptyResultMisclassified,
                "a publication policy requires its separate reporting deadline",
            )
        })?;
        Some(PublicationDelayPolicy::new(
            registered_at,
            deadline,
            support(required(raw_policy, "window")?, "publication window")?,
            digest(required(raw_policy, "evidence")?, "policy evidence")?,
        )?)
    };
    Ok(SourceHistory::new(SourceClocks::new(regulatory, deadline, policy)?))
}

fn apply_event(history: &mut SourceHistory, value: &Json, as_of: ConcreteTime) -> Result<(), CliError> {
    let kind = text(required(value, "kind")?, "event.kind")?;
    let at = instant(required(value, "at_us")?, "event.at_us")?;
    if at > as_of {
        return Err(CliError::domain(RefusalCode::EmptyResultMisclassified, "event is later than as_of_us"));
    }
    match kind {
        "Fetch" => {
            object(value, "Fetch", &["kind", "at_us", "response", "published_at_us"])?;
            let raw = required(value, "response")?;
            object(raw, "response", &["status", "api_error", "schema_valid", "records", "zero_evidence", "withheld"])?;
            let status = u16::try_from(unsigned(required(raw, "status")?, "status")?)
                .map_err(|_| CliError::usage("status exceeds u16"))?;
            let outcome = FetchOutcome::classify(FetchResponse {
                status,
                api_error: boolean(required(raw, "api_error")?, "api_error")?,
                schema_valid: boolean(required(raw, "schema_valid")?, "schema_valid")?,
                records: unsigned(required(raw, "records")?, "records")?,
                zero_evidence: optional_digest(required(raw, "zero_evidence")?, "zero_evidence")?,
                withheld: boolean(required(raw, "withheld")?, "withheld")?,
            })?;
            history.record_fetch(
                at,
                outcome,
                optional_time(required(value, "published_at_us")?, "published_at_us")?,
            )?;
        }
        "ExpirePublicationWindow" => {
            object(value, "ExpirePublicationWindow", &["kind", "at_us"])?;
            history.expire_publication_window(at)?;
        }
        "TemporarilyUnavailable" | "AccessRegression" | "Discontinued" => {
            object(value, "availability event", &["kind", "at_us", "evidence"])?;
            let evidence = digest(required(value, "evidence")?, "event evidence")?;
            let event = match kind {
                "TemporarilyUnavailable" => AvailabilityEvent::TemporarilyUnavailable { evidence },
                "AccessRegression" => AvailabilityEvent::AccessRegression { evidence },
                _ => AvailabilityEvent::Discontinued { evidence },
            };
            history.record_confirmed_event(at, event)?;
        }
        "FormallyRepealed" => {
            object(value, "FormallyRepealed", &["kind", "at_us", "rule", "effective_us", "evidence"])?;
            history.record_confirmed_event(
                at,
                AvailabilityEvent::FormallyRepealed {
                    rule: label(required(value, "rule")?, "rule")?.to_owned(),
                    effective: instant(required(value, "effective_us")?, "effective_us")?,
                    evidence: digest(required(value, "evidence")?, "repeal evidence")?,
                },
            )?;
        }
        _ => return Err(CliError::usage(format!("Unknown availability event {kind:?}"))),
    }
    Ok(())
}

fn archive(value: &Json, as_of: ConcreteTime) -> Result<ArchiveAvailability, CliError> {
    let kind = text(required(value, "kind")?, "archive.kind")?;
    let archive_kind = match kind {
        "AuthenticVintages" => {
            object(value, "archive", &["kind", "coverage", "audited_at_us", "evidence"])?;
            ArchiveKind::AuthenticVintages { coverage: support(required(value, "coverage")?, "coverage")? }
        }
        "Partial" => {
            object(value, "archive", &["kind", "coverage", "gaps", "audited_at_us", "evidence"])?;
            ArchiveKind::Partial {
                coverage: support(required(value, "coverage")?, "coverage")?,
                gaps: array(required(value, "gaps")?, "gaps")?
                    .iter()
                    .map(|gap| support(gap, "gap"))
                    .collect::<Result<_, _>>()?,
            }
        }
        "ProspectiveOnly" => {
            object(value, "archive", &["kind", "since_us", "audited_at_us", "evidence"])?;
            ArchiveKind::ProspectiveOnly { since: instant(required(value, "since_us")?, "since_us")? }
        }
        _ => return Err(CliError::usage(format!("Unknown archive kind {kind:?}"))),
    };
    let audited_at = instant(required(value, "audited_at_us")?, "audited_at_us")?;
    if audited_at > as_of {
        return Err(CliError::domain(RefusalCode::ArchiveOverclaim, "archive audit is later than as_of_us"));
    }
    Ok(ArchiveAvailability::new(archive_kind, audited_at, digest(required(value, "evidence")?, "archive evidence")?)?)
}

fn capture(value: &Json) -> Result<Option<FirstPrintCapture>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    object(value, "capture", &["support", "published_at_us", "captured_at_us", "first_print", "evidence"])?;
    Ok(Some(FirstPrintCapture {
        support: support(required(value, "support")?, "capture.support")?,
        published_at: instant(required(value, "published_at_us")?, "published_at_us")?,
        captured_at: instant(required(value, "captured_at_us")?, "captured_at_us")?,
        first_print: boolean(required(value, "first_print")?, "first_print")?,
        evidence: digest(required(value, "evidence")?, "capture evidence")?,
    }))
}

fn support_request(archive: &ArchiveAvailability, value: &Json, cutoff: ConcreteTime) -> Result<Json, CliError> {
    object(value, "support request", &["support", "as_of_us", "capture"])?;
    let requested = support(required(value, "support")?, "requested support")?;
    let as_of = instant(required(value, "as_of_us")?, "support as_of_us")?;
    let capture = capture(required(value, "capture")?)?;
    let decision = if as_of > cutoff {
        Err(UnitError::new(RefusalCode::ArchiveOverclaim, "support request is later than the scenario as_of_us"))
    } else {
        archive.require_first_print(requested, as_of, capture)
    };
    let refusal = match &decision {
        Ok(()) => Json::Null,
        Err(error) => Json::obj(vec![
            ("code", Json::str(&error.refusal_code().to_string())),
            ("detail", Json::str(&error.to_string())),
        ]),
    };
    Ok(Json::obj(vec![
        ("support", window_json(requested)),
        ("as_of_us", time_json(as_of)),
        ("capture", required(value, "capture")?.clone()),
        ("admitted", Json::Bool(decision.is_ok())),
        ("refusal", refusal),
    ]))
}

fn facet(value: &Json) -> Result<CoverageFacet, CliError> {
    match text(value, "facet")? {
        "Identity" => Ok(CoverageFacet::Identity),
        "Capacity" => Ok(CoverageFacet::Capacity),
        "RealizedProduction" => Ok(CoverageFacet::RealizedProduction),
        "Flows" => Ok(CoverageFacet::Flows),
        "OwnershipStatus" => Ok(CoverageFacet::OwnershipStatus),
        value => {
            Err(CliError::domain(RefusalCode::UnscopedAvailabilityClaim, format!("Unknown coverage facet {value:?}")))
        }
    }
}

fn claim(value: &Json) -> Result<AvailabilityClaim, CliError> {
    if let Json::Str(value) = value {
        return match value.as_str() {
            "NoComprehensiveSeriesFound" => Ok(AvailabilityClaim::NoComprehensiveSeriesFound),
            "SeriesAvailable" => Ok(AvailabilityClaim::SeriesAvailable),
            _ => Err(CliError::domain(
                RefusalCode::UnscopedAvailabilityClaim,
                "a statement must be scoped to a searched catalog, never universal absence",
            )),
        };
    }
    object(value, "claim", &["kind", "count"])?;
    if text(required(value, "kind")?, "claim.kind")? != "SparseOnly" {
        return Err(CliError::usage("an availability claim object must have kind SparseOnly"));
    }
    Ok(AvailabilityClaim::SparseOnly(unsigned(required(value, "count")?, "claim.count")?))
}

fn append_assertion(
    assertions: &mut AvailabilityAssertions,
    value: &Json,
    source: &str,
    as_of: ConcreteTime,
) -> Result<(), CliError> {
    object(
        value,
        "assertion",
        &["facet", "claim", "catalog_digest", "searched_at_us", "exclusions", "coverage", "supersedes"],
    )?;
    for field in ["facet", "claim", "catalog_digest", "searched_at_us", "exclusions", "coverage", "supersedes"] {
        if value.get(field).is_none() {
            return Err(CliError::domain(
                RefusalCode::UnscopedAvailabilityClaim,
                format!("availability assertion lacks required scope field {field}"),
            ));
        }
    }
    let facet = facet(required(value, "facet")?)?;
    let searched_at = instant(required(value, "searched_at_us")?, "searched_at_us")?;
    if searched_at > as_of {
        return Err(CliError::domain(
            RefusalCode::UnscopedAvailabilityClaim,
            "assertion search is later than as_of_us",
        ));
    }
    let predecessor = required(value, "supersedes")?;
    let supersedes = if predecessor == &Json::str("previous") {
        Some(
            assertions
                .latest(source, facet)
                .ok_or_else(|| {
                    CliError::domain(
                        RefusalCode::UnscopedAvailabilityClaim,
                        "previous requires an existing assertion for this source and facet",
                    )
                })?
                .digest(),
        )
    } else {
        optional_digest(predecessor, "supersedes")?
    };
    assertions.append(AvailabilityAssertionSpec {
        source: source.to_owned(),
        facet,
        claim: claim(required(value, "claim")?)?,
        catalog_digest: digest(required(value, "catalog_digest")?, "catalog_digest")?,
        searched_at,
        exclusions: array(required(value, "exclusions")?, "exclusions")?
            .iter()
            .map(|value| label(value, "exclusion").map(str::to_owned))
            .collect::<Result<_, _>>()?,
        coverage: rational(required(value, "coverage")?, "coverage")?,
        supersedes,
    })?;
    Ok(())
}

fn time_json(time: ConcreteTime) -> Json {
    Json::str(&time.micros().to_string())
}
fn optional_time_json(time: Option<ConcreteTime>) -> Json {
    time.map_or(Json::Null, time_json)
}
fn digest_json(digest: ContentHash) -> Json {
    Json::str(&digest.to_hex())
}
fn window_json(window: TimeWindow) -> Json {
    Json::obj(vec![("start_us", time_json(window.start())), ("end_us", time_json(window.end()))])
}

fn outcome_json(outcome: FetchOutcome) -> Json {
    let (kind, extra) = match outcome {
        FetchOutcome::Records(count) => ("Records", vec![("count", Json::str(&count.to_string()))]),
        FetchOutcome::TrueZeroRecords { evidence } => ("TrueZeroRecords", vec![("evidence", digest_json(evidence))]),
        FetchOutcome::NotYetPublished => ("NotYetPublished", vec![]),
        FetchOutcome::QueryOrApiFailure { status } => {
            ("QueryOrApiFailure", vec![("status", Json::str(&status.to_string()))])
        }
        FetchOutcome::Withheld => ("Withheld", vec![]),
    };
    let mut fields = vec![("kind", Json::str(kind))];
    fields.extend(extra);
    Json::obj(fields)
}

fn record_json(record: &AvailabilityRecord) -> Json {
    let (kind, extra) = match &record.event {
        AvailabilityEvent::Fetch { outcome, published_at } => {
            ("Fetch", vec![("outcome", outcome_json(*outcome)), ("published_at_us", optional_time_json(*published_at))])
        }
        AvailabilityEvent::LatePublication => ("LatePublication", vec![]),
        AvailabilityEvent::Active => ("Active", vec![]),
        AvailabilityEvent::TemporarilyUnavailable { evidence } => {
            ("TemporarilyUnavailable", vec![("evidence", digest_json(*evidence))])
        }
        AvailabilityEvent::AccessRegression { evidence } => {
            ("AccessRegression", vec![("evidence", digest_json(*evidence))])
        }
        AvailabilityEvent::Discontinued { evidence } => ("Discontinued", vec![("evidence", digest_json(*evidence))]),
        AvailabilityEvent::FormallyRepealed { rule, effective, evidence } => (
            "FormallyRepealed",
            vec![
                ("rule", Json::str(rule)),
                ("effective_us", time_json(*effective)),
                ("evidence", digest_json(*evidence)),
            ],
        ),
        AvailabilityEvent::PublicationWindowExpired { policy_evidence } => {
            ("PublicationWindowExpired", vec![("policy_evidence", digest_json(*policy_evidence))])
        }
    };
    let mut fields = vec![("at_us", time_json(record.at)), ("kind", Json::str(kind))];
    fields.extend(extra);
    Json::obj(fields)
}

fn archive_json(archive: &ArchiveAvailability) -> Json {
    let (kind, extra) = match archive.kind() {
        ArchiveKind::AuthenticVintages { coverage } => {
            ("AuthenticVintages", vec![("coverage", window_json(*coverage))])
        }
        ArchiveKind::Partial { coverage, gaps } => (
            "Partial",
            vec![
                ("coverage", window_json(*coverage)),
                ("gaps", Json::Arr(gaps.iter().copied().map(window_json).collect())),
            ],
        ),
        ArchiveKind::ProspectiveOnly { since } => ("ProspectiveOnly", vec![("since_us", time_json(*since))]),
    };
    let mut fields = vec![("kind", Json::str(kind))];
    fields.extend(extra);
    fields.extend([("audited_at_us", time_json(archive.audited_at())), ("evidence", digest_json(archive.evidence()))]);
    Json::obj(fields)
}
