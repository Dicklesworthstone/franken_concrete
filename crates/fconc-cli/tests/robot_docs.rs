//! What a program or a person sees who has only `fconc robot-docs`: a guide that one read can hold, the whole of one
//! command, the list of a group, `--help` that runs nothing, and an answer to a slip of the hand.
use fconc_core::gaterec::json::Json;
use fconc_wire::output::{schema_json, verb_json};
use fconc_wire::verbs::ALL;
use std::collections::BTreeSet;
use std::process::{Command, Stdio};

/// The most that one read may take (plan §29.6).
const ONE_READ: usize = 32_768;

fn fconc(args: &[&str], exit: i32) -> (Json, usize) {
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).stdin(Stdio::null()).output().expect("fconc starts");
    let text = String::from_utf8(output.stdout).expect("UTF-8");
    assert_eq!(output.status.code(), Some(exit), "{args:?}: {text}");
    (Json::parse(text.trim()).expect("an envelope"), text.len())
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, name| value.get(name).unwrap_or_else(|| panic!("no {name} in {}", value.encode())))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("a list, not {}", value.encode()) };
    items
}

fn text(value: &Json) -> &str {
    let Json::Str(text) = value else { panic!("words, not {}", value.encode()) };
    text
}

fn docs(name: &str) -> (Json, usize) {
    fconc(&[&["robot-docs"], name.split(' ').collect::<Vec<_>>().as_slice()].concat(), 0)
}

/// The words that the answer's next action adds to `fconc`.
fn next(answer: &Json) -> String {
    let [action] = items(at(answer, &["next_actions"])) else { panic!("one next action") };
    let argv = items(at(action, &["argv"])).iter().map(text);
    std::iter::once(text(at(action, &["verb"]))).chain(argv).collect::<Vec<_>>().join(" ")
}

/// The options for the file whose fields a command's help tells one by one.
const DESCRIBED: [&str; 5] = ["--input", "--artifact", "--billing", "--costs", "--facts"];

#[test]
fn one_read_holds_the_guide_and_it_names_every_command() {
    let (guide, length) = fconc(&["robot-docs"], 0);
    assert!(length <= ONE_READ, "the guide has {length} bytes");
    assert_eq!(at(&guide, &["data"]), at(&fconc(&["robot-docs", "guide"], 0).0, &["data"]));
    assert_eq!(at(&guide, &["data"]), at(&fconc(&["--help"], 0).0, &["data"]));
    let listed: Vec<(&str, &str)> = items(at(&guide, &["data", "registry", "verbs"]))
        .iter()
        .map(|verb| (text(at(verb, &["name"])), text(at(verb, &["summary"]))))
        .collect();
    let registered: Vec<_> = ALL.iter().map(|verb| (verb.spec().name, verb.spec().summary)).collect();
    assert_eq!(listed, registered);
    let ways = at(&guide, &["data", "how_to_read_on"]).encode();
    for way in ["robot-docs COMMAND", "robot-docs GROUP", "--help", "robot-docs schema ID", "refusal explain CODE"] {
        assert!(ways.contains(way), "{way}: {ways}");
    }
}

