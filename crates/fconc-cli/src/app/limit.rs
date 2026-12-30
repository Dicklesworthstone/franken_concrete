//! The time limit of the commands that play many days or years (plan §30.6, BD-008).
//!
//! The registry gives such a command its seconds, and `--timeout-s` gives it others. The calculation itself knows no
//! clock: it asks its [`KernelCtl`] before each step. A command that is stopped gives no answer and no part of one, so
//! no answer ever depends on how fast a machine is. The browser's build has no clock, and there nothing is stopped.

use super::{CliError, VerbOutput};
use fconc_core::kernel::{CancelProbe, KernelCtl, WorkBudget};
use fconc_core::refusal::RefusalCode;
use fconc_wire::verbs::Verb;
use std::time::Duration;
#[cfg(not(target_family = "wasm"))]
use std::time::Instant;

/// The most seconds: a day.
const MOST: u64 = 86_400;

/// The moment at which a calculation is to stop.
#[cfg(not(target_family = "wasm"))]
struct Deadline(Instant);

#[cfg(not(target_family = "wasm"))]
impl Deadline {
    fn after(time: Duration) -> Self {
        Self(Instant::now() + time)
    }
}

#[cfg(not(target_family = "wasm"))]
impl CancelProbe for Deadline {
    fn should_stop(&self) -> bool {
        Instant::now() >= self.0
    }
}

/// Nothing stops a calculation here.
#[cfg(target_family = "wasm")]
struct Deadline;

#[cfg(target_family = "wasm")]
impl Deadline {
    fn after(_: Duration) -> Self {
        Self
    }
}

#[cfg(target_family = "wasm")]
impl CancelProbe for Deadline {
    fn should_stop(&self) -> bool {
        false
    }
}

/// The arguments without `--timeout-s`, and its seconds.
fn seconds(args: &[String]) -> Result<(Vec<String>, Option<u64>), CliError> {
    let (mut others, mut given) = (Vec::new(), None);
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let value = match word.strip_prefix("--timeout-s") {
            Some("") => words.next().map(String::as_str),
            Some(rest) if rest.starts_with('=') => Some(&rest[1..]),
            _ => {
                others.push(word.clone());
                continue;
            }
        };
        let digits = |text: &&str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
        let seconds = value.filter(digits).and_then(|text| text.parse().ok()).filter(|n| (1..=MOST).contains(n));
        let seconds = seconds.ok_or_else(|| {
            CliError::usage(format!("--timeout-s takes whole seconds from 1 to {MOST}, not {:?}", value.unwrap_or("")))
        })?;
        if given.replace(seconds).is_some() {
            return Err(CliError::usage("Option --timeout-s may be supplied only once"));
        }
    }
    if given.is_some() && cfg!(target_family = "wasm") {
        return Err(CliError::usage("This build has no clock, so it takes no --timeout-s"));
    }
    Ok((others, given))
}

/// The words of a command that is to be run again, with a whole day for its answer. The machine may be a slower one than
/// that which gave the first answer, and no answer in time is not another answer.
pub(super) fn patient(verb: Verb, args: &[String]) -> Result<Vec<String>, CliError> {
    if verb.spec().timeout_s.is_none() || cfg!(target_family = "wasm") {
        return Ok(args.to_vec());
    }
    let (mut args, _) = seconds(args)?;
    args.extend(["--timeout-s".to_owned(), MOST.to_string()]);
    Ok(args)
}

