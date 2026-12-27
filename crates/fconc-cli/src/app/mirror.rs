//! What the project holds of each public source, and what the publishers allow with it (plan §33.7; BD-106).
//!
//! `mirror catalog`, `mirror rights` and `mirror clocks` answer from `registries/sources.toml` and the capture manifest
//! as they were when this program was built. `mirror verify` hashes the archived files of a checkout again.

use super::{CliError, options};
use fconc_core::blake3::{Blake3, ContentHash, hash_bytes};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use fconc_core::source_registry::{Registry, SourceRow, micros};
use fconc_core::source_rights::{Operation, RightKind};
use fconc_ledger::register::from_utc;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Component, Path, PathBuf};

const REGISTRY: &str = include_str!("../../../../registries/sources.toml");
const MANIFEST: &str = include_str!("../../../../archive/first-print/MANIFEST.jsonl");
const LOSSES: &str = include_str!("../../../../archive/first-print/losses.jsonl");
const MANIFEST_PATH: &str = "archive/first-print/MANIFEST.jsonl";
const LOSSES_PATH: &str = "archive/first-print/losses.jsonl";
/// The periods that the manifest lacks, read from the files by `tools/week1/periods.py`.
const PERIODS: &str = include_str!("../../../../archive/first-print/periods.jsonl");
const PERIODS_PATH: &str = "archive/first-print/periods.jsonl";
/// Files up to this size are read whole and checked by SHA-256; longer ones are read in parts and checked by BLAKE3.
const WHOLE: u64 = 64 << 20;
const PARTLY: &str =
    "The files kept outside the repository were not checked; give --objects the folder that holds them.";
const CATALOG_LIMITATION: &str = "The rights are this project's reading of the publishers' terms, with a quoted sentence behind each; they are not legal advice. `held` counts files that the capture tools fetched and dated. A source with none can still stand in a table under archive/twin/, which keeps the rows it was built from. The plan names more sources than have been read so far.";
const RIGHTS_LIMITATION: &str = "This is the project's reading of the terms as they stood on the day they were read, and no legal advice. Unknown means that no sentence read so far settles the question, so the answer is no until one does. Whether the use is meant for a business or a tenant's data is a separate question; fconc sources audit takes a whole request.";
const VERIFY_LIMITATION: &str = "A good file has the bytes that were hashed when it was fetched. That says nothing about whether the publisher has changed it since, or whether the manifest is itself the original one.";
const CLOCKS_LIMITATION: &str = "`last_changed` is the publishing server's word. A page made anew for each reader gives the time of the visit, and a server can be wrong. `published` is null where no release time was recorded, which says nothing about whether there was one. The forecast scripts decide by their own stricter rules what may enter a forecast.";
const DAY_US: i64 = 86_400_000_000;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

const STRICTEST_FIRST: [RightKind; 5] =
    [RightKind::Denied, RightKind::Unknown, RightKind::RequiresPermission, RightKind::GrantedWith, RightKind::Granted];

/// A file that the manifest lists.
struct Stored {
    path: String,
    /// Kept in the object store and not in the repository, for its size.
    local: bool,
    bytes: u64,
    sha256: String,
    blake3: Option<String>,
}

/// A row of the capture manifest: a fetch, or an extract made from one.
struct Capture {
    /// A source's id, or the label of several.
    source: String,
    at: String,
    extract: bool,
    /// None if the fetch failed.
    file: Option<Stored>,
}

fn text(row: &Json, key: &str) -> Option<String> {
    match row.get(key) {
        Some(Json::Str(value)) => Some(value.clone()),
        _ => None,
    }
}

fn capture(line: &str) -> Option<Capture> {
    let row = Json::parse(line).ok()?;
    let file = match text(&row, "path") {
        None => None,
        Some(path) => Some(Stored {
            path,
            local: match text(&row, "store")?.as_str() {
                "repo" => false,
                "local" => true,
                _ => return None,
            },
            bytes: match row.get("bytes") {
                Some(Json::Int(bytes)) => u64::try_from(*bytes).ok()?,
                _ => return None,
            },
            sha256: text(&row, "sha256")?,
            blake3: text(&row, "blake3"),
        }),
    };
    let extract = text(&row, "schema")? == "first-print-derived/1";
    Some(Capture {
        source: text(&row, "source_id")?,
        at: text(&row, if extract { "derived_at" } else { "captured_at" })?,
        extract,
        file,
    })
}