#[test]
fn one_read_holds_everything_about_each_command() {
    let (mut noted, mut longest) = (BTreeSet::new(), (0, ""));
    for verb in ALL {
        let spec = verb.spec();
        let (answer, length) = docs(spec.name);
        longest = longest.max((length, spec.name));
        let data = at(&answer, &["data"]);
        // The registry's row as it is, but with every refusal explained.
        let Json::Obj(row) = verb_json(*verb) else { panic!("a row") };
        for (name, value) in &row {
            if name != "refusals" {
                assert_eq!(data.get(name), Some(value), "{} {name}", spec.name);
            }
        }
        let refusals = items(at(data, &["refusals"]));
        assert_eq!(refusals.len(), spec.refusals.len(), "{}", spec.name);
        for (refusal, number) in refusals.iter().zip(spec.refusals) {
            assert_eq!(text(at(refusal, &["code"])), format!("FCONC-REF-{number:03}"));
            assert!(!text(at(refusal, &["meaning"])).is_empty(), "{} {number}", spec.name);
        }
        // The fields are the schema's; a command without a file has no input beside its arguments.
        let schema = |id: &str| schema_json(id).expect("a schema").get("fields").cloned().expect("fields");
        assert_eq!(data.get("output").and_then(|output| output.get("fields")), Some(&schema(spec.output_schema)));
        let takes_file = spec.arguments.iter().any(|argument| {
            let option = argument.strip_suffix(" PATH").or(argument.split_once(" PATH ").map(|(option, _)| option));
            option.is_some_and(|option| option == "--certificate" || DESCRIBED.contains(&option))
        });
        let input = at(data, &["input"]);
        if takes_file {
            assert_eq!(input.get("fields"), Some(&schema(spec.input_schema)), "{}", spec.name);
        } else {
            assert_eq!(input.get("fields"), None, "{}", spec.name);
        }
        let Json::Obj(notes) = at(data, &["notes"]) else { panic!("notes") };
        for (topic, lines) in notes {
            assert!(!items(lines).is_empty(), "{topic}");
            noted.insert(topic.clone());
        }
    }
    assert!(longest.0 <= ONE_READ, "{longest:?}");
    // No notes got lost on their way out of the guide.
    assert_eq!(noted.len(), 26, "{noted:?}");
    let season = docs("quality season").0.encode();
    assert!(season.contains("a missing middle report blocks its windows"), "{season}");
}

#[test]
fn the_groups_hold_every_command_of_two_words_once() {
    let groups: BTreeSet<&str> =
        ALL.iter().filter_map(|verb| verb.spec().name.split_once(' ')).map(|(group, _)| group).collect();
    let mut listed = Vec::new();
    for group in &groups {
        // `replay` is a command itself, and its help is the command's.
        if ALL.iter().any(|verb| verb.spec().name == *group) {
            continue;
        }
        let (answer, length) = docs(group);
        assert!(length <= ONE_READ, "{group}: {length}");
        assert_eq!(at(&answer, &["data", "group"]), &Json::str(group));
        for command in items(at(&answer, &["data", "commands"])) {
            let name = text(at(command, &["name"]));
            assert!(name.starts_with(&format!("{group} ")), "{name}");
            assert!(text(at(command, &["example"])).starts_with(&format!("fconc {name}")), "{name}");
            listed.push(name.to_owned());
        }
    }
    let registered: BTreeSet<_> = ALL.iter().map(|verb| verb.spec().name).filter(|name| name.contains(' ')).collect();
    assert_eq!(listed.len(), registered.len());
    assert_eq!(listed.iter().map(String::as_str).collect::<BTreeSet<_>>(), registered);
}

#[test]
fn help_after_a_command_answers_the_same_and_runs_nothing() {
    for (line, about) in [
        ("twin pour --help", "twin pour"),
        ("twin pour -h", "twin pour"),
        ("twin pour --thickness-ft 6 --help", "twin pour"),
        ("--json twin pour --help --world Sim", "twin pour"),
        ("help twin pour", "twin pour"),
        ("twin --help", "twin"),
        ("--help gym", "gym"),
        ("refusal explain 131 --help", "refusal explain"),
        ("certify --help", "certify"),
        // It would read stdin, or write a file.
        ("gym env --help", "gym env"),
        ("ledger restore --from no-such-file --store no-such-folder --help", "ledger restore"),
    ] {
        let (answer, _) = fconc(&line.split(' ').collect::<Vec<_>>(), 0);
        assert_eq!(at(&answer, &["verb"]), &Json::str("robot-docs"), "{line}");
        assert_eq!(at(&answer, &["data"]), at(&docs(about).0, &["data"]), "{line}");
    }
    assert!(!std::path::Path::new("no-such-folder").exists());
}