/// What a command does with its arguments and the control of its calculation.
type Work = fn(&[String], &KernelCtl<'_>) -> Result<VerbOutput, CliError>;

/// Runs `work` for as long as the registry or `--timeout-s` allows.
pub(super) fn within(verb: Verb, args: &[String], work: Work) -> Result<VerbOutput, CliError> {
    let (args, given) = seconds(args)?;
    let seconds = given.or(verb.spec().timeout_s).expect("the registry gives this command its seconds");
    let deadline = Deadline::after(Duration::from_secs(seconds));
    work(&args, &KernelCtl::new(WorkBudget::UNLIMITED, &deadline)).map_err(|mut error| {
        if error.code == Some(RefusalCode::ComputeBudgetExceeded) {
            error.what = format!(
                "There was no answer after {seconds} s, so the calculation was stopped, and no part of an answer is \
                 told. --timeout-s gives it more seconds, up to {MOST}."
            );
        }
        error
    })
}

#[cfg(test)]
mod tests {
    use super::super::{gym, gym_day, kiln_stock, kiln_year, mill, mill_bill};
    use super::*;
    use fconc_core::kernel::Never;

    fn words(line: &str) -> Vec<String> {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/");
        line.split_whitespace().map(|word| word.replace("@", folder)).collect()
    }

    /// No clock is needed to see that the commands count: with as many steps as they take, they answer as ever, and with
    /// one less they refuse and tell nothing else.
    #[test]
    fn a_command_needs_all_of_its_steps() {
        let cases: [(Work, &str, Option<u64>); 6] = [
            // Three days with two dispatchers.
            (gym::compare, "--days 3", Some(6)),
            // Ten days, and the one on which everything takes its mean time.
            (gym_day::run, "--input @gym/day.json --days 10", Some(11)),
            // Three ways to run a mill in the 8,760 hours of a year.
            (mill_bill::bill, "--input @mill/bill.json", Some(3 * 8760)),
            (mill::year, "", None),
            (kiln_year::year, "--input @kiln_year/cold_region.json", None),
            (kiln_stock::stock, "--input @kiln_stock/before_the_season.json", None),
        ];
        for (work, line, steps) in cases {
            let args = words(line);
            let free = KernelCtl::free();
            let answer = work(&args, &free).unwrap().to_json().encode();
            let took = free.done();
            assert!(steps.is_none_or(|steps| steps == took) && took > 5, "{line}: {took}");
            let with = |most| work(&args, &KernelCtl::new(WorkBudget::steps(most), &Never));
            assert_eq!(with(took).unwrap().to_json().encode(), answer, "{line}");
            let error = with(took - 1).unwrap_err();
            assert_eq!(
                (error.code, error.exit),
                (Some(RefusalCode::ComputeBudgetExceeded), 3),
                "{line}: {}",
                error.what
            );
        }
    }

    #[test]
    fn the_seconds_are_read_once_and_anywhere() {
        for line in ["--timeout-s 7 --days 3", "--days 3 --timeout-s 7", "--timeout-s=7 --days 3"] {
            let (others, given) = seconds(&words(line)).unwrap();
            assert_eq!((others, given), (words("--days 3"), Some(7)), "{line}");
        }
        assert_eq!(seconds(&words("--days 3 --timeout-seconds 7")).unwrap().0.len(), 4);
        assert_eq!(seconds(&words("--timeout-s 86400")).unwrap().1, Some(MOST));
        for line in ["", " 0", " 86401", " -1", " +7", " 7.5", " x", "=", " 99999999999999999999", " 7 --timeout-s 7"] {
            let error = seconds(&words(&format!("--timeout-s{line}"))).unwrap_err();
            assert_eq!((error.exit, error.code), (2, None), "{line:?}");
        }
    }

    #[test]
    fn a_replay_has_a_day() {
        for line in ["--days 3", "--days 3 --timeout-s 1"] {
            assert_eq!(patient(Verb::GymCompare, &words(line)).unwrap(), words("--days 3 --timeout-s 86400"), "{line}");
        }
        assert_eq!(patient(Verb::GymPlay, &words("--seed 3")).unwrap(), words("--seed 3"));
    }

    #[test]
    fn a_deadline_says_stop_when_its_time_is_over() {
        assert!(Deadline::after(Duration::ZERO).should_stop());
        assert!(!Deadline::after(Duration::from_secs(3600)).should_stop());
    }
}