/// Each line of a file of JSON lines, or the number of the first that cannot be read.
fn lines<T>(what: &str, text: &str, read: impl Fn(&str) -> Option<T>) -> Result<Vec<T>, CliError> {
    let bad = |at: usize| CliError {
        exit: 8,
        code: None,
        also: Vec::new(),
        what: format!("{what}: cannot read line {}", at + 1),
    };
    text.lines().enumerate().map(|(at, line)| read(line).ok_or_else(|| bad(at))).collect()
}

/// The digests of the files that are recorded as lost, each with the cause.
fn losses(what: &str, body: &str) -> Result<BTreeMap<String, String>, CliError> {
    let read = |line: &str| {
        let row = Json::parse(line).ok()?;
        Some((text(&row, "sha256")?, text(&row, "cause")?))
    };
    Ok(lines(what, body, read)?.into_iter().collect())
}

fn registry() -> Registry {
    Registry::parse(REGISTRY).expect("the compiled source registry is read by a test of fconc-core")
}

fn count(number: usize) -> Json {
    Json::Str(number.to_string())
}

/// The latest of some UTC stamps in microseconds, or the epoch if none of them has a time of day.
fn latest<'a>(stamps: impl Iterator<Item = &'a str>) -> Json {
    Json::Str(stamps.filter_map(micros).max().unwrap_or_default().to_string())
}

pub(super) fn catalog(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["family"], &[])?;
    let (registry, captures) = (registry(), lines(MANIFEST_PATH, MANIFEST, capture)?);
    let lost = losses(LOSSES_PATH, LOSSES)?;
    let family = opts.optional("family");
    let sources: Vec<Json> = registry
        .sources
        .iter()
        .filter(|(_, row)| family.is_none_or(|family| row.family == family))
        .map(|(id, row)| {
            Json::obj(vec![
                ("source_id", Json::str(id)),
                ("family", Json::str(&row.family)),
                ("tier", Json::str(&row.tier)),
                ("terms", Json::str(&row.summary)),
                ("obligations", names(&row.obligations)),
                ("rights", rights_of(row)),
                ("held", held(&registry, id, &captures, &lost)),
            ])
        })
        .collect();
    if sources.is_empty() {
        let known: BTreeSet<&str> = registry.sources.values().map(|row| row.family.as_str()).collect();
        let known: Vec<&str> = known.into_iter().collect();
        return Err(CliError::usage(format!("--family takes one of: {}", known.join(", "))));
    }
    let stamps = captures.iter().map(|c| c.at.as_str()).chain(registry.terms.values().map(|t| t.captured_at.as_str()));
    Ok(VerbOutput::MirrorCatalog(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ObservedPublic")),
        ("last_evidence_us", latest(stamps)),
        ("sources_in_registry", count(registry.sources.len())),
        ("sources", Json::Arr(sources)),
        ("limitation", Json::str(CATALOG_LIMITATION)),
    ]))))
}

fn names(values: &[String]) -> Json {
    Json::Arr(values.iter().map(|value| Json::str(value)).collect())
}

fn rights_of(row: &SourceRow) -> Json {
    Json::obj(Operation::ALL.iter().map(|op| (op.as_str(), Json::str(row.right(*op).as_str()))).collect())
}

/// What the archive holds of one source, counting the files that it shares with others under a label.
fn held(registry: &Registry, id: &str, captures: &[Capture], lost: &BTreeMap<String, String>) -> Json {
    let mine: Vec<&Capture> =
        captures.iter().filter(|c| registry.named(&c.source).is_some_and(|ids| ids.contains(&id))).collect();
    let fetched: Vec<(&Capture, &Stored)> =
        mine.iter().filter(|c| !c.extract).filter_map(|c| Some((*c, c.file.as_ref()?))).collect();
    // Stamps of one form sort by time; a bare date sorts before the times of its day.
    let day = |at: Option<&str>| at.map_or(Json::Null, Json::str);
    Json::obj(vec![
        ("files", count(fetched.len())),
        ("bytes", Json::Str(fetched.iter().map(|(_, file)| file.bytes).sum::<u64>().to_string())),
        ("first", day(fetched.iter().map(|(c, _)| c.at.as_str()).min())),
        ("last", day(fetched.iter().map(|(c, _)| c.at.as_str()).max())),
        ("lost", count(fetched.iter().filter(|(_, file)| lost.contains_key(&file.sha256)).count())),
        ("extracts", count(mine.iter().filter(|c| c.extract).count())),
        ("failed_fetches", count(mine.iter().filter(|c| c.file.is_none()).count())),
    ])
}

