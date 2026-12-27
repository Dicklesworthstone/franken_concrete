//! `fconc reg binding` against the answers that `tools/twin/rules_table.py` works out from the dates alone, and against
//! days that stand in the documents.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/rules_answers.json");
const TODAY: &str = "2026-12-25";

fn binding(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["reg", "binding"]).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{args:?}: {raw}");
    Json::parse(raw.trim()).unwrap()
}

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

/// The answer about one site on one day, by what was known on another.
fn asked(site: &str, valid: &str, record: &str, more: &[&str]) -> Json {
    let args = [&["--site", site, "--valid", valid, "--record", record][..], more].concat();
    field(&binding(&args, 0), "data").clone()
}

/// The rules in it that bind for sure, or that would if more were known.
fn those<'a>(data: &'a Json, binds: &str) -> Vec<&'a str> {
    let rows = items(field(data, "rules")).iter().filter(|row| text(field(row, "binds")) == binds);
    rows.map(|row| text(field(row, "id"))).collect()
}

fn rule<'a>(data: &'a Json, id: &str) -> &'a Json {
    let found = items(field(data, "rules")).iter().find(|row| text(field(row, "id")) == id);
    found.unwrap_or_else(|| panic!("no {id} in {}", data.encode()))
}

/// What was wrong with a command that was not understood.
fn misused(args: &[&str]) -> String {
    text(field(field(&binding(args, 2), "data"), "error")).to_owned()
}

fn document(row: &Json) -> &str {
    text(field(field(row, "document"), "id"))
}

#[test]
fn it_answers_as_the_dates_alone_do() {
    let answers = Json::parse(ANSWERS).unwrap();
    let cases = items(field(&answers, "cases"));
    assert!(cases.len() >= 30, "{}", cases.len());
    let mut kinds = [0; 3];
    for case in cases {
        let Json::Obj(options) = field(case, "options") else { panic!("options expected") };
        let given = options.iter().filter(|(_, value)| value != &Json::Null);
        let more: Vec<&str> = given.flat_map(|(name, value)| [name.as_str(), text(value)]).collect();
        let word = |key| text(field(case, key));
        let data = asked(word("site"), word("valid"), word("record"), &more);
        let wanted = field(case, "answer");
        let shown =
            |row: &Json, keys: &[&str]| -> Vec<Json> { keys.iter().map(|key| field(row, key).clone()).collect() };
        let keys = ["id", "binds", "needs", "kilns", "since", "until", "stayed_from", "enforcement"];
        for (list, keys) in [
            ("rules", &keys[..]),
            ("ahead", &["day", "id", "change", "kilns"]),
            ("reports", &["for_year", "due", "moved"]),
            ("reach", &[]),
        ] {
            let mine: Vec<_> = items(field(&data, list)).iter().map(|row| shown(row, keys)).collect();
            let theirs: Vec<_> = items(field(wanted, list)).iter().map(|row| shown(row, keys)).collect();
            assert_eq!(mine, theirs, "{list} of {}", case.encode());
        }
        for (row, wanted) in items(field(&data, "reports")).iter().zip(items(field(wanted, "reports"))) {
            let mine = items(field(row, "documents")).iter().map(|fact| Json::str(document(fact))).collect();
            assert_eq!(&Json::Arr(mine), field(wanted, "documents"), "{} of {}", row.encode(), case.encode());
        }
        let said: Vec<Json> = items(field(&data, "reach")).iter().map(|row| field(row, "quote").clone()).collect();
        assert_eq!(&Json::Arr(said), field(wanted, "reach"), "{}", case.encode());
        for (row, wanted) in items(field(&data, "rules")).iter().zip(items(field(wanted, "rules"))) {
            let mine: Vec<Json> = items(field(row, "documents"))
                .iter()
                .map(|fact| Json::Arr(vec![field(fact, "known").clone(), Json::str(document(fact))]))
                .collect();
            // A rule that was asked for by name shows all its documents.
            if field(wanted, "documents") != &Json::Null {
                assert_eq!(&Json::Arr(mine), field(wanted, "documents"), "{} of {}", row.encode(), case.encode());
            }
            let way = field(row, "gives_way");
            let to = if way == &Json::Null { Json::Arr(Vec::new()) } else { field(way, "to").clone() };
            assert_eq!(&to, field(wanted, "gives_way_to"), "{} of {}", row.encode(), case.encode());
            let unsure = text(field(row, "binds")) == "Indeterminate";
            assert_eq!(field(row, "reason") != &Json::Null, unsure);
            assert_eq!(!items(field(row, "needs")).is_empty(), unsure);
            kinds
                [["Yes", "No", "Indeterminate"].iter().position(|kind| *kind == text(field(row, "binds"))).unwrap()] +=
                1;
        }
        let watched: Vec<&str> = items(field(&data, "watch")).iter().map(document).collect();
        let theirs: Vec<&str> = items(field(wanted, "watch")).iter().map(text).collect();
        assert_eq!(watched, theirs, "watch of {}", case.encode());
    }
    assert!(kinds.iter().all(|count| *count >= 10), "{kinds:?}");
}