#[test]
fn a_slip_of_the_hand_is_answered_with_what_was_meant() {
    for (line, said, then) in [
        // Commands: two letters swapped, one too few, a hyphen, another group, no group, only a group, and nonsense.
        ("twin puor", "Did you mean twin pour?", "robot-docs twin pour"),
        ("twin pou --thickness-ft 6", "Did you mean twin pour?", "robot-docs twin pour"),
        ("twin-pour", "Did you mean twin pour?", "robot-docs twin pour"),
        ("twin fleet", "Did you mean gym fleet?", "robot-docs gym fleet"),
        ("pour", "Did you mean twin pour?", "robot-docs twin pour"),
        ("gym", "\"gym\" is a group of commands: gym play, gym loads, gym compare,", "robot-docs gym"),
        ("gym nothing", "The group has: gym play, gym loads, gym compare,", "robot-docs gym"),
        ("nothing at all", "Unknown command \"nothing at\"; fconc robot-docs guide lists", "robot-docs guide"),
        // Options: one letter wrong, the unit left out, an underscore, none at all like it, and none taken.
        ("quality fcr --fc-pso 4000", "Did you mean --fc-psi?", "robot-docs quality fcr"),
        ("quality fcr --fc 4000", "Did you mean --fc-psi?", "robot-docs quality fcr"),
        ("quality fcr --fc_psi 4000", "Did you mean --fc-psi?", "robot-docs quality fcr"),
        ("quality fcr --moon 1", "Unknown option --moon. This command takes --fc-psi,", "robot-docs quality fcr"),
        ("forecast lanes --all", "Unknown option --all. This command takes no options.", "robot-docs forecast lanes"),
        ("quality fcr --fc-psi 4000", "Missing required option --sd-psi", "robot-docs quality fcr"),
        ("robot-docs twin puor", "Did you mean twin pour?", "robot-docs twin pour"),
        // A word too many, or one too few.
        ("--moon", "\"--moon\" stands where a command belongs", "robot-docs guide"),
        (
            "robot-docs twin pour and so on",
            "robot-docs twin pour takes nothing after it; leave out \"and so on\"",
            "robot-docs twin pour",
        ),
        ("robot-docs guide again", "robot-docs guide takes nothing after it; leave out \"again\"", "robot-docs guide"),
        ("robot-docs schema", "robot-docs schema requires an ID", "robot-docs guide"),
        ("robot-docs file", "robot-docs file requires the PATH", "robot-docs guide"),
        ("refusal explain 131 132", "got \"131 132\"", "robot-docs refusal explain"),
    ] {
        let (answer, _) = fconc(&line.split(' ').collect::<Vec<_>>(), 2);
        let error = text(at(&answer, &["data", "error"]));
        assert!(error.contains(said), "{line}: {error}");
        assert_eq!(next(&answer), then, "{line}");
    }
    // Two words in quotes come as one. For the help that is no matter, and a command says what to do.
    let (quoted, _) = fconc(&["robot-docs", "twin pour"], 0);
    assert_eq!(at(&quoted, &["data"]), at(&docs("twin pour").0, &["data"]));
    let (quoted, _) = fconc(&["twin pour", "--thickness-ft", "6"], 2);
    assert!(text(at(&quoted, &["data", "error"])).contains("Leave them out: fconc twin pour"));
    assert_eq!(next(&quoted), "robot-docs twin pour");
    // A refusal still points to its own explanation.
    let (refused, _) = fconc(&["quality", "fcr", "--fc-psi", "4e3", "--sd-psi", "512", "--tests", "30"], 3);
    assert_eq!(next(&refused), "refusal explain FCONC-REF-175");
}

/// Every field name in a file but those that the file's author makes up: the elements and substances of `ledger audit`.
fn field_names(value: &Json, names: &mut BTreeSet<String>) {
    match value {
        Json::Obj(fields) => {
            for (name, inner) in fields {
                names.insert(name.clone());
                if !["atoms", "stoichiometry", "origins"].contains(&name.as_str()) {
                    field_names(inner, names);
                }
            }
        }
        Json::Arr(rows) => rows.iter().for_each(|row| field_names(row, names)),
        _ => {}
    }
}

/// Whether the text has the name as a word of its own.
fn says(told: &str, name: &str) -> bool {
    let edge = |byte: Option<&u8>| byte.is_none_or(|byte| !(byte.is_ascii_alphanumeric() || *byte == b'_'));
    told.match_indices(name).any(|(at, _)| {
        edge(at.checked_sub(1).and_then(|before| told.as_bytes().get(before)))
            && edge(told.as_bytes().get(at + name.len()))
    })
}