/// The sources that a name stands for.
fn known<'a>(registry: &'a Registry, name: &str) -> Result<Vec<&'a str>, CliError> {
    registry.named(name).ok_or_else(|| {
        let what = format!("{name:?} is not in registries/sources.toml; run fconc mirror catalog for the sources");
        CliError::domain(RefusalCode::UnknownSourceId, what)
    })
}

/// The UTC stamp of an HTTP date such as `Fri, 13 Nov 2026 16:15:40 GMT`.
fn from_http(date: &str) -> Option<String> {
    let parts: Vec<&str> = date.split_whitespace().collect();
    let [_, day, month, year, time, "GMT"] = parts[..] else { return None };
    let month = 1 + MONTHS.iter().position(|name| *name == month)?;
    let stamp = format!("{year}-{month:02}-{day:0>2}T{time}Z");
    micros(&stamp).map(|_| stamp)
}

/// The moment from which the archive surely had a file. A date without a time counts from the end of its day.
fn in_hand_from(at: &str) -> Option<i64> {
    micros(at).or_else(|| Some(micros(&format!("{at}T00:00:00Z"))? + DAY_US))
}

/// When the last part of a file was published, or None unless that is recorded for every part.
fn all_published(row: &Json) -> Option<i64> {
    let stamp = |at: &Json| if let Json::Str(at) = at { micros(at) } else { None };
    match row.get("published_at")? {
        Json::Obj(parts) => {
            let parts: Option<Vec<i64>> = parts.iter().map(|(_, at)| stamp(at)).collect();
            parts?.into_iter().max()
        }
        at => stamp(at),
    }
}

/// What a reader at the time `at` could have had of a file.
fn at_that_time(held: i64, changed: Option<i64>, published: Option<i64>, at: i64) -> &'static str {
    if held <= at {
        return "InHand";
    }
    match (changed, published) {
        (_, Some(published)) if published > at => "NotYetPublished",
        (Some(changed), _) if changed <= at => "SameBytesOnline",
        (Some(_), _) => "ChangedSince",
        (None, Some(_)) => "FetchedLater",
        (None, None) => "NotRecorded",
    }
}

pub(super) fn clocks(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["source", "at"], &[])?;
    let registry = registry();
    let (source, at) = (opts.optional("source"), opts.optional("at"));
    let wanted = source.map(|name| known(&registry, name)).transpose()?;
    let then = at
        .map(|at| {
            let usage = || CliError::usage(format!("--at takes a UTC time such as 2026-12-15T13:30:00Z, not {at:?}"));
            from_utc(at).ok_or_else(usage)
        })
        .transpose()?;
    let rows = lines(MANIFEST_PATH, MANIFEST, |line| {
        let (capture, row) = (capture(line)?, Json::parse(line).ok()?);
        let held = in_hand_from(&capture.at)?;
        Some((capture, row, held))
    })?;
    let lost = losses(LOSSES_PATH, LOSSES)?;
    let periods: BTreeMap<String, (Json, String)> = lines(PERIODS_PATH, PERIODS, |line| {
        let row = Json::parse(line).ok()?;
        Some((text(&row, "sha256")?, (row.get("covers")?.clone(), text(&row, "read_from")?)))
    })?
    .into_iter()
    .collect();
    let asked = |label: &str| match &wanted {
        None => true,
        Some(wanted) => registry.named(label).is_some_and(|ids| ids.iter().any(|id| wanted.contains(id))),
    };
    let or_null = |value: Option<&str>| value.map_or(Json::Null, Json::str);
    let as_recorded = |row: &Json, key: &str| row.get(key).cloned().unwrap_or(Json::Null);
    let mut files: Vec<(i64, Json)> = Vec::new();
    for (capture, row, held) in rows.iter().filter(|(capture, ..)| asked(&capture.source)) {
        let changed = text(row, "last_modified").and_then(|date| from_http(&date));
        let state = then
            .filter(|_| capture.file.is_some())
            .map(|then| at_that_time(*held, changed.as_deref().and_then(micros), all_published(row), then));
        let kind = match &capture.file {
            None => "FailedFetch",
            Some(_) if capture.extract => "Extract",
            Some(_) => "Fetch",
        };
        let digest = capture.file.as_ref().map(|file| file.sha256.as_str());
        // The manifest's own period first, then the one read from the file.
        let (covers, covers_from) = match row.get("valid_period") {
            Some(period) if *period != Json::Null => (period.clone(), None),
            _ => match digest.and_then(|digest| periods.get(digest)) {
                Some((period, place)) => (period.clone(), Some(place.as_str())),
                None => (Json::Null, None),
            },
        };
        let listed = Json::obj(vec![
            ("source_id", Json::str(&capture.source)),
            ("kind", Json::str(kind)),
            ("captured", Json::str(&capture.at)),
            ("covers", covers),
            ("covers_from", or_null(covers_from)),
            ("published", as_recorded(row, "published_at")),
            ("last_changed", or_null(changed.as_deref())),
            ("at_that_time", or_null(state)),
            ("url", as_recorded(row, "url")),
            ("path", or_null(capture.file.as_ref().map(|file| file.path.as_str()))),
            ("sha256", or_null(digest)),
            ("lost", Json::Bool(digest.is_some_and(|digest| lost.contains_key(digest)))),
        ]);
        files.push((*held, listed));
    }
    files.sort_by_key(|(held, _)| *held);
    Ok(VerbOutput::MirrorClocks(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ObservedPublic")),
        ("last_evidence_us", latest(rows.iter().map(|(capture, ..)| capture.at.as_str()))),
        ("asked", or_null(source)),
        ("at", or_null(at)),
        ("files", Json::Arr(files.into_iter().map(|(_, file)| file).collect())),
        ("limitation", Json::str(CLOCKS_LIMITATION)),
    ]))))
}