/// EPA moved the limits of 2010 in February 2013. Who asked before that got another answer about June 2014.
#[test]
fn what_was_known_decides_about_the_same_day() {
    let old = ["--kiln-begun", "1970-05-01", "--kiln-modified", "no"];
    let before = asked("1300095", "2014-06-30", "2012-01-01", &old);
    let after = asked("1300095", "2014-06-30", "2013-02-12", &old);
    for id in ["lll-pm-2010-existing", "lll-hg-2010-existing", "lll-thc-2010", "lll-hcl-2010"] {
        assert!(those(&before, "Yes").contains(&id), "{id}");
        assert!(!those(&after, "Yes").contains(&id), "{id}");
    }
    assert!(!those(&before, "Yes").contains(&"lll-pm-1999"));
    let still = rule(&after, "lll-pm-1999");
    assert_eq!((text(field(still, "since")), text(field(still, "until"))), ("2002-06-14", "2015-09-09"));
    // The day before it was printed nobody could know it.
    let eve = asked("1300095", "2014-06-30", "2013-02-11", &old);
    assert_eq!(those(&eve, "Yes"), those(&before, "Yes"));
    let begins: Vec<&str> = items(field(&after, "ahead"))
        .iter()
        .filter(|turn| text(field(turn, "change")) == "begins" && text(field(turn, "day")) == "2015-09-09")
        .map(|turn| text(field(turn, "id")))
        .collect();
    assert_eq!(begins, ["lll-pm-2013-existing", "lll-thc-2010", "lll-hg-2010-existing", "lll-hcl-2010"]);
}

/// A court stopped MSHA's rule a year before mines like this one had to follow it. The older limit went on.
#[test]
fn a_stay_stops_the_rule_and_the_old_one_stays() {
    let told = asked("1300095", "2026-05-01", "2024-05-01", &[]);
    assert!(those(&told, "Yes").contains(&"msha-silica-2024"));
    assert!(!those(&told, "Yes").contains(&"msha-silica-1973"));
    let now = asked("1300095", TODAY, TODAY, &[]);
    assert_eq!(text(field(rule(&now, "msha-silica-2024"), "stayed_from")), "2025-04-11");
    assert_eq!(those(&now, "No"), ["msha-silica-2024"]);
    assert!(those(&now, "Yes").contains(&"msha-silica-1973"));
    // The changes that MSHA proposed to it are watched and bind nobody. By then it had said that it does not enforce
    // it.
    assert!(items(field(&now, "watch")).iter().any(|row| document(row) == "2026-23048"));
    let paused =
        |record| text(field(rule(&asked("1300095", TODAY, record, &[]), "msha-silica-2024"), "enforcement")).to_owned();
    assert_eq!((paused("2026-11-11").as_str(), paused("2026-11-12").as_str()), ("Active", "Paused"));
}

#[test]
fn a_ready_mix_plant_is_under_osha_and_a_cement_plant_under_msha() {
    let plant = asked("ready-mix", TODAY, TODAY, &[]);
    assert_eq!(those(&plant, "Yes"), ["osha-silica-2016", "hos-150-14"]);
    assert!(items(field(&plant, "reports")).is_empty());
    let cement = asked("1300095", TODAY, TODAY, &[]);
    assert!(items(field(&cement, "rules")).iter().all(|row| !text(field(row, "id")).starts_with("osha")));
}

/// EPA moved the day for the report on 2025 twice, and only for that year.
#[test]
fn the_report_on_2025_is_due_when_the_last_rule_said() {
    let due = |record| {
        let data = asked("1300095", "2026-05-01", record, &[]);
        text(field(&items(field(&data, "reports"))[0], "due")).to_owned()
    };
    assert_eq!(due("2026-02-26"), "2026-03-31");
    assert_eq!(due("2026-02-27"), "2026-10-30");
    assert_eq!(due("2026-10-13"), "2026-10-30");
    assert_eq!(due("2026-10-14"), "2027-03-10");
    let next = asked("1300095", TODAY, TODAY, &[]);
    assert_eq!(text(field(&items(field(&next, "reports"))[1], "due")), "2027-03-31");
}