/// The files that a command's examples give to one of the `DESCRIBED` options, with the command. `certify` runs another
/// command, whose help tells about its file.
fn example_inputs() -> Vec<(&'static str, &'static str)> {
    let mut found = Vec::new();
    for spec in ALL.iter().map(|verb| verb.spec()).filter(|spec| spec.name != "certify") {
        for example in spec.examples {
            let words: Vec<&str> = example.split_whitespace().collect();
            for pair in words.windows(2) {
                if DESCRIBED.contains(&pair[0]) && example.starts_with(&format!("fconc {} ", spec.name)) {
                    found.push((spec.name, pair[1]));
                }
            }
        }
    }
    found
}

#[test]
fn the_program_alone_shows_the_input_files_of_its_examples() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    let inputs = example_inputs();
    assert!(inputs.len() > 50, "{}", inputs.len());
    for (command, path) in &inputs {
        let (help, _) = docs(command);
        let (answer, _) = fconc(&["robot-docs", "file", path], 0);
        let text = text(at(&answer, &["data", "text"]));
        assert_eq!(text, std::fs::read_to_string(format!("{root}{path}")).expect("the example's file"), "{path}");
        assert!(items(at(&answer, &["data", "commands"])).contains(&Json::str(command)), "{path}");
        let files = items(at(&help, &["data", "example_files"]));
        assert!(files.iter().any(|file| file.get("path") == Some(&Json::str(path))), "{command} {path}");
        // Whoever writes such a file finds each of its fields, at any depth, in the command's help.
        let mut names = BTreeSet::new();
        field_names(&Json::parse(text).expect("JSON"), &mut names);
        let told = at(&help, &["data"]).encode();
        for name in &names {
            assert!(says(&told, name), "{command}: {name} of {path}");
        }
    }
    // Each command has at least one example that a single read can hold.
    let commands: BTreeSet<_> = inputs.iter().map(|(command, _)| *command).collect();
    for command in commands {
        let short = inputs
            .iter()
            .filter(|(name, _)| *name == command)
            .any(|(_, path)| fconc(&["robot-docs", "file", path], 0).1 <= ONE_READ);
        assert!(short, "{command}");
    }
    let (wrong, _) = fconc(&["robot-docs", "file", "README.md"], 2);
    assert!(text(at(&wrong, &["data", "error"])).contains("is no example's input file"));
}

#[test]
fn a_format_that_only_an_input_file_names_leads_to_its_command() {
    let (answer, _) = fconc(&["robot-docs", "schema", "fconc.dispatch.routes.v1"], 2);
    let error = text(at(&answer, &["data", "error"]));
    assert!(error.contains("robot-docs dispatch plan"), "{error}");
    let (answer, _) = fconc(&["robot-docs", "schema", "FMT-NOTHING-1"], 2);
    assert!(text(at(&answer, &["data", "error"])).contains("each command's help names its schemas"));
}

#[test]
fn no_refusal_sends_the_user_to_a_command_that_is_not_there() {
    let known = |command: &str| {
        let words: Vec<&str> = command.split_whitespace().skip(1).collect();
        ALL.iter().any(|verb| words.starts_with(&verb.spec().name.split_whitespace().collect::<Vec<_>>()))
    };
    let (answer, _) = fconc(&["robot-docs", "refusals"], 0);
    let (mut fixes, mut without) = (0, 0);
    for refusal in items(at(&answer, &["data", "active"])) {
        match at(refusal, &["fix_cmd_template"]) {
            Json::Null => without += 1,
            fix => {
                assert!(known(text(fix)), "{}", text(fix));
                fixes += 1;
            }
        }
    }
    assert!(fixes >= 12 && without > 300, "{fixes} {without}");
    // Whoever is refused by a command of this program is told what to do, and no hint names a command that is missing.
    let raised: BTreeSet<String> =
        ALL.iter().flat_map(|verb| verb.spec().refusals).map(|number| format!("FCONC-REF-{number:03}")).collect();
    for refusal in items(at(&answer, &["data", "active"])) {
        let (code, hint) = (text(at(refusal, &["code"])), at(refusal, &["fix_hint"]));
        if let Json::Str(hint) = hint {
            for command in hint.split('`').skip(1).step_by(2).filter(|quoted| quoted.starts_with("fconc ")) {
                assert!(known(command), "{code}: {command}");
            }
        }
        let silent = hint == &Json::Null && at(refusal, &["fix_cmd_template"]) == &Json::Null;
        assert!(!silent || !raised.contains(code), "{code} says nothing on how to mend it");
    }
    // 233 names `determination record`, a command of the plan that is not built.
    let (answer, _) = fconc(&["refusal", "explain", "233"], 0);
    assert_eq!(at(&answer, &["data", "fix_cmd_template"]), &Json::Null);
    // 22 tests have no factor, and the answer says which number does.
    let (refused, _) = fconc(&["quality", "fcr", "--fc-psi", "4000", "--sd-psi", "480", "--tests", "22"], 3);
    assert_eq!(text(at(&refused, &["refusal", "code"])), "FCONC-REF-115");
    assert!(text(at(&refused, &["refusal", "fix_hint"])).ends_with("so 18 tests count as 15"));
}

