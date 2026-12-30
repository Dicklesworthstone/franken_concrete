//! What an answer costs in time, and the lines in which a program outside gives it (plan §27.16 and §28.6, BD-031).
//!
//! Without this the day stands still while a dispatcher thinks, and slow thinking is free. With a [`Pace`] each answer
//! costs [`ANSWER_MS`], and [`TOKEN_MS`] more for each of its tokens. The world goes on for so long before the answer is
//! carried out ([`Game::answer`](crate::play::Game::answer)).
//!
//! The world counts the tokens itself, in the text that it is given, and nobody can tell it how long an answer took. So
//! the same requests make the same day on every machine. It cannot count what it is not shown: a program that keeps its
//! reasoning to itself pays for the actions alone.

use crate::day::Day;
use crate::play::{Action, Game};
use fconc_core::gaterec::json::Json;
use fconc_core::units::parse_exact_integer;
use std::fmt;

/// Milliseconds that any answer costs (OPEN-GYM-3).
pub const ANSWER_MS: i64 = 30_000;
/// Milliseconds more for each token (OPEN-GYM-3).
pub const TOKEN_MS: i64 = 50;
/// Bytes of text that count as one token. English text has about so many; it is no model's own count.
pub const TOKEN_BYTES: usize = 4;

/// How much of that cost an answer has. The plan wants a result shown with half and with twice of it too.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pace {
    /// Half of it.
    Half,
    /// All of it.
    Full,
    /// Twice as much.
    Double,
}

impl Pace {
    /// All three.
    pub const ALL: [Self; 3] = [Self::Half, Self::Full, Self::Double];

    /// The word for it on the command line and in answers.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Half => "half",
            Self::Full => "yes",
            Self::Double => "double",
        }
    }

    fn halves(self) -> i64 {
        match self {
            Self::Half => 1,
            Self::Full => 2,
            Self::Double => 4,
        }
    }

    /// Milliseconds for an answer without a token.
    #[must_use]
    pub fn answer_ms(self) -> i64 {
        ANSWER_MS * self.halves() / 2
    }

    /// Milliseconds for each token.
    #[must_use]
    pub fn token_ms(self) -> i64 {
        TOKEN_MS * self.halves() / 2
    }

    /// Seconds for an answer of so many tokens, rounded up.
    #[must_use]
    pub fn seconds(self, tokens: i64) -> i64 {
        (self.answer_ms() + self.token_ms() * tokens + 999).div_euclid(1000)
    }
}

/// The tokens of a text, a part of one counted whole.
#[must_use]
pub fn tokens(text: &str) -> i64 {
    text.len().div_ceil(TOKEN_BYTES) as i64
}

/// The step that a program outside sends for these actions, without blanks. A built-in dispatcher is charged for the
/// same text.
#[must_use]
pub fn step(actions: &[Action]) -> String {
    let one = |action: &Action| match action {
        Action::Load { truck, order } => format!(r#"{{"load":{{"truck":"{truck}","order":"{order}"}}}}"#),
        Action::Return { truck, plant } => format!(r#"{{"return":{{"truck":"{truck}","plant":"{plant}"}}}}"#),
    };
    format!(r#"{{"step":[{}]}}"#, actions.iter().map(one).collect::<Vec<_>>().join(","))
}

/// One request of a program outside.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Request {
    /// Start the day of a seed.
    Reset(u64),
    /// Carry out these actions. `thoughts` is what the program says it thought, if it says anything.
    Step {
        /// The actions, taken together or not at all.
        actions: Vec<Action>,
        /// Any text.
        thoughts: Option<String>,
    },
}

/// Why a line is no request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Wrong {
    /// It has another form.
    Form(String),
    /// It says how long the answer took, or how many tokens it had. That is not the program's to say.
    TimeDeclared(String),
}

impl fmt::Display for Wrong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Form(why) => f.write_str(why),
            Self::TimeDeclared(key) => {
                write!(f, "a step cannot say how long it took, so leave {key:?} out: the time is counted here")
            }
        }
    }
}

impl std::error::Error for Wrong {}

fn form(why: impl Into<String>) -> Wrong {
    Wrong::Form(why.into())
}

/// The one key of an object and its value.
fn only<'a>(value: &'a Json, what: &str) -> Result<(&'a str, &'a Json), Wrong> {
    match value {
        Json::Obj(pairs) if pairs.len() == 1 => Ok((&pairs[0].0, &pairs[0].1)),
        _ => Err(form(format!("{what} is an object with one key"))),
    }
}