/// March 31 of 2012 was a Saturday. Until November 2011 nothing said that this gives two more days.
#[test]
fn a_report_that_is_due_on_a_weekend_can_wait_until_monday() {
    let due = |valid, record| {
        let data = asked("1300095", valid, record, &[]);
        let row = items(field(&data, "reports"))[0].clone();
        (text(field(&row, "due")).to_owned(), items(field(&row, "documents")).len())
    };
    assert_eq!(due("2012-01-15", "2011-11-28"), ("2012-03-31".to_owned(), 1));
    assert_eq!(due("2012-01-15", "2011-11-29"), ("2012-04-02".to_owned(), 2));
    assert_eq!(due("2013-01-15", "2013-01-15"), ("2013-04-01".to_owned(), 2));
    assert_eq!(due("2017-01-15", "2017-01-15"), ("2017-03-31".to_owned(), 1));
}

/// Two parts of the Code limit the dust of a kiln built in 1980. Until 2010 the one on hazardous air pollutants freed
/// it from the other, then the stronger counted, and since 2015 the weaker holds until the stronger is met.
#[test]
fn of_two_limits_on_dust_one_counts() {
    let kiln = ["--kiln-begun", "1980-01-01", "--kiln-modified", "no"];
    let dust = |on: &str| -> Vec<String> {
        let data = asked("1300095", on, on, &kiln);
        let rows = items(field(&data, "rules")).iter().filter(|row| text(field(row, "id")).contains("-pm-"));
        rows.map(|row| format!("{} {}", text(field(row, "id")), text(field(row, "binds")))).collect()
    };
    assert_eq!(dust("1999-01-01"), ["nsps-pm-1971 Yes"]);
    assert_eq!(dust("2005-01-01"), ["lll-pm-1999 Yes"]);
    assert_eq!(dust("2012-01-01"), ["lll-pm-1999 Yes", "nsps-pm-1971 Yes"]);
    assert_eq!(dust("2016-01-01"), ["lll-pm-2013-existing Yes", "nsps-pm-1971 Indeterminate"]);
    let data = asked("1300095", "2016-01-01", "2016-01-01", &kiln);
    let weaker = rule(&data, "nsps-pm-1971");
    assert_eq!(document(field(weaker, "gives_way")), "2015-16811");
    assert!(text(&items(field(weaker, "needs"))[0]).contains("meets lll-pm-2013-existing, the stronger limit"));
    // Asked for by name, a rule that has given way says to which.
    let freed = asked("1300095", "2005-01-01", "2005-01-01", &[&kiln[..], &["--rule", "nsps-pm-1971"]].concat());
    let freed = rule(&freed, "nsps-pm-1971");
    assert_eq!(text(field(freed, "binds")), "No");
    assert_eq!(field(field(freed, "gives_way"), "to").encode(), "[\"lll-pm-1999\"]");
}

/// A change to an old kiln that raises what it gives off puts it under the limits for new ones.
#[test]
fn a_modified_kiln_is_under_the_standard_for_new_ones() {
    let of = |more: &[&str]| asked("1300095", TODAY, TODAY, &[&["--kiln-begun", "1980-01-01"][..], more].concat());
    let ids = ["nsps-pm-modified", "nsps-nox-2010", "nsps-so2-2010"];
    let (untold, never, late, early) = (
        of(&[]),
        of(&["--kiln-modified", "no"]),
        of(&["--kiln-modified", "2012-05-01"]),
        of(&["--kiln-modified", "1995-05-01"]),
    );
    for id in ids {
        assert!(those(&untold, "Indeterminate").contains(&id), "{id}");
        assert!(those(&late, "Yes").contains(&id), "{id}");
        for data in [&never, &early] {
            assert!(items(field(data, "rules")).iter().all(|row| text(field(row, "id")) != id), "{id}");
        }
    }
    // Before it was modified the kiln was not under them.
    assert_eq!(text(field(rule(&late, "nsps-nox-2010"), "since")), "2012-05-01");
}