#[test]
fn a_percent_in_place_of_a_fraction_is_not_taken() {
    let batch = |aggregates: &str, exit: i32| {
        let line = "batch water --cementitious-kg 400 --metered-kg 160 --ice-kg 0 --admixture-water-kg 0 \
                    --wash-water-kg 0 --wash-solids-kg 0 --uptake immediate --aggregates";
        let mut words: Vec<&str> = line.split_whitespace().collect();
        words.push(aggregates);
        fconc(&words, exit).0
    };
    batch("1000:0.04:0.02", 0);
    batch("1000:1:0.02", 0);
    for wrong in ["1000:4:0.02", "1000:0.04:2"] {
        let answer = batch(wrong, 2);
        assert!(text(at(&answer, &["data", "error"])).contains("0.04 for 4%"), "{wrong}");
    }
    let clinker = |cao: &str, exit: i32| {
        let line = "kiln clinker --route h3 --cao-residual-pct 0 --cao-noncarbonate-pct 0 --mgo-pct 1.5 \
                    --mgo-residual-pct 0 --mgo-noncarbonate-pct 0 --cao-pct";
        let mut words: Vec<&str> = line.split_whitespace().collect();
        words.push(cao);
        fconc(&words, exit).0
    };
    clinker("65.5", 0);
    assert!(text(at(&clinker("0.655", 2), &["data", "error"])).contains("65.5, not 0.655"));
    // The same for the fractions in a file.
    let mix = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/mix/absolute_volume.json"))
        .expect("the example");
    let from = mix.find("\"moisture\"").expect("a moisture");
    let to = from + mix[from..].find(['\n', ',', '}']).expect("its end");
    let path = format!("{}/percent.json", env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(&path, format!("{}\"moisture\": \"4\"{}", &mix[..from], &mix[to..])).expect("written");
    let (answer, _) = fconc(&["mix", "solve", "--input", &path], 2);
    assert!(text(at(&answer, &["data", "error"])).contains("0.05 for 5%"));
}

#[test]
fn a_late_load_is_told_by_how_much() {
    let load = |rest: &str, exit: i32| {
        let line = format!(
            "load check --source purchaser --edition C94-24 --valid-until-us 86400000000 --limit-min 90 --limit-revs 300 {rest}"
        );
        fconc(&line.split_whitespace().collect::<Vec<_>>(), exit).0
    };
    let what = |answer: &Json| text(at(answer, &["refusal", "what"])).to_owned();
    // 73 minutes after the water met the cement and 20 more to unload are 93 of 90.
    let late = load("--stage discharge --at-us 5580000000 --at-revs 190", 3);
    assert!(what(&late).contains("93.0 minutes, 3.0 more than the 90 allowed"), "{}", what(&late));
    assert!(!what(&late).contains("turns"), "{}", what(&late));
    let foretold = "--stage release --at-us 4380000000 --at-revs 190 --latency-us 0 --to-discharge-us 1200000000 \
                    --latency-revs 0 --to-discharge-revs 130";
    let both = what(&load(foretold, 3));
    assert!(both.contains("93.0 minutes, 3.0 more") && both.contains("320 drum turns, 20 more than the 300"), "{both}");
    // One microsecond over is no zero.
    let hair = load("--stage discharge --at-us 5400000001 --at-revs 190", 3);
    assert!(what(&hair).contains("90.1 minutes, 0.1 more"), "{}", what(&hair));
    load("--stage discharge --at-us 5400000000 --at-revs 300", 0);
}