pub(super) fn rights(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["source", "op"], &[])?;
    let (name, asked) = (opts.required("source")?, opts.required("op")?);
    let operation = Operation::ALL.into_iter().find(|op| op.as_str() == asked).ok_or_else(|| {
        CliError::usage(format!("--op takes one of: {}", Operation::ALL.map(Operation::as_str).join(", ")))
    })?;
    let registry = registry();
    let ids = known(&registry, name)?;
    let rows: Vec<&SourceRow> = ids.iter().map(|id| &registry.sources[*id]).collect();
    // Of several sources, the strictest decides.
    let right = STRICTEST_FIRST.into_iter().find(|kind| rows.iter().any(|row| row.right(operation) == *kind));
    let right = right.expect("a name stands for at least one source");
    let bound = rows.iter().filter(|row| row.right(operation) == RightKind::GrantedWith);
    let duties: BTreeSet<&String> = bound.flat_map(|row| &row.obligations).collect();
    let cited: BTreeSet<&String> = rows.iter().flat_map(|row| &row.clauses).collect();
    let quotes = cited.iter().map(|id| {
        let clause = &registry.clauses[*id];
        let page = &registry.terms[&clause.terms];
        Json::obj(vec![
            ("clause", Json::str(id)),
            ("quote", Json::str(&clause.quote)),
            ("grants_this", Json::Bool(clause.grants.iter().any(|grant| grant == asked))),
            ("imposes", names(&clause.imposes)),
            ("publisher", Json::str(&page.publisher)),
            ("url", Json::str(&page.url)),
            ("read_at", Json::str(&page.captured_at)),
            ("page_sha256", Json::Str(ContentHash(page.sha256).to_hex())),
            ("page_file", Json::str(&page.file)),
        ])
    });
    let read = cited.iter().map(|id| registry.terms[&registry.clauses[*id].terms].captured_at.as_str());
    Ok(VerbOutput::MirrorRights(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ObservedPublic")),
        ("last_evidence_us", latest(read)),
        ("asked", Json::str(name)),
        ("sources", Json::Arr(ids.iter().map(|id| Json::str(id)).collect())),
        ("operation", Json::str(asked)),
        ("allowed", Json::Bool(matches!(right, RightKind::GrantedWith | RightKind::Granted))),
        ("right", Json::str(right.as_str())),
        ("obligations", Json::Arr(duties.iter().map(|duty| Json::str(duty)).collect())),
        ("quotes", Json::Arr(quotes.collect())),
        ("limitation", Json::str(RIGHTS_LIMITATION)),
    ]))))
}

/// Where a listed file should be, or None if it is in the object store and that was not named.
fn place(file: &Stored, repo: &Path, objects: Option<&Path>) -> Result<Option<PathBuf>, CliError> {
    let listed = Path::new(&file.path);
    let name = listed.file_name();
    let inside = |part: Component<'_>| matches!(part, Component::Normal(_));
    match (file.local, name) {
        (true, Some(name)) if ContentHash::from_hex(&file.sha256).is_some() => {
            Ok(objects.map(|root| root.join(&file.sha256).join(name)))
        }
        (false, Some(_)) if listed.components().all(inside) => Ok(Some(repo.join(listed))),
        _ => Err(CliError {
            exit: 8,
            code: None,
            also: Vec::new(),
            what: format!("the manifest lists {:?}, which is no path", file.path),
        }),
    }
}

