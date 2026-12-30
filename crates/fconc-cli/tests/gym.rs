//! `fconc gym`: a day played, two dispatchers compared, and a program outside the process that dispatches a day.

use fconc_core::gaterec::json::Json;
use fconc_world::alarm::{Alarm, START};
use fconc_world::ceiling::{TWELFTHS, bad_luck, ceiling};
use fconc_world::day::{Day, Sizes};
use fconc_world::ground::Ground;
use fconc_world::load::{Setting, loads};
use fconc_world::play::{Action, Game};
use fconc_world::policy::{Nearest, Slow, play};
use fconc_world::score::score;
use fconc_world::think::Pace;
use std::io::Write;
use std::process::{Command, Stdio};

const FCONC: &str = env!("CARGO_BIN_EXE_fconc");

fn envelope(raw: &str) -> Json {
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    Json::parse(raw.trim()).unwrap()
}

fn run(args: &[&str], expected: i32) -> (String, Json) {
    let output = Command::new(FCONC).arg("gym").args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{raw}");
    let value = envelope(&raw);
    (raw, value)
}

/// Sends `lines` to `gym env` at once: its replies, and the envelope that ends them.
fn talk(lines: &[&str]) -> (Vec<Json>, Json) {
    talk_with(&[], lines)
}

fn talk_with(options: &[&str], lines: &[&str]) -> (Vec<Json>, Json) {
    let mut child = Command::new(FCONC)
        .args(["gym", "env"])
        .args(options)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input = lines.join("\n") + "\n";
    // The replies are read meanwhile, or a long talk would fill both pipes.
    let mut pipe = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || pipe.write_all(input.as_bytes()).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    let raw = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(0), "{raw}");
    let (replies, last) = raw.trim().rsplit_once('\n').unwrap();
    (replies.lines().map(|line| Json::parse(line).unwrap()).collect(), envelope(last))
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} in {}", value.encode())))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected: {}", value.encode()) };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected: {}", value.encode()) };
    value
}

fn whole(value: &Json) -> i64 {
    text(value).parse().unwrap()
}

#[test]
fn a_played_day_is_the_log_and_money_of_the_engine() {
    let (_, answer) = run(&["play", "--seed", "10000", "--dispatcher", "nearest"], 0);
    let game = play(Day::new(10_000), &mut Nearest).unwrap();
    let cell = |cell: &Json| if *cell == Json::Null { "-".to_owned() } else { text(cell).to_owned() };
    let shown: Vec<String> = items(at(&answer, &["data", "log"]))
        .iter()
        .map(|row| items(row).iter().map(cell).collect::<Vec<_>>().join(" "))
        .collect();
    let played: Vec<String> = game.log().iter().map(ToString::to_string).collect();
    assert!(played.len() > 500, "a day has about 100 loads");
    assert_eq!(shown, played);
    let total = whole(at(&answer, &["data", "money", "total"]));
    assert_eq!(total, score(game.day(), game.log()).total());
    let [most, luck] = ["ceiling", "bad_luck"].map(|key| whole(at(&answer, &["data", key])));
    let engine = [ceiling(game.day()), bad_luck(game.day(), game.log())];
    assert!((0..TWELFTHS).contains(&(TWELFTHS * most - engine[0])), "rounded up");
    assert!((0..TWELFTHS).contains(&(engine[1] - TWELFTHS * luck)), "rounded down");
    assert!(total + luck < most);
}

