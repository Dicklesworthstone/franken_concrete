//! Thinking takes time (plan §28.6, BD-031): what an answer costs, what happens meanwhile, and the lines it comes in.
//! `reference/day.py` plays the same days, and its transcript of a program outside must have the same times here.

use fconc_core::gaterec::json::Json;
use fconc_world::day::{CAPACITY, Day, HOUR, Order, Plant, Point, Shift, Sizes};
use fconc_world::play::{Action, Game, Phase, Thought, What};
use fconc_world::policy::{BUILT_IN, Slow, allowing, play};
use fconc_world::score::score;
use fconc_world::think::{Pace, Replayed, Request, Wrong, read, replay, step, tokens};
use std::fmt::Write as _;
use std::process::Command;

fn reference(args: &[&str]) -> String {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/reference/day.py");
    let out = Command::new("python3").args(["-I", script]).args(args).output().expect("python3 runs");
    assert!(out.status.success(), "day.py {args:?} failed:\n{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("day.py prints text")
}

/// FNV-1a, 64 bits, over the log's lines, as in `tests/reference.rs`.
fn digest(game: &Game) -> String {
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    for event in game.log() {
        for byte in format!("{event}\n").bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3);
        }
    }
    format!("{hash:016x}")
}

/// Every pace, a dispatcher that thinks long, and the other kinds of days: equal digests and money.
#[test]
fn days_on_which_thinking_takes_time_equal_the_reference() {
    let kinds = [
        (Pace::Half, 0, Sizes::Saudi, false, false, &["think", "half"][..]),
        (Pace::Full, 0, Sizes::Us, true, false, &["us", "late", "think", "yes"][..]),
        (Pace::Full, 2_000, Sizes::Saudi, true, false, &["late", "think", "yes", "thoughts", "2000"][..]),
        (Pace::Double, 5_000, Sizes::Saudi, false, false, &["think", "double", "thoughts", "5000"][..]),
        // And with planners that allow for what they think.
        (Pace::Half, 0, Sizes::Us, true, true, &["us", "late", "think", "half", "allows"][..]),
        (Pace::Full, 5_000, Sizes::Saudi, false, true, &["think", "yes", "thoughts", "5000", "allows"][..]),
    ];
    for (pace, thoughts, sizes, late, allows, words) in kinds {
        let mut ours = String::new();
        for seed in 1..9 {
            for (name, make) in BUILT_IN {
                let day = Day { late, ..Day::sized(seed, None, sizes).with_thinking(pace) };
                let ahead = if allows { allowing(name, pace, thoughts) } else { None };
                assert_eq!(ahead.is_some(), allows && name != "nearest");
                let mut who = ahead.unwrap_or_else(|| Box::new(Slow(make(), thoughts)));
                let game = play(day, who.as_mut()).expect("every dispatcher keeps the rules");
                let cents = score(game.day(), game.log()).total();
                writeln!(ours, "{seed} {name} {cents} {}", digest(&game)).expect("a string takes text");
            }
        }
        assert_eq!(ours, reference(&[words, &["digests", "1", "8"]].concat()), "{words:?}");
    }
}

/// A trace as the reference writes it.
fn written(steps: &[Replayed]) -> String {
    let number = |value: i64| Json::Str(value.to_string());
    let row = |step: &Replayed| {
        let lapsed = step.lapsed.as_ref().map_or(Json::str("refused"), |trucks| {
            Json::Arr(trucks.iter().map(|truck| Json::Str(truck.to_string())).collect())
        });
        Json::Arr(vec![number(step.now), number(step.seconds), lapsed])
    };
    Json::Arr(steps.iter().map(row).collect()).encode()
}

/// A program outside that thinks aloud, now more, now less, and sometimes asks for what the rules forbid.
#[test]
fn a_transcript_has_the_times_of_the_reference() {
    for (seed, pace) in [("3", Pace::Full), ("16", Pace::Half), ("21", Pace::Double)] {
        let told = reference(&["think", pace.word(), "transcript", seed, "punctual"]);
        let lines: Vec<&str> = told.lines().collect();
        let [requests @ .., trace, last] = &lines[..] else { panic!("no transcript") };
        let (steps, game) = replay(requests.iter().copied(), pace, |tokens| pace.seconds(tokens)).unwrap();
        assert_eq!(written(&steps), *trace, "day {seed}");
        let Thought { answers, seconds, lapsed } = game.thought();
        let cents = score(game.day(), game.log()).total();
        let ours = format!(
            r#"{{"answers":"{answers}","seconds":"{seconds}","lapsed":"{lapsed}","cents":"{cents}","log":"{}"}}"#,
            digest(&game)
        );
        assert_eq!(ours, *last, "day {seed}");
        assert!(trace.contains("refused") && requests.len() > 100, "day {seed}");
    }
}