/// Whether the file at `path` has the listed bytes, and the hash that says so. None if there is no file.
fn intact(path: &Path, file: &Stored) -> std::io::Result<Option<(bool, &'static str)>> {
    let mut input = match File::open(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        opened => opened?,
    };
    if input.metadata()?.len() != file.bytes {
        return Ok(Some((false, "length")));
    }
    if file.bytes <= WHOLE {
        let mut bytes = Vec::new();
        input.take(WHOLE + 1).read_to_end(&mut bytes)?;
        return Ok(Some((ContentHash(sha256(&bytes)).to_hex() == file.sha256, "SHA-256")));
    }
    let (mut hasher, mut part) = (Blake3::new(), vec![0; 1 << 20]);
    loop {
        match input.read(&mut part)? {
            0 => break,
            read => hasher.update(&part[..read]),
        }
    }
    Ok(Some((file.blake3 == Some(hasher.finalize().to_hex()), "BLAKE3")))
}

pub(super) fn verify(args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let opts = options(args, &["repo", "objects"], &[])?;
    let (repo, objects) = (Path::new(opts.required("repo")?), opts.optional("objects").map(Path::new));
    let io = |path: &Path, error: std::io::Error| CliError {
        exit: 5,
        code: None,
        also: Vec::new(),
        what: format!("Cannot read {}: {error}", path.display()),
    };
    let read = |name: &str| {
        let path = repo.join(name);
        std::fs::read_to_string(&path).map_err(|error| io(&path, error))
    };
    let manifest = read(MANIFEST_PATH)?;
    let captures = lines(MANIFEST_PATH, &manifest, capture)?;
    let lost = losses(LOSSES_PATH, &read(LOSSES_PATH)?)?;
    let (mut files, mut missing, mut altered) = (Vec::new(), Vec::new(), Vec::new());
    let (mut good, mut gone, mut unchecked) = (0, 0, 0);
    for capture in &captures {
        let Some(file) = &capture.file else { continue };
        let found = match place(file, repo, objects)? {
            Some(path) => Some(intact(&path, file).map_err(|error| io(&path, error))?),
            None => None,
        };
        let (state, by) = match found {
            Some(Some((true, by))) => {
                good += 1;
                ("Good", Some(by))
            }
            Some(Some((false, by))) => {
                altered.push(format!("{} (by {by})", file.path));
                continue;
            }
            // A loss that was recorded is known, whether or not anybody looks for the file again.
            _ if lost.contains_key(&file.sha256) => {
                gone += 1;
                ("Lost", None)
            }
            Some(None) => {
                missing.push(file.path.clone());
                continue;
            }
            None => {
                unchecked += 1;
                ("NotChecked", None)
            }
        };
        files.push(Json::obj(vec![
            ("source_id", Json::str(&capture.source)),
            ("at", Json::str(&capture.at)),
            ("path", Json::str(&file.path)),
            ("bytes", Json::Str(file.bytes.to_string())),
            ("sha256", Json::str(&file.sha256)),
            ("state", Json::str(state)),
            ("checked_by", by.map_or(Json::Null, Json::str)),
            ("loss", lost.get(&file.sha256).map_or(Json::Null, |cause| Json::str(cause))),
        ]));
    }
    if !missing.is_empty() || !altered.is_empty() {
        let code = if missing.is_empty() { RefusalCode::DigestMismatch } else { RefusalCode::SnapshotMissingFromCas };
        let list = |what: &str, paths: &[String]| {
            if paths.is_empty() { String::new() } else { format!(" {what}: {}.", paths.join("; ")) }
        };
        return Err(CliError::domain(
            code,
            format!(
                "{} of the {} archived files are not what was captured.{}{}",
                missing.len() + altered.len(),
                captures.iter().filter(|capture| capture.file.is_some()).count(),
                list("Missing", &missing),
                list("Changed", &altered),
            ),
        ));
    }
    let output = Json::obj(vec![
        ("scope", Json::str("LocalArchiveIntegrity")),
        ("input_digest", Json::Str(hash_bytes(manifest.as_bytes()).to_hex())),
        ("input_digest_algorithm", Json::str("BLAKE3")),
        ("good", count(good)),
        ("not_checked", count(unchecked)),
        ("lost", count(gone)),
        ("files", Json::Arr(files)),
        ("limitation", Json::str(VERIFY_LIMITATION)),
    ]);
    Ok((VerbOutput::MirrorVerify(JsonDocument(output)), (unchecked > 0).then_some(PARTLY)))
}
