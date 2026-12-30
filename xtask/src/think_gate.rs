//! GATE-TIME-01 (plan §28.6, BD-031): `check-think-time`.
//!
//! One transcript of a program outside must give one trace of virtual time, whatever machine plays it again. The kept
//! [`TRANSCRIPT`] holds the program's requests, then the trace and the end that the Python reference gave them. This
//! gate plays the requests on the engine that the command runs, and compares. A record from another kind of machine
//! beside this one holds the same digest.
//!
//! It also requires that nobody can say how long an answer took, that an answer without a word of thought still takes
//! its time, and that a clock which runs otherwise gives another trace, so that a clock which stands still is noticed.
//!
//! Not checked here: that a model takes so long. The seconds are assumptions (OPEN-GYM-3).

use fconc_core::gaterec::json::Json;
use fconc_world::play::Game;
use fconc_world::score::score;
use fconc_world::think::{ANSWER_MS, Pace, Replayed, Wrong, read, replay};

use super::{CheckRun, violation};
use crate::{lifts::hex, sha256::sha256};

/// The kept transcript: a request a line, then the trace, then the end.
pub const TRANSCRIPT: &str = "fixtures/gym/thinking.jsonl";
/// The program that wrote it.
pub const REFERENCE: &str = "crates/fconc-world/reference/day.py";

const UNREAD: (&str, &str, i32) = ("GATE-TIME-01", "TranscriptUnread", 8);
const DIFFERS: (&str, &str, i32) = ("GATE-TIME-01", "TraceDiffers", 8);
const POOR: (&str, &str, i32) = ("GATE-TIME-01", "TranscriptShowsTooLittle", 8);
const DECLARED: (&str, &str, i32) = ("GATE-TIME-01", "TimeWasDeclared", 8);
const FREE: (&str, &str, i32) = ("GATE-TIME-01", "ThinkingWasFree", 8);

/// Names under which a program might say how long it took.
const NAMES: [&str; 4] = ["latency_s", "decision_latency_us", "think_time_s", "tokens"];

/// The trace in the reference's writing: `[now, seconds, trucks that lapsed or "refused"]` for each step.
fn written(steps: &[Replayed]) -> String {
    let number = |value: &dyn ToString| Json::Str(value.to_string());
    let row = |step: &Replayed| {
        let lapsed = match &step.lapsed {
            Some(trucks) => Json::Arr(trucks.iter().map(|truck| number(truck)).collect()),
            None => Json::str("refused"),
        };
        Json::Arr(vec![number(&step.now), number(&step.seconds), lapsed])
    };
    Json::Arr(steps.iter().map(row).collect()).encode()
}

/// The end in the reference's writing. Its last field is FNV-1a, 64 bits, over the lines of the day's log.
fn ended(game: &Game) -> String {
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    for byte in game.log().iter().flat_map(|event| format!("{event}\n").into_bytes()) {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3);
    }
    let thought = game.thought();
    let cents = score(game.day(), game.log()).total();
    let fields = [
        ("answers", thought.answers.to_string()),
        ("seconds", thought.seconds.to_string()),
        ("lapsed", thought.lapsed.to_string()),
        ("cents", cents.to_string()),
        ("log", format!("{hash:016x}")),
    ];
    Json::obj(fields.map(|(key, value)| (key, Json::Str(value))).to_vec()).encode()
}

/// The gate over the bytes of [`TRANSCRIPT`].
#[must_use]
pub fn check_think_time(transcript: &str) -> CheckRun {
    let mut run = CheckRun::default();
    let lines: Vec<&str> = transcript.lines().collect();
    let [requests @ .., trace, end] = &lines[..] else {
        run.violations.push(violation(UNREAD, format!("{} lines are no transcript", lines.len())));
        return run;
    };
    let play = |pace: Pace, clock: &dyn Fn(i64) -> i64| replay(requests.iter().copied(), pace, clock);
    let ours = |tokens| Pace::Full.seconds(tokens);
    let (steps, game) = match play(Pace::Full, &ours) {
        Ok(played) => played,
        Err(why) => {
            run.violations.push(violation(UNREAD, why.to_string()));
            return run;
        }
    };

    let (found, last) = (written(&steps), ended(&game));
    if found != *trace {
        // The first row that differs says more than two long lines.
        let rows = |text: &str| text.split("],[").map(str::to_owned).collect::<Vec<_>>();
        let (mine, kept) = (rows(&found), rows(trace));
        let at = mine.iter().zip(&kept).take_while(|(a, b)| a == b).count();
        let shown = |rows: &[String]| rows.get(at).cloned().unwrap_or_else(|| "nothing".to_owned());
        run.violations.push(violation(DIFFERS, format!("step {at}: {} here, {} kept", shown(&mine), shown(&kept))));
    }
    if last != *end {
        run.violations.push(violation(DIFFERS, format!("the day ended with {last}, and the kept end is {end}")));
    }
    if play(Pace::Full, &ours).map(|(again, _)| again) != Ok(steps.clone()) {
        run.violations.push(violation(DIFFERS, "a second play of the same requests gives another trace".to_owned()));
    }
    let digest = hex(&sha256(found.as_bytes()));
    run.step("one trace", format!("{} steps, sha256 {digest}", steps.len()));

    let aloud = requests.iter().filter(|line| line.contains(r#""thoughts":"#)).count();
    let refused = steps.iter().filter(|step| step.lapsed.is_none()).count();
    let lapsed = game.thought().lapsed;
    if aloud == 0 || refused == 0 || lapsed == 0 {
        let detail =
            format!("{aloud} steps with thoughts, {refused} refused steps, {lapsed} lapsed loads: it needs each");
        run.violations.push(violation(POOR, detail));
    }
    run.step("what it shows", format!("{aloud} steps with thoughts, {refused} refused, {lapsed} loads lapsed"));

    for name in NAMES {
        for value in ["0", r#""0""#, r#""30""#] {
            let line = format!(r#"{{"step":[],"{name}":{value}}}"#);
            if read(&line) != Err(Wrong::TimeDeclared(name.to_owned())) {
                run.violations.push(violation(DECLARED, format!("{line} was not refused for its {name}")));
            }
        }
    }
    run.step("declared times", format!("{} names refused, a declared zero among them", NAMES.len()));

    let floor = ANSWER_MS / 1000;
    let least = steps.iter().map(|step| step.seconds).min().unwrap_or(0);
    if least < floor {
        run.violations.push(violation(FREE, format!("a step took {least} s, and the floor is {floor} s")));
    }
    type Clock = dyn Fn(i64) -> i64;
    let others: [(&str, Pace, &Clock); 3] = [
        ("a clock that stands still", Pace::Full, &|_| 0),
        ("half the time", Pace::Half, &|tokens| Pace::Half.seconds(tokens)),
        ("twice the time", Pace::Double, &|tokens| Pace::Double.seconds(tokens)),
    ];
    for (what, pace, clock) in others {
        // Steps that no longer fit the day end the play, and that is another trace too.
        if play(pace, clock).is_ok_and(|(steps, _)| written(&steps) == *trace) {
            run.violations.push(violation(FREE, format!("{what} gives the same trace")));
        }
    }
    run.step("other clocks", format!("{} give other traces", others.len()));

    let thought = game.thought();
    run.arith.push((
        "thinking".to_owned(),
        format!(
            "{} answers took {} s in all, {least} s or more each against a floor of {floor} s; the kept end is {end}",
            thought.answers, thought.seconds
        ),
    ));
    run
}
