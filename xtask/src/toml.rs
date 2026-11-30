//! A strict reader for the TOML subset the registries use: top-level `key = value` lines, `[[array]]` tables,
//! values that are basic strings, integers, booleans or one-line arrays of strings, and `#` comments. Anything else is
//! refused with its line number, so a registry cannot quietly mean something the reader did not parse.

/// A value of the subset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A basic string.
    Str(String),
    /// An integer.
    Int(i64),
    /// `true` or `false`.
    Bool(bool),
    /// A one-line array of strings.
    Arr(Vec<String>),
}

/// A parsed file: top-level keys, then each `[[name]]` table in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Doc {
    /// Keys before the first table.
    pub top: Vec<(String, Value)>,
    /// `(array name, keys)` for each `[[array name]]` table.
    pub tables: Vec<(String, Vec<(String, Value)>)>,
}

/// Looks up a key in a key list.
#[must_use]
pub fn get<'a>(keys: &'a [(String, Value)], key: &str) -> Option<&'a Value> {
    keys.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// Parses `text`.
///
/// # Errors
/// `line N: what` for the first line outside the subset.
pub fn parse(text: &str) -> Result<Doc, String> {
    let mut doc = Doc::default();
    for (n, raw) in text.lines().enumerate() {
        let err = |what: &str| format!("line {}: {what}", n + 1);
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix("[[").and_then(|l| l.strip_suffix("]]")) {
            if !is_key(name) {
                return Err(err("bad table name"));
            }
            doc.tables.push((name.to_owned(), Vec::new()));
            continue;
        }
        let (k, v) = line.split_once('=').ok_or_else(|| err("expected key = value"))?;
        let (k, v) = (k.trim(), v.trim());
        if !is_key(k) {
            return Err(err("bad key"));
        }
        let value = value(v).map_err(|e| err(&e))?;
        let keys = match doc.tables.last_mut() {
            Some((_, keys)) => keys,
            None => &mut doc.top,
        };
        if keys.iter().any(|(e, _)| e == k) {
            return Err(err(&format!("duplicate key {k}")));
        }
        keys.push((k.to_owned(), value));
    }
    Ok(doc)
}

fn is_key(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Drops a `#` comment that is outside any string.
fn strip_comment(line: &str) -> &str {
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match c {
            '\\' if in_str && !escaped => {
                escaped = true;
                continue;
            }
            '"' if !escaped => in_str = !in_str,
            '#' if !in_str => return &line[..i],
            _ => {}
        }
        escaped = false;
    }
    line
}

fn value(v: &str) -> Result<Value, String> {
    if v.starts_with('"') {
        let (s, rest) = string(v)?;
        if !rest.trim().is_empty() {
            return Err("text after the string".to_owned());
        }
        return Ok(Value::Str(s));
    }
    if let Some(inner) = v.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
        let mut items = Vec::new();
        let mut rest = inner.trim();
        while !rest.is_empty() {
            let (s, after) = string(rest)?;
            items.push(s);
            rest = after.trim_start();
            if let Some(r) = rest.strip_prefix(',') {
                rest = r.trim_start();
            } else if !rest.is_empty() {
                return Err("expected ',' between array items".to_owned());
            }
        }
        return Ok(Value::Arr(items));
    }
    match v {
        "true" => return Ok(Value::Bool(true)),
        "false" => return Ok(Value::Bool(false)),
        _ => {}
    }
    v.parse::<i64>().map(Value::Int).map_err(|_| format!("unsupported value {v:?}"))
}

/// Reads one basic string at the start of `s`; returns it and the rest.
fn string(s: &str) -> Result<(String, &str), String> {
    let body = s.strip_prefix('"').ok_or("expected a string")?;
    let mut out = String::new();
    let mut chars = body.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((out, &body[i + 1..])),
            '\\' => match chars.next().map(|(_, e)| e) {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                _ => return Err("unsupported escape".to_owned()),
            },
            c if (c as u32) < 0x20 => return Err("control character in string".to_owned()),
            c => out.push(c),
        }
    }
    Err("unterminated string".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_subset() {
        let d = parse(
            "# head\nschema_version = 1\nflag = false\nname = \"a # not a comment\" # a comment\n\n[[crate]]\nname = \"x\"\n\
             deps = [\"a\", \"M1:b\"]\nempty = []\n[[crate]]\nname = \"y\\\"q\"\n",
        )
        .unwrap();
        assert_eq!(get(&d.top, "schema_version"), Some(&Value::Int(1)));
        assert_eq!(get(&d.top, "flag"), Some(&Value::Bool(false)));
        assert_eq!(get(&d.top, "name"), Some(&Value::Str("a # not a comment".to_owned())));
        assert_eq!(d.tables.len(), 2);
        assert_eq!(get(&d.tables[0].1, "deps"), Some(&Value::Arr(vec!["a".to_owned(), "M1:b".to_owned()])));
        assert_eq!(get(&d.tables[0].1, "empty"), Some(&Value::Arr(vec![])));
        assert_eq!(get(&d.tables[1].1, "name"), Some(&Value::Str("y\"q".to_owned())));
    }

    #[test]
    fn refuses_what_it_does_not_read() {
        for (src, line) in [
            ("[table]\n", "line 1"),
            ("a = 1.5\n", "line 1"),
            ("a = yes\n", "line 1"),
            ("a = 1\na = 2\n", "line 2"),
            ("a = \"x\" y\n", "line 1"),
            ("a = [\"x\" \"y\"]\n", "line 1"),
            ("a = [1, 2]\n", "line 1"),
            ("a = \"open\n", "line 1"),
            ("a.b = 1\n", "line 1"),
            ("x\n", "line 1"),
        ] {
            let e = parse(src).unwrap_err();
            assert!(e.starts_with(line), "{src:?}: {e}");
        }
    }
}
