//! Bounded, read-only inputs shared by complete simulation replay commands.

use super::{CliError, options};
use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::{Rational, parse_exact_integer};
use std::fs::File;
use std::io::Read;

const MAX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_ITEMS: usize = 4096;

/// The parsed scenario and digest of its exact original UTF-8 bytes.
pub(super) struct ScenarioInput {
    pub value: Json,
    pub digest: ContentHash,
}

/// The bytes of the regular file at `path`, which `--option` names: at most 4 MiB.
pub(super) fn bytes(option: &str, path: &str) -> Result<Vec<u8>, CliError> {
    let io = |error: std::io::Error| CliError {
        exit: 5,
        code: None,
        also: Vec::new(),
        what: format!("Cannot read --{option} {path:?}: {error}"),
    };
    let metadata = std::fs::metadata(path).map_err(io)?;
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return Err(CliError::usage(format!("--{option} must name a regular file of at most 4 MiB")));
    }
    let file = File::open(path).map_err(io)?;
    if !file.metadata().map_err(io)?.is_file() {
        return Err(CliError::usage(format!("--{option} must name a regular file")));
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).map_err(io)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(CliError::usage(format!("--{option} exceeds the 4 MiB limit")));
    }
    Ok(bytes)
}

pub(super) fn load(args: &[String]) -> Result<ScenarioInput, CliError> {
    let parsed = options(args, &["input"], &[])?;
    read(parsed.required("input")?)
}

/// The scenario in the file that `--input` names.
pub(super) fn read(path: &str) -> Result<ScenarioInput, CliError> {
    let bytes = bytes("input", path)?;
    let source = std::str::from_utf8(&bytes).map_err(|_| CliError::usage("--input must contain UTF-8 JSON"))?;
    let value = Json::parse(source).map_err(|error| {
        CliError::domain(RefusalCode::NonCanonicalExactInteger, format!("Invalid scenario JSON: {error}"))
    })?;
    Ok(ScenarioInput { value, digest: hash_bytes(&bytes) })
}

pub(super) fn object(value: &Json, context: &str, allowed_fields: &[&str]) -> Result<(), CliError> {
    let Json::Obj(fields) = value else {
        return Err(CliError::usage(format!("{context} must be an object")));
    };
    for (name, _) in fields {
        if !allowed_fields.contains(&name.as_str()) {
            return Err(CliError::usage(format!("Unknown field {context}.{name}")));
        }
    }
    Ok(())
}

pub(super) fn required<'a>(value: &'a Json, key: &str) -> Result<&'a Json, CliError> {
    value.get(key).ok_or_else(|| CliError::usage(format!("Missing required field {key:?}")))
}

pub(super) fn text<'a>(value: &'a Json, context: &str) -> Result<&'a str, CliError> {
    match value {
        Json::Str(text) => Ok(text),
        _ => Err(CliError::usage(format!("{context} must be a string"))),
    }
}

pub(super) fn array<'a>(value: &'a Json, context: &str) -> Result<&'a [Json], CliError> {
    match value {
        Json::Arr(items) if items.len() <= MAX_ITEMS => Ok(items),
        Json::Arr(_) => Err(CliError::usage(format!("{context} exceeds the {MAX_ITEMS}-item limit"))),
        _ => Err(CliError::usage(format!("{context} must be an array"))),
    }
}

pub(super) fn integer(value: &Json, context: &str) -> Result<i128, CliError> {
    let Json::Str(source) = value else {
        return Err(CliError::domain(
            RefusalCode::NonCanonicalExactInteger,
            format!("{context} must be a canonical decimal integer string, never a JSON number"),
        ));
    };
    parse_exact_integer(source).map_err(|error| CliError::domain(error.refusal_code(), format!("{context}: {error}")))
}

pub(super) fn rational(value: &Json, context: &str) -> Result<Rational, CliError> {
    if let Json::Str(source) = value {
        return Rational::parse_decimal(source)
            .map_err(|error| CliError::domain(error.refusal_code(), format!("{context}: {error}")));
    }
    if !matches!(value, Json::Obj(_)) {
        return Err(CliError::domain(
            RefusalCode::NonCanonicalExactInteger,
            format!("{context} must be an exact decimal string or a reduced numerator/denominator object"),
        ));
    }
    object(value, context, &["numerator", "denominator"])?;
    let numerator = integer(required(value, "numerator")?, context)?;
    let denominator = integer(required(value, "denominator")?, context)?;
    if denominator <= 0 {
        return Err(CliError::domain(
            RefusalCode::NonCanonicalExactInteger,
            format!("{context} needs a positive denominator"),
        ));
    }
    let result = Rational::new(numerator, denominator)
        .map_err(|error| CliError::domain(error.refusal_code(), format!("{context}: {error}")))?;
    if result.num() != numerator || result.den() != denominator {
        return Err(CliError::domain(
            RefusalCode::NonCanonicalExactInteger,
            format!("{context} must already be reduced"),
        ));
    }
    Ok(result)
}

pub(super) fn hash(value: &Json, context: &str) -> Result<ContentHash, CliError> {
    ContentHash::from_hex(text(value, context)?)
        .ok_or_else(|| CliError::usage(format!("{context} must contain exactly 64 hexadecimal digits")))
}