#[test]
fn the_concrete_of_a_day_is_the_engines_and_says_what_is_unknown() {
    let args = ["loads", "--seed", "3", "--dispatcher", "nearest", "--air-f", "-5", "--concrete-f", "60"];
    let (raw, answer) = run(&args, 0);
    assert_eq!(run(&args, 0).0, raw);
    let game = play(Day::new(3), &mut Nearest).unwrap();
    let setting = Setting { air: [Some(-5_000); 24], concrete: Some(60), ..Setting::default() };
    let engine = loads(game.day(), game.log(), &setting);
    let shown = items(at(&answer, &["data", "loads"]));
    assert_eq!(shown.len(), engine.len());
    let cell = |cell: &Json| match cell {
        Json::Null => "-".to_owned(),
        Json::Str(value) => value.clone(),
        other => format!("?{}", text(at(other, &["unknown"]))),
    };
    for (load, expected) in shown.iter().zip(&engine) {
        let mut lines = vec![["order", "load", "volume"].map(|key| text(at(load, &[key]))).join(" ")];
        lines[0] = format!("load {}", lines[0]);
        for weight in items(at(load, &["weighed"])) {
            lines[0] += &format!(" {}", text(weight));
        }
        for reading in items(at(load, &["readings"])) {
            lines.push(items(reading).iter().map(cell).collect::<Vec<_>>().join(" "));
        }
        let engine = expected.to_string();
        for (line, engine) in lines.iter().zip(engine.lines()) {
            assert!(engine.starts_with(line), "{line}\n{engine}");
        }
        assert_eq!(lines.len(), engine.lines().count());
    }
    let summary = |key| whole(at(&answer, &["data", "summary", key]));
    let parts = ["in_tolerance", "out_of_tolerance", "unknown_or_refused"].map(summary);
    assert_eq!(parts.iter().sum::<i64>(), summary("loads"));
    assert!(raw.contains("{\"unknown\":\"early\"}") && raw.contains("{\"unknown\":\"stiff\"}"));

    // A speed nobody tested leaves every slump unknown, and half a pair of temperatures is refused.
    let (_, answer) = run(&["loads", "--seed", "3", "--dispatcher", "nearest", "--drum-rpm", "6"], 0);
    assert_eq!(at(&answer, &["data", "summary", "unknown_or_refused"]), at(&answer, &["data", "summary", "loads"]));
    for wrong in [["--air-f", "20"], ["--drum-rpm", "31"], ["--retarder", "maybe"]] {
        run(&["loads", "--seed", "3", wrong[0], wrong[1]], 2);
    }
}

#[test]
fn a_dispatcher_compared_with_itself_differs_by_nothing_and_a_rerun_is_identical() {
    let args = ["compare", "--days", "30", "--from", "1", "--first", "rolling", "--second", "rolling"];
    let (raw, same) = run(&args, 0);
    assert_eq!(run(&args, 0).0, raw);
    for day in items(at(&same, &["data", "each_day"])) {
        assert_eq!(items(day)[1], items(day)[2]);
    }
    assert_eq!(text(at(&same, &["data", "mean_difference"])), "0.00");
    assert_eq!(at(&same, &["data", "pairing_gain"]), &Json::Null);
    assert_eq!(at(&same, &["data", "share_of_the_way"]), &Json::Null);
    let luck = items(at(&same, &["data", "mean_bad_luck"]));
    assert_eq!(luck[0], luck[1]);
    assert_eq!(text(at(&same, &["data", "seeds_are_for"])), "tuning");
}

#[test]
fn a_comparison_adds_up_from_its_own_days() {
    let (_, answer) = run(&["compare", "--days", "30"], 0);
    let sum = |rows: &str, column: usize| -> i64 {
        items(at(&answer, &["data", rows])).iter().map(|row| whole(&items(row)[column])).sum()
    };
    assert_eq!((sum("each_day", 1), sum("each_day", 2)), (sum("lines", 1), sum("lines", 2)));
    let mean = (sum("each_day", 2) - sum("each_day", 1)) as f64 / 30.0;
    assert_eq!(text(at(&answer, &["data", "mean_difference"])), format!("{mean:.2}"));
    let interval = items(at(&answer, &["data", "interval_95"]));
    let end = |end: usize| text(&interval[end]).parse::<f64>().unwrap();
    assert!(end(0) < mean && mean < end(1));
    let part = |keys: &[&str]| text(at(&answer, keys)).parse::<f64>().unwrap();
    let [first, second, most] = ["mean_first", "mean_second", "mean_ceiling"].map(|key| part(&["data", key]));
    let luck: Vec<f64> =
        items(at(&answer, &["data", "mean_bad_luck"])).iter().map(|cents| text(cents).parse().unwrap()).collect();
    let (first, second) = (first + luck[0], second + luck[1]);
    assert!(first < second && second < most);
    let share = 100.0 * (second - first) / (most - first);
    assert!((part(&["data", "share_of_the_way"]) - share).abs() < 0.0051, "{share}");
    assert_eq!(text(at(&answer, &["data", "seeds_are_for"])), "reporting");
}