/// Kilns begun by 1971 and those begun after June 2008 were freed of the same limit in 2010, those between them in 2013.
#[test]
fn kilns_can_lie_in_two_spans_of_days() {
    let of = ["--burns-waste", "hazardous", "--kiln-modified", "2009-10-30"];
    let data = asked("1300095", "2010-02-02", "2026-11-12", &of);
    let ends: Vec<&Json> = items(field(&data, "ahead"))
        .iter()
        .filter(|turn| text(field(turn, "id")) == "nsps-pm-1971" && text(field(turn, "change")) == "ends")
        .collect();
    let days: Vec<&str> = ends.iter().map(|turn| text(field(turn, "day"))).collect();
    assert_eq!(days, ["2010-11-08", "2013-02-12"], "{}", field(&data, "ahead").encode());
    let spans = |turn: &Json| {
        let end = |span: &Json, key| {
            if field(span, key) == &Json::Null { "open".to_owned() } else { text(field(span, key)).to_owned() }
        };
        items(field(turn, "kilns")).iter().map(|span| (end(span, "begun_after"), end(span, "begun_upto"))).collect()
    };
    let pair = |after: &str, upto: &str| (after.to_owned(), upto.to_owned());
    let (first, second): (Vec<_>, Vec<_>) = (spans(ends[0]), spans(ends[1]));
    assert_eq!(first, [pair("open", "1971-08-17"), pair("2008-06-16", "open")]);
    assert_eq!(second, [pair("1971-08-17", "2008-06-16")]);
}

/// Kilns that burn waste leave the limits for cement kilns, but not all at once: those that burn hazardous waste from
/// the start, others when the rule for burning solid waste holds them. For old kilns that hung on a plan of their state
/// until EPA's own plan took effect on January 10, 2025.
#[test]
fn a_kiln_that_burns_waste_is_under_other_limits() {
    let limits = |on: &str, waste: &str| {
        let data =
            asked("1300095", on, on, &["--kiln-begun", "1980-01-01", "--burns-waste", waste, "--kiln-modified", "no"]);
        let count = |binds| those(&data, binds).iter().filter(|id| id.starts_with("lll")).count();
        (count("Yes"), count("Indeterminate"))
    };
    for on in ["2005-01-01", "2012-01-01", "2016-01-01", TODAY] {
        assert_eq!(limits(on, "hazardous"), (0, 0), "{on}");
    }
    assert_eq!(limits("2012-01-01", "other"), limits("2012-01-01", "no"));
    assert_eq!((limits("2016-01-01", "other"), limits("2016-01-01", "no")), ((0, 5), (5, 0)));
    assert_eq!((limits("2025-01-09", "other"), limits("2025-01-10", "other")), ((0, 5), (0, 0)));
}

/// Hazardous waste takes a kiln out of one dust limit and leaves it under the other. Where nobody told what the kiln
/// burns both have to be shown, not neither.
#[test]
fn no_dust_limit_vanishes_where_the_waste_is_not_told() {
    let answers = Json::parse(ANSWERS).unwrap();
    let cases = items(field(&answers, "cases")).iter().map(|case| text(field(case, "site")));
    let mut found = 0;
    for site in cases.filter(|site| *site != "ready-mix").collect::<std::collections::BTreeSet<_>>() {
        let dust = |more: &[&str]| -> Vec<String> {
            let kiln = [&["--kiln-begun", "1980-01-01", "--kiln-modified", "no"], more].concat();
            let data = asked(site, "2005-01-01", "2005-01-01", &kiln);
            let rows = items(field(&data, "rules")).iter().filter(|row| text(field(row, "id")).contains("-pm-"));
            rows.map(|row| format!("{} {}", text(field(row, "id")), text(field(row, "binds")))).collect()
        };
        let data = asked(site, "2005-01-01", "2005-01-01", &[]);
        if field(field(&data, "site"), "waste").encode() != "[\"CAAMACTEEE\"]" {
            continue;
        }
        found += 1;
        assert_eq!(dust(&["--burns-waste", "no"]), ["lll-pm-1999 Yes"], "{site}");
        assert_eq!(dust(&["--burns-waste", "hazardous"]), ["nsps-pm-1971 Indeterminate"], "{site}");
        assert_eq!(dust(&[]), ["lll-pm-1999 Indeterminate", "nsps-pm-1971 Indeterminate"], "{site}");
    }
    assert!(found > 0);
}