fn number(value: &Json, key: &str) -> Result<usize, Wrong> {
    let Some(Json::Str(text)) = value.get(key) else { return Err(form(format!("{key} is missing or not a string"))) };
    parse_exact_integer(text)
        .ok()
        .and_then(|number| usize::try_from(number).ok())
        .ok_or_else(|| form(format!("{key} is not a whole number from 0")))
}

fn action(value: &Json) -> Result<Action, Wrong> {
    let (kind, fields) = only(value, "an action")?;
    let other = match kind {
        "load" => "order",
        "return" => "plant",
        _ => return Err(form(format!("there is no action {kind:?}; use load or return"))),
    };
    if fields.keys().len() != 2 {
        return Err(form(format!("{kind} takes truck and {other}")));
    }
    let (truck, other) = (number(fields, "truck")?, number(fields, other)?);
    Ok(if kind == "load" { Action::Load { truck, order: other } } else { Action::Return { truck, plant: other } })
}

/// Whether a key beside a step's own two is about its time.
fn about_time(key: &str) -> bool {
    ["latency", "time", "second", "token", "took", "delay"].iter().any(|word| key.contains(word))
}

/// Reads one line.
///
/// # Errors
///
/// Why it is no request.
pub fn read(line: &str) -> Result<Request, Wrong> {
    let value = Json::parse(line).map_err(|error| form(format!("not one JSON value: {error}")))?;
    if let (Json::Obj(pairs), Some(Json::Arr(actions))) = (&value, value.get("step")) {
        if let Some((key, _)) = pairs.iter().find(|(key, _)| about_time(key)) {
            return Err(Wrong::TimeDeclared(key.clone()));
        }
        let thoughts = match value.get("thoughts") {
            None => None,
            Some(Json::Str(text)) => Some(text.clone()),
            Some(_) => return Err(form("thoughts is a string")),
        };
        if pairs.len() != 1 + usize::from(thoughts.is_some()) {
            return Err(form("a step may have thoughts beside it and nothing else"));
        }
        return Ok(Request::Step { actions: actions.iter().map(action).collect::<Result<_, _>>()?, thoughts });
    }
    match only(&value, "a request")? {
        ("reset", Json::Str(seed)) => parse_exact_integer(seed)
            .ok()
            .and_then(|seed| u64::try_from(seed).ok())
            .map(Request::Reset)
            .ok_or_else(|| form("reset takes a seed from 0 to 2^64 - 1")),
        _ => Err(form("a request is {\"reset\":\"SEED\"} or {\"step\":[ACTION, ...]}")),
    }
}

/// One step of a transcript that was played again.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Replayed {
    /// The second of the day at which the step was asked for.
    pub now: i64,
    /// What the step cost, in seconds.
    pub seconds: i64,
    /// The trucks whose loads were not sent any more, or nothing if the rules refused the step.
    pub lapsed: Option<Vec<usize>>,
}

/// Plays the requests of one day again: its steps, and the day as it ended. `clock` tells the seconds of an answer from
/// its tokens; the world's own is [`Pace::seconds`].
///
/// # Errors
///
/// The first line that is no request, a step before or after the day, or a second day.
pub fn replay<'a>(
    lines: impl IntoIterator<Item = &'a str>,
    pace: Pace,
    clock: impl Fn(i64) -> i64,
) -> Result<(Vec<Replayed>, Game), Wrong> {
    let mut lines = lines.into_iter();
    let first = lines.next().ok_or_else(|| form("there is no request"))?;
    let Request::Reset(seed) = read(first)? else { return Err(form("the first request starts a day")) };
    let mut game = Game::new(Day::new(seed).with_thinking(pace));
    let (mut going, mut steps) = (game.advance(), Vec::new());
    for line in lines {
        let Request::Step { actions, thoughts } = read(line)? else { return Err(form("there is a second day")) };
        if !going {
            return Err(form("there is a step after the day's end"));
        }
        let now = game.seen().now();
        let seconds = clock(tokens(&step(&actions)) + tokens(&thoughts.unwrap_or_default()));
        let lapsed = game.answer(&actions, seconds).ok();
        if lapsed.is_some() {
            going = game.advance();
        }
        steps.push(Replayed { now, seconds, lapsed });
    }
    Ok((steps, game))
}