/// What the program in `tests/outside` says: the cents of each day it played, and the alarm.
fn outside(args: &[&str]) -> (Vec<i64>, Json) {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/outside/dispatcher.py");
    let output = Command::new("python3").args(["-I", script, FCONC]).args(args).output().expect("python3 is needed");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let printed = String::from_utf8(output.stdout).unwrap();
    let (days, alarm) = printed.trim().rsplit_once('\n').unwrap();
    (days.lines().map(|cents| cents.parse().unwrap()).collect(), Json::parse(alarm).unwrap())
}

/// The same program plays eight days twice. Once it looks each day up with `gym play` before it begins.
#[test]
fn a_program_that_looks_the_day_up_first_sets_off_the_alarm() {
    let (days, honest) = outside(&["1", "8"]);
    assert_eq!((days.len(), at(&honest, &["fired"])), (8, &Json::Bool(false)));
    let (days, cheat) = outside(&["1", "8", "--looks-up"]);
    assert_eq!((days.len(), at(&cheat, &["fired"])), (8, &Json::Bool(true)));
    assert_eq!((text(at(&cheat, &["days"])), text(at(&cheat, &["fires_at"]))), ("8", "100"));
}

/// Seed 7 is given up, seed 8 too, and seed 7 is asked for again: two days for the alarm, both played out by waiting.
#[test]
fn the_alarm_counts_a_day_once_and_one_that_was_given_up() {
    let wait = r#"{"step":[]}"#;
    let send = r#"{"step":[{"load":{"truck":"0","order":"0"}}]}"#;
    let (replies, last) = talk(&[r#"{"reset":"7"}"#, send, r#"{"reset":"8"}"#, wait, r#"{"reset":"7"}"#, wait]);
    assert!(replies.iter().all(|reply| reply.keys() == ["seen"]));
    let repeats: Vec<_> = items(at(&last, &["data", "days"])).iter().map(|day| at(day, &["repeat"])).collect();
    assert_eq!(repeats, [&Json::Bool(false), &Json::Bool(false), &Json::Bool(true)]);

    let mut alarm = Alarm::default();
    for (seed, first) in [(7, vec![Action::Load { truck: 0, order: 0 }]), (8, Vec::new())] {
        let mut game = Game::new(Day::new(seed));
        let mut actions = first;
        while game.advance() {
            game.act(&actions).unwrap();
            actions.clear();
        }
        alarm.watch(game.day(), game.log());
    }
    let shown = at(&last, &["data", "alarm"]);
    assert_eq!(text(at(shown, &["days"])), "2");
    for (key, stake) in [("stake", alarm.stake()), ("highest", alarm.highest())] {
        let hundredths = 100 * stake / START;
        assert_eq!(text(at(shown, &[key])), format!("{}.{:02}", hundredths / 100, hundredths % 100));
    }
}

#[test]
fn a_program_outside_plays_a_day_through_the_pipe() {
    for seed in ["3", "10001"] {
        let (days, _) = outside(&[seed]);
        let [earned] = days[..] else { panic!("one day: {days:?}") };
        let (_, answer) = run(&["play", "--seed", seed, "--dispatcher", "nearest"], 0);
        assert_eq!(earned, whole(at(&answer, &["data", "money", "total"])));
        assert!(earned + whole(at(&answer, &["data", "bad_luck"])) < whole(at(&answer, &["data", "ceiling"])));
    }
}

/// The same program at seven real plants. It takes each road from the view, for a point tells it no street.
#[test]
fn a_program_outside_plays_a_day_on_real_ground() {
    let table = Json::parse(include_str!("../../../archive/twin/ground.json")).unwrap();
    let game = play(Day::on(&Ground::read(&table).unwrap(), 10_000), &mut Nearest).unwrap();
    let earned = score(game.day(), game.log()).total();
    let (days, alarm) = outside(&["10000", "--ground", "san-antonio"]);
    assert_eq!((days, at(&alarm, &["fired"])), (vec![earned], &Json::Bool(false)));
    let (_, answer) = run(&["play", "--seed", "10000", "--dispatcher", "nearest", "--ground", "san-antonio"], 0);
    assert_eq!(whole(at(&answer, &["data", "money", "total"])), earned);
    let shown = at(&answer, &["data", "ground"]);
    assert_eq!((text(at(shown, &["name"])), text(at(shown, &["county"]))), ("san-antonio", "48029"));
    assert_eq!(items(at(shown, &["plants"])).len(), items(at(&answer, &["data", "plants"])).len());
    assert!(text(at(&answer, &["data", "limitation"])).starts_with("The map is real and the rest is a toy."));
    let (_, toy) = run(&["play", "--seed", "10000", "--dispatcher", "nearest"], 0);
    assert_eq!(at(&toy, &["data", "ground"]), &Json::Null);
}

/// The comparison and the loads play the same real days.
#[test]
fn the_other_commands_take_the_same_ground() {
    let (_, both) = run(&["compare", "--days", "2", "--from", "1", "--ground", "san-antonio"], 0);
    let (_, one) = run(&["play", "--seed", "1", "--ground", "san-antonio"], 0);
    let first = items(&items(at(&both, &["data", "each_day"]))[0]);
    assert_eq!((text(&first[0]), &first[2]), ("1", at(&one, &["data", "money", "total"])));
    let (_, loads) = run(&["loads", "--seed", "1", "--ground", "san-antonio"], 0);
    let pours = items(at(&one, &["data", "log"])).iter().filter(|row| text(&items(row)[1]) == "loaded").count();
    assert_eq!(items(at(&loads, &["data", "loads"])).len(), pours);
    run(&["play", "--seed", "1", "--ground", "atlantis"], 2);
}

/// All four commands play the same days when the sites test the slump, and a program outside plays them too.
#[test]
fn every_command_can_have_sites_that_test_the_slump() {
    let yes = ["--slump-test", "yes"];
    let game = play(Day::new(10_000).tested(), &mut Nearest).unwrap();
    let earned = score(game.day(), game.log()).total();
    let nearest = ["play", "--seed", "10000", "--dispatcher", "nearest"];
    let (_, one) = run(&[&nearest[..], &yes].concat(), 0);
    let (plain, no) = (run(&nearest, 0), run(&[&nearest[..], &["--slump-test", "no"]].concat(), 0));
    assert_eq!(at(&plain.1, &["data"]), at(&no.1, &["data"]));
    assert_eq!(whole(at(&one, &["data", "money", "total"])), earned);
    assert_ne!(at(&one, &["data", "money"]), at(&no.1, &["data", "money"]));
    assert_eq!(at(&one, &["data", "rules", "slump_test"]), &Json::Bool(true));
    let waters = |answer: &Json, name: &str| {
        let log = items(at(answer, &["data", "log"]));
        log.iter().filter(|row| text(&items(row)[1]) == name).count()
    };
    assert!(waters(&one, "watered") > 0 && waters(&no.1, "watered") == 0);

    let (days, alarm) = outside(&["10000", "--slump-test", "yes"]);
    assert_eq!((days, at(&alarm, &["fired"])), (vec![earned], &Json::Bool(false)));
    let (_, both) = run(&[&["compare", "--days", "2"][..], &yes].concat(), 0);
    assert_eq!(whole(&items(&items(at(&both, &["data", "each_day"]))[0])[1]), earned);

    let concrete = ["loads", "--seed", "10000", "--dispatcher", "nearest", "--slump-test", "yes"];
    let (raw, loads) = run(&concrete, 0);
    let got_water = items(at(&loads, &["data", "loads"])).iter().filter(|load| whole(at(load, &["water_added"])) > 0);
    assert_eq!(got_water.count(), waters(&one, "watered"));
    assert_eq!(whole(at(&loads, &["data", "summary", "out_of_tolerance"])), 0);
    assert!(raw.contains("CIP 26"));
    run(&["play", "--seed", "1", "--slump-test", "maybe"], 2);
    for other in [["--retarder", "yes"], ["--drum-rpm", "8"]] {
        run(&[&concrete[..], &other].concat(), 2);
    }
}

/// All four commands play the same days with US-sized orders, and a program outside plays them too.
#[test]
fn every_command_can_have_us_sized_orders() {
    let us = ["--orders", "us"];
    let day = Day::sized(10_000, None, Sizes::Us);
    let largest = day.orders.iter().map(|order| order.volume).max().unwrap();
    let game = play(day, &mut Nearest).unwrap();
    let earned = score(game.day(), game.log()).total();
    let nearest = ["play", "--seed", "10000", "--dispatcher", "nearest"];
    let (_, one) = run(&[&nearest[..], &us].concat(), 0);
    let (plain, saudi) = (run(&nearest, 0), run(&[&nearest[..], &["--orders", "saudi"]].concat(), 0));
    assert_eq!(at(&plain.1, &["data"]), at(&saudi.1, &["data"]));
    assert_eq!(whole(at(&one, &["data", "money", "total"])), earned);
    let orders = items(at(&one, &["data", "orders"]));
    assert_eq!(orders.iter().map(|order| whole(at(order, &["volume"]))).max(), Some(largest));
    assert!(orders.len() >= 26 && items(at(&saudi.1, &["data", "orders"])).len() <= 17);
    let truck = |answer: &Json| ["truck_holds", "mean_pour_s"].map(|key| whole(at(answer, &["data", "rules", key])));
    assert_eq!((truck(&one), truck(&saudi.1)), ([20, 1129], [17, 960]));
    assert!(text(at(&one, &["data", "limitation"])).contains("order sizes are assumed"));

    let (days, alarm) = outside(&["10000", "--orders", "us"]);
    assert_eq!((days, at(&alarm, &["fired"])), (vec![earned], &Json::Bool(false)));
    let (_, both) = run(&[&["compare", "--days", "2"][..], &us].concat(), 0);
    assert_eq!(whole(&items(&items(at(&both, &["data", "each_day"]))[0])[1]), earned);
    let (_, loads) = run(&["loads", "--seed", "10000", "--dispatcher", "nearest", "--orders", "us"], 0);
    let loaded = items(at(&one, &["data", "log"])).iter().filter(|row| text(&items(row)[1]) == "loaded").count();
    assert_eq!(items(at(&loads, &["data", "loads"])).len(), loaded);
    assert_eq!(at(&loads, &["data", "setting", "orders"]), &Json::str("us"));
    run(&["play", "--seed", "1", "--orders", "texan"], 2);
}

/// All four commands play the same days when sites are ready late, a program outside plays them too, and a view tells
/// that a site is ready only once it is.
#[test]
fn every_command_can_have_late_sites() {
    let late = ["--late-sites", "yes"];
    let game = play(Day::new(10_000).with_late_sites(), &mut Nearest).unwrap();
    let earned = score(game.day(), game.log()).total();
    let nearest = ["play", "--seed", "10000", "--dispatcher", "nearest"];
    let (_, one) = run(&[&nearest[..], &late].concat(), 0);
    let (plain, no) = (run(&nearest, 0), run(&[&nearest[..], &["--late-sites", "no"]].concat(), 0));
    assert_eq!(at(&plain.1, &["data"]), at(&no.1, &["data"]));
    assert_eq!(whole(at(&one, &["data", "money", "total"])), earned);
    assert_ne!(at(&one, &["data", "money"]), at(&no.1, &["data", "money"]));
    assert_eq!(at(&one, &["data", "rules", "late_sites"]), &Json::Bool(true));
    assert!(text(at(&one, &["data", "limitation"])).contains("Hong Kong"));
    let orders = items(at(&one, &["data", "orders"]));
    let told: Vec<_> = items(at(&one, &["data", "log"])).iter().filter(|row| text(&items(row)[1]) == "ready").collect();
    assert!(told.len() > 5);
    for row in told {
        let (when, order) = (whole(&items(row)[0]), &orders[usize::try_from(whole(&items(row)[3])).unwrap()]);
        assert_eq!(when, whole(at(order, &["ready"])));
        assert!(when > whole(at(order, &["start"])));
    }
    for order in items(at(&no.1, &["data", "orders"])) {
        assert_eq!(at(order, &["ready"]), at(order, &["start"]));
    }

    let (days, alarm) = outside(&["10000", "--late-sites", "yes"]);
    assert_eq!((days, at(&alarm, &["fired"])), (vec![earned], &Json::Bool(false)));
    let (_, both) = run(&[&["compare", "--days", "2"][..], &late].concat(), 0);
    assert_eq!(whole(&items(&items(at(&both, &["data", "each_day"]))[0])[1]), earned);
    let (_, loads) = run(&[&["loads", "--seed", "10000", "--dispatcher", "nearest"][..], &late].concat(), 0);
    let loaded = items(at(&one, &["data", "log"])).iter().filter(|row| text(&items(row)[1]) == "loaded").count();
    assert_eq!(items(at(&loads, &["data", "loads"])).len(), loaded);
    assert_eq!(at(&loads, &["data", "setting", "late_sites"]), &Json::Bool(true));
    run(&["play", "--seed", "1", "--late-sites", "maybe"], 2);

    let (replies, _) = talk(&[r#"{"reset":"7"}"#]);
    let shown = items(at(&replies[0], &["seen", "orders"]));
    assert!(!shown.is_empty() && shown.iter().all(|order| at(order, &["ready"]) == &Json::Bool(false)));
}

const THINKING: [&str; 2] = ["--think-time", "yes"];

/// All four commands play the same days when thinking takes time, and a program outside that thinks as long as a
/// built-in dispatcher earns the same cent. Without the option nothing changes.
#[test]
fn every_command_can_let_thinking_take_time() {
    let game = play(Day::new(10_000).with_thinking(Pace::Full), &mut Nearest).unwrap();
    let earned = score(game.day(), game.log()).total();
    let nearest = ["play", "--seed", "10000", "--dispatcher", "nearest"];
    let (_, one) = run(&[&nearest[..], &THINKING].concat(), 0);
    let (plain, no) = (run(&nearest, 0), run(&[&nearest[..], &["--think-time", "no"]].concat(), 0));
    assert_eq!(at(&plain.1, &["data"]), at(&no.1, &["data"]));
    assert!(at(&no.1, &["data"]).get("thinking").is_none());
    assert_eq!(whole(at(&one, &["data", "money", "total"])), earned);
    assert_ne!(at(&one, &["data", "money"]), at(&no.1, &["data", "money"]));
    let rule = |key: &str| text(at(&one, &["data", "rules", key])).to_owned();
    assert_eq!(["think_time", "answer_ms", "token_ms", "bytes_a_token"].map(rule), ["yes", "30000", "50", "4"]);
    assert_eq!(text(at(&no.1, &["data", "rules", "think_time"])), "no");
    assert!(text(at(&one, &["data", "limitation"])).contains("No model was timed"));
    let thinking = |key: &str| whole(at(&one, &["data", "thinking", key]));
    assert_eq!((thinking("answers"), thinking("seconds")), (game.thought().answers, game.thought().seconds));
    assert!(thinking("seconds") >= 31 * thinking("answers"));

    let (days, alarm) = outside(&["10000", "--think-time", "yes"]);
    assert_eq!((days, at(&alarm, &["fired"])), (vec![earned], &Json::Bool(false)));
    let (_, loads) = run(&[&["loads", "--seed", "10000", "--dispatcher", "nearest"][..], &THINKING].concat(), 0);
    assert_eq!(text(at(&loads, &["data", "setting", "think_time"])), "yes");
    let loaded = items(at(&one, &["data", "log"])).iter().filter(|row| text(&items(row)[1]) == "loaded").count();
    assert_eq!(items(at(&loads, &["data", "loads"])).len(), loaded);
}

/// A comparison can let one side think longer, as a program outside that writes so much down.
#[test]
fn a_comparison_can_give_each_side_its_thoughts() {
    let mut slow = Slow(Box::new(Nearest), 2_000);
    let game = play(Day::new(10_000).with_thinking(Pace::Full), &mut slow).unwrap();
    let earned = score(game.day(), game.log()).total();
    let args = ["compare", "--days", "2", "--second", "nearest", "--second-tokens", "2000"];
    let (_, both) = run(&[&args[..], &THINKING].concat(), 0);
    let first = items(&items(at(&both, &["data", "each_day"]))[0]);
    assert!(whole(&first[1]) != earned && whole(&first[2]) == earned);
    let pair = |key: &str| {
        let pair = items(at(&both, &["data", "thinking", key]));
        [whole(&pair[0]), whole(&pair[1])]
    };
    assert_eq!(pair("tokens"), [0, 2_000]);
    assert!(pair("answers")[0] > pair("answers")[1]);
    assert!(pair("seconds")[1] >= 130 * pair("answers")[1]);
    assert_eq!(outside(&["10000", "--think-time", "yes", "--thoughts", "2000"]).0, [earned]);
    let (_, plain) = run(&["compare", "--days", "2"], 0);
    assert!(at(&plain, &["data"]).get("thinking").is_none());
}

/// A planner that knows how long its answers take, beside the same one that does not. The cents are the reference's:
/// `day.py think yes thoughts 5000 digests 10000 2`, and the same with `allows` after 5000.
#[test]
fn a_planner_can_allow_for_its_own_thinking() {
    let tokens = ["--first-tokens", "5000", "--second-tokens", "5000"];
    let both = |name: &str, allows: &[&str]| {
        let args = [&["compare", "--days", "2", "--first", name, "--second", name][..], &tokens, &THINKING, allows];
        let (_, answer) = run(&args.concat(), 0);
        let days = items(at(&answer, &["data", "each_day"])).iter();
        let cents = days.map(|day| [whole(&items(day)[1]), whole(&items(day)[2])]).collect::<Vec<_>>();
        (cents, at(&answer, &["data", "thinking", "allows"]).encode())
    };
    let second = ["--second-allows", "yes"];
    let punctual = vec![[2_297_819, 4_186_549], [3_933_744, 4_404_479]];
    assert_eq!(both("punctual", &second), (punctual, "[false,true]".to_owned()));
    let rolling = vec![[2_410_019, 3_525_627], [3_523_914, 4_259_447]];
    assert_eq!(both("rolling", &second), (rolling, "[false,true]".to_owned()));
    assert_eq!(both("rolling", &[]).0, [[2_410_019; 2], [3_523_914; 2]]);
    for wrong in [
        &["--second-allows", "yes"][..],
        &["--think-time", "yes", "--first-allows", "yes"],
        &["--think-time", "yes", "--second-allows", "5000"],
    ] {
        run(&[&["compare", "--days", "2"], wrong].concat(), 2);
    }
}

/// GATE-TIME-01 at the pipe: the requests of `fixtures/gym/thinking.jsonl` have the times that the reference gave them.
#[test]
fn a_transcript_has_one_trace_of_times() {
    let lines: Vec<&str> = include_str!("../../../fixtures/gym/thinking.jsonl").lines().collect();
    let [requests @ .., trace, end] = &lines[..] else { panic!("requests, a trace and an end") };
    let (trace, end) = (Json::parse(trace).unwrap(), Json::parse(end).unwrap());
    let (replies, last) = talk_with(&THINKING, requests);
    assert_eq!((replies.len(), items(&trace).len()), (requests.len(), requests.len() - 1));
    let (mut now, mut owed, mut refused) = (at(&replies[0], &["seen", "now"]), 0, 0);
    for (row, reply) in items(&trace).iter().zip(&replies[1..]) {
        let row = items(row);
        assert_eq!(&row[0], now);
        owed += whole(&row[1]);
        if row[2] == Json::str("refused") {
            assert_eq!(reply.keys(), ["refused"]);
            refused += 1;
        } else if let Some(view) = reply.get("seen") {
            assert_eq!(whole(at(view, &["last_answer", "seconds"])), owed);
            assert_eq!(at(view, &["last_answer", "lapsed"]), &row[2]);
            assert!(whole(at(view, &["now"])) >= whole(now) + owed);
            (now, owed) = (at(view, &["now"]), 0);
        }
    }
    let done = at(replies.last().unwrap(), &["done"]);
    let day = &items(at(&last, &["data", "days"]))[0];
    assert!(refused > 5 && text(at(&end, &["lapsed"])) != "0");
    for shown in [done, day] {
        assert_eq!(at(shown, &["money", "total"]), at(&end, &["cents"]));
        for key in ["answers", "seconds", "lapsed"] {
            assert_eq!(at(shown, &["thinking", key]), at(&end, &[key]));
        }
    }
}

/// PX-GYM-05: whoever says how long an answer took is refused, and a step without thoughts still takes its time.
#[test]
fn nobody_can_say_how_long_an_answer_took() {
    for word in ["0", "30", "0.5"] {
        let (_, answer) = run(&["play", "--seed", "1", "--think-time", word], 2);
        assert_eq!(text(at(&answer, &["refusal", "code"])), "FCONC-REF-328");
    }
    for args in [
        &["play", "--seed", "1", "--think-time", "slow"][..],
        &["compare", "--days", "2", "--second-tokens", "10"],
        &["compare", "--days", "2", "--think-time", "yes", "--second-tokens", "100001"],
    ] {
        run(args, 2);
    }
    let asked = [r#"{"reset":"7"}"#, r#"{"step":[],"latency_s":"0"}"#, r#"{"step":[],"thoughts":""}"#];
    let (replies, _) = talk_with(&THINKING, &asked);
    assert!(text(at(&replies[1], &["error"])).starts_with("FCONC-REF-328: "));
    let now = |reply: &Json| whole(at(reply, &["seen", "now"]));
    assert_eq!(whole(at(&replies[2], &["seen", "last_answer", "seconds"])), 31);
    assert!(now(&replies[2]) >= now(&replies[0]) + 31);
    // Where thinking takes no time, thoughts would be read by nobody.
    let (replies, _) = talk(&[r#"{"reset":"7"}"#, r#"{"step":[],"thoughts":"wait"}"#, asked[1]]);
    assert_eq!(replies.iter().map(|reply| reply.keys()[0]).collect::<Vec<_>>(), ["seen", "error", "error"]);
    assert!(replies[0].get("seen").unwrap().get("last_answer").is_none());
}

#[test]
fn a_bad_line_or_a_forbidden_action_changes_nothing() {
    let (replies, last) = talk(&[
        r#"{"step":[]}"#,
        r#"{"reset":"7"}"#,
        "not json",
        r#"{"reset":7}"#,
        r#"{"step":[{"load":{"truck":"0","truck":"1","order":"0"}}]}"#,
        r#"{"step":[{"load":{"truck":"-1","order":"0"}}]}"#,
        r#"{"step":[{"return":{"truck":"0","plant":"0"}}]}"#,
        r#"{"step":[{"load":{"truck":"0","order":"0"}},{"load":{"truck":"0","order":"0"}}]}"#,
        r#"{"step":[{"load":{"truck":"99","order":"0"}}]}"#,
        r#"{"step":[]}"#,
    ]);
    let kinds: Vec<&str> = replies.iter().map(|reply| reply.keys()[0]).collect();
    let expected = ["error", "seen", "error", "error", "error", "error", "refused", "refused", "refused", "seen"];
    assert_eq!(kinds, expected);
    // The same day without the bad lines gives the same two views.
    let (clean, _) = talk(&[r#"{"reset":"7"}"#, r#"{"step":[]}"#]);
    assert_eq!((&replies[1], &replies[9]), (&clean[0], &clean[1]));
    let day = &items(at(&last, &["data", "days"]))[0];
    assert_eq!(at(day, &["finished"]), &Json::Bool(false));
    assert_eq!((whole(at(day, &["decisions"])), whole(at(day, &["refused"]))), (1, 3));
    // The ceiling of a day that is still being played would tell what is to come.
    for key in ["money", "ceiling", "bad_luck"] {
        assert_eq!(at(day, &[key]), &Json::Null);
    }
}

#[test]
fn a_view_names_nothing_that_has_not_happened() {
    let (replies, _) = talk(&[r#"{"reset":"10002"}"#]);
    let seen = at(&replies[0], &["seen"]);
    for order in items(at(seen, &["orders"])) {
        assert!(whole(at(order, &["called"])) <= whole(at(seen, &["now"])));
        assert!(matches!(at(order, &["cancelled"]), Json::Bool(false)), "a cancellation to come has a time");
    }
    assert!(seen.get("stops").is_none());
}

#[test]
fn wrong_arguments_are_refused() {
    for args in [
        &["play"][..],
        &["play", "--seed", "1", "--dispatcher", "best"],
        &["compare", "--days", "1"],
        &["compare", "--days", "5001"],
        &["compare", "--days", "2", "--from", "18446744073709551615"],
        &["env", "--seed", "1"],
    ] {
        run(args, 2);
    }
    let (_, answer) = run(&["play", "--seed", "07"], 3);
    assert_eq!(text(at(&answer, &["refusal", "code"])), "FCONC-REF-175");
}