/// A plant that EPA lists under a rule for burning waste has to be asked which, once that can matter.
#[test]
fn epas_record_of_waste_is_asked_about() {
    let answers = Json::parse(ANSWERS).unwrap();
    let cases = items(field(&answers, "cases")).iter().map(|case| text(field(case, "site")));
    let sites: std::collections::BTreeSet<&str> = cases.filter(|site| *site != "ready-mix").collect();
    let mut asked_about = 0;
    for site in sites {
        let data = asked(site, TODAY, TODAY, &["--kiln-begun", "1980-01-01"]);
        let listed = !items(field(field(&data, "site"), "waste")).is_empty();
        let row = rule(&data, "lll-df-1999");
        let needs = items(field(row, "needs")).iter().any(|need| text(need).contains("--burns-waste"));
        assert_eq!(needs, listed, "{site}");
        asked_about += i32::from(needs);
    }
    assert!(asked_about >= 2);
}

/// One rule with all its documents, also where it binds nobody any more.
#[test]
fn one_rule_shows_every_document_on_it() {
    let data = asked("1300095", TODAY, TODAY, &["--rule", "lll-pm-1999"]);
    let row = rule(&data, "lll-pm-1999");
    assert_eq!(items(field(&data, "rules")).len(), 1);
    assert_eq!(text(field(row, "binds")), "No");
    let all = items(field(row, "documents"));
    assert!(all.len() > 3, "{}", row.encode());
    assert!(all.windows(2).all(|pair| text(field(&pair[0], "known")) <= text(field(&pair[1], "known"))));
    for fact in all {
        let document = field(fact, "document");
        assert!(text(field(document, "url")).starts_with("https://www."), "{}", document.encode());
        assert_eq!(text(field(document, "sha256")).len(), 64);
        assert!(text(field(fact, "quote")).len() >= 20);
    }
    // Asked with less known, it shows less.
    let early = asked("1300095", "2003-01-01", "2003-01-01", &["--rule", "lll-pm-1999"]);
    assert!(items(field(rule(&early, "lll-pm-1999"), "documents")).len() < all.len());
}

#[test]
fn it_needs_both_days() {
    for args in [
        &["--site", "1300095"][..],
        &["--site", "1300095", "--valid", TODAY],
        &["--site", "1300095", "--record", TODAY],
    ] {
        let refusal = field(&binding(args, 2), "refusal").clone();
        assert_eq!(text(field(&refusal, "code")), "FCONC-REF-126", "{args:?}");
        assert!(text(field(&refusal, "what")).contains("--record"));
    }
}

#[test]
fn it_says_what_is_wrong_with_a_question() {
    let site = ["--site", "1300095"];
    let on = |valid, record| [&site[..], &["--valid", valid, "--record", record]].concat();
    let with = |more: &[&'static str]| [&on(TODAY, TODAY)[..], more].concat();
    for (args, wanted) in [
        (on("2026-02-30", TODAY), "--valid \"2026-02-30\" is no day"),
        (on(TODAY, "yesterday"), "--record \"yesterday\" is no day"),
        (on("1997-06-30", TODAY), "before 1997-07-01"),
        (on(TODAY, "1997-06-30"), "before 1997-07-01"),
        (on(TODAY, "2026-12-26"), "is after 2026-12-25"),
        (with(&["--kiln-begun", "1978"]), "--kiln-begun \"1978\" is no day"),
        (with(&["--kiln-begun", "2027-01-01"]), "nobody had begun a kiln"),
        (with(&["--burns-waste", "yes"]), "hazardous, other or no"),
        (with(&["--kiln-modified", "yes"]), "no day and not no"),
        (with(&["--kiln-modified", "2027-01-01"]), "must lie between"),
        (with(&["--kiln-begun", "1980-01-01", "--kiln-modified", "1979-12-31"]), "must lie between"),
        (with(&["--rule", "osha-silica-2016"]), "No rule for this site"),
        ([&on(TODAY, "2010-09-08")[..], &["--rule", "nsps-nox-2010"]].concat(), "is of 2010-09-09"),
        (vec!["--site", "13000", "--valid", TODAY, "--record", TODAY], "No cement plant has MSHA id"),
        (vec!["--valid", TODAY, "--record", TODAY], "--site"),
        (
            vec!["--site", "ready-mix", "--valid", TODAY, "--record", TODAY, "--kiln-begun", "1970-01-01"],
            "about a kiln",
        ),
        (vec!["--site", "ready-mix", "--valid", TODAY, "--record", TODAY, "--burns-waste", "no"], "about a kiln"),
    ] {
        let said = misused(&args);
        assert!(said.contains(wanted), "{args:?}: {said}");
    }
    // A day still to come may be asked about.
    let later = asked("1300095", "2030-01-01", TODAY, &[]);
    assert!(items(field(&later, "ahead")).is_empty());
}