/// 30 s and 0.05 s for each token, half and twice of it, rounded up to a second.
#[test]
fn an_answer_costs_what_the_plan_says() {
    let seconds = |tokens| Pace::ALL.map(|pace| pace.seconds(tokens));
    assert_eq!(seconds(0), [15, 30, 60]);
    assert_eq!(seconds(1), [16, 31, 61]);
    assert_eq!(seconds(20), [16, 31, 62]);
    assert_eq!(seconds(5_400), [150, 300, 600]);
    let actions = [Action::Load { truck: 0, order: 12 }, Action::Return { truck: 7, plant: 2 }];
    let text = r#"{"step":[{"load":{"truck":"0","order":"12"}},{"return":{"truck":"7","plant":"2"}}]}"#;
    assert_eq!(step(&actions), text);
    assert_eq!(read(text), Ok(Request::Step { actions: actions.to_vec(), thoughts: None }));
    assert_eq!((step(&[]).as_str(), tokens(&step(&[]))), (r#"{"step":[]}"#, 3));
    assert_eq!([0, 1, 4, 5].map(|bytes| tokens(&"x".repeat(bytes))), [0, 1, 1, 2]);
}

/// Two trucks at one plant, and an order that can be called off.
fn small(cancelled: Option<i64>, closes: i64) -> Game {
    let order =
        Order { key: 0, site: Point { x: 3_000, y: 0 }, volume: 2 * CAPACITY, start: HOUR, called: 0, cancelled };
    let day = Day {
        varies: false,
        opens: 0,
        closes,
        plants: vec![Plant::from(Point { x: 0, y: 0 })],
        trucks: vec![Shift { plant: 0, on_duty: 0 }; 2],
        orders: vec![order],
        stops: Vec::new(),
        ..Day::new(1)
    };
    let mut game = Game::new(day);
    assert!(game.advance());
    assert_eq!(game.seen().now(), 0);
    game
}

const SENT: [Action; 1] = [Action::Load { truck: 0, order: 0 }];

/// The load is sent when the thinking is over, and not before.
#[test]
fn a_load_is_sent_when_the_thinking_is_over() {
    let mut game = small(None, 10 * HOUR);
    assert_eq!(game.answer(&SENT, 45), Ok(vec![]));
    assert_eq!(game.log().iter().find(|event| event.what == What::Sent).map(|event| event.at), Some(45));
    assert_eq!(game.thought(), Thought { answers: 1, seconds: 45, lapsed: 0 });
    // The day's sweep at 300 s went by unseen: whoever thinks for longer is asked again at once.
    let mut game = small(None, 10 * HOUR);
    assert_eq!(game.answer(&[], 700), Ok(vec![]));
    assert!(game.advance());
    assert_eq!(game.seen().now(), 700);
}

/// What is no longer wanted when the thinking is over is not sent, and the dispatcher hears of it.
#[test]
fn a_load_lapses_when_its_order_is_called_off_or_the_plants_close_meanwhile() {
    for mut game in [small(Some(40), 10 * HOUR), small(None, 40)] {
        assert_eq!(game.answer(&SENT, 45), Ok(vec![0]));
        assert_eq!(game.seen().trucks()[0].phase, Phase::Idle);
        assert!(game.log().iter().all(|event| event.what != What::Sent));
        assert_eq!(game.thought(), Thought { answers: 1, seconds: 45, lapsed: 1 });
    }
    let mut early = small(Some(46), 10 * HOUR);
    assert_eq!(early.answer(&SENT, 45), Ok(vec![]));
}

/// A refused answer changes nothing at once. The next one takes its seconds too, so asking wrongly is not free.
#[test]
fn a_refused_answer_is_paid_for_by_the_next() {
    let mut game = small(None, 10 * HOUR);
    assert!(game.answer(&[Action::Load { truck: 5, order: 0 }], 31).is_err());
    assert_eq!((game.seen().now(), game.thought()), (0, Thought::default()));
    assert_eq!(game.answer(&SENT, 45), Ok(vec![]));
    assert_eq!(game.seen().now(), 76);
    assert_eq!(game.thought(), Thought { answers: 1, seconds: 76, lapsed: 0 });
}

/// A truck that is washed while the dispatcher thinks is not sent anywhere before the dispatcher has seen it.
#[test]
fn a_truck_that_leaves_a_site_meanwhile_is_asked_about_next() {
    let mut game = small(None, 10 * HOUR);
    game.act(&SENT).expect("truck 0 is idle");
    let washed = loop {
        assert!(game.advance());
        let truck = &game.seen().trucks()[0];
        if truck.phase == Phase::Leaving {
            break truck.since;
        }
        game.act(&[]).expect("waiting is always allowed");
    };
    let mut game = small(None, 10 * HOUR);
    game.act(&SENT).expect("truck 0 is idle");
    while game.advance() && game.seen().now() + 400 < washed {
        game.act(&[]).expect("waiting is always allowed");
    }
    assert_eq!(game.answer(&[], 500), Ok(vec![]));
    assert_eq!(game.seen().trucks()[0].phase, Phase::Leaving);
    let now = game.seen().now();
    assert!(game.advance());
    assert_eq!(game.seen().now(), now);
}

/// PX-GYM-05: nobody can say how long an answer took, not even that it took no time.
#[test]
fn a_step_cannot_say_how_long_it_took() {
    for key in ["latency_s", "decision_latency_us", "think_time", "tokens", "took", "seconds"] {
        for value in [r#""0""#, "0", "null"] {
            let line = format!(r#"{{"step":[],"{key}":{value}}}"#);
            assert_eq!(read(&line), Err(Wrong::TimeDeclared(key.to_owned())), "{line}");
        }
    }
    let quiet = read(r#"{"step":[],"thoughts":""}"#);
    assert_eq!(quiet, Ok(Request::Step { actions: vec![], thoughts: Some(String::new()) }));
    for line in [
        r#"{"step":[],"thoughts":7}"#,
        r#"{"step":[],"other":"x"}"#,
        r#"{"step":[],"thoughts":"a","other":"x"}"#,
        r#"{"thoughts":"a"}"#,
        r#"{"reset":"3","thoughts":"a"}"#,
        r#"{"step":[],"step":[]}"#,
        r#"{"step":{}}"#,
    ] {
        assert!(matches!(read(line), Err(Wrong::Form(_))), "{line}");
    }
}
