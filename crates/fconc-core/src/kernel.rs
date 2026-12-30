//! What a long calculation gets besides its inputs: how much work it may do, and a way to be told to stop (plan §30.6,
//! ADR-SUB-07).
//!
//! A calculation counts its own steps with [`KernelCtl::step`]: an hour of a mill's year, a day that is played. It never
//! reads a clock and knows no runtime. The program around it answers [`CancelProbe::should_stop`], from a clock or from
//! asupersync. A calculation that is stopped gives no answer at all, never a part of one, so whatever answer comes out
//! depends on the inputs alone.

use crate::refusal::RefusalCode;
use core::cell::Cell;
use core::fmt;

/// Asked before each step whether the calculation is to stop.
pub trait CancelProbe {
    /// Whether to stop now.
    fn should_stop(&self) -> bool;
}

/// Never asks a calculation to stop.
#[derive(Clone, Copy, Debug)]
pub struct Never;

impl CancelProbe for Never {
    fn should_stop(&self) -> bool {
        false
    }
}

/// The most steps that a calculation may do. It is the same on every machine, which a time limit is not.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorkBudget(u64);

impl WorkBudget {
    /// As many as it takes.
    pub const UNLIMITED: Self = Self(u64::MAX);

    /// At most so many.
    #[must_use]
    pub const fn steps(most: u64) -> Self {
        Self(most)
    }
}

/// The control of one calculation.
pub struct KernelCtl<'a> {
    budget: WorkBudget,
    cancel: &'a dyn CancelProbe,
    done: Cell<u64>,
}

impl<'a> KernelCtl<'a> {
    /// A budget of steps, and somebody who may stop it earlier.
    #[must_use]
    pub const fn new(budget: WorkBudget, cancel: &'a dyn CancelProbe) -> Self {
        Self { budget, cancel, done: Cell::new(0) }
    }

    /// Without any limit.
    #[must_use]
    pub const fn free() -> KernelCtl<'static> {
        KernelCtl::new(WorkBudget::UNLIMITED, &Never)
    }

    /// To be called before each step.
    ///
    /// # Errors
    /// [`Stopped`] if the budget is used up or the probe says so. The step is then not counted and must not be done.
    pub fn step(&self) -> Result<(), Stopped> {
        let done = self.done.get();
        if done >= self.budget.0 {
            return Err(Stopped { done, by: By::Budget });
        }
        if self.cancel.should_stop() {
            return Err(Stopped { done, by: By::Probe });
        }
        self.done.set(done + 1);
        Ok(())
    }

    /// The steps so far.
    #[must_use]
    pub fn done(&self) -> u64 {
        self.done.get()
    }
}

/// What ended a calculation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum By {
    /// Its steps were used up.
    Budget,
    /// The program around it wanted it to stop.
    Probe,
}

/// A calculation that was ended early.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stopped {
    /// The steps that it had done.
    pub done: u64,
    /// Why.
    pub by: By,
}

impl Stopped {
    /// 624, `ComputeBudgetExceeded`.
    #[must_use]
    pub const fn refusal_code(self) -> RefusalCode {
        RefusalCode::ComputeBudgetExceeded
    }
}

impl fmt::Display for Stopped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let why = match self.by {
            By::Budget => "its budget was used up",
            By::Probe => "it was told to stop",
        };
        write!(f, "the calculation ended after {} steps, because {why}", self.done)
    }
}

impl std::error::Error for Stopped {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Says yes from the given question on.
    struct After(Cell<u64>);

    impl CancelProbe for After {
        fn should_stop(&self) -> bool {
            let left = self.0.get();
            self.0.set(left.saturating_sub(1));
            left == 0
        }
    }

    fn sum(numbers: &[u64], ctl: &KernelCtl) -> Result<u64, Stopped> {
        numbers.iter().try_fold(0, |sum, number| ctl.step().map(|()| sum + number))
    }

    #[test]
    fn a_calculation_ends_at_its_budget_or_when_it_is_told_to() {
        let numbers = [3, 1, 4, 1, 5];
        let free = KernelCtl::free();
        assert_eq!((sum(&numbers, &free), free.done()), (Ok(14), 5));
        for most in [5, 6, u64::MAX] {
            assert_eq!(sum(&numbers, &KernelCtl::new(WorkBudget::steps(most), &Never)), Ok(14));
        }
        for done in 0..5 {
            let ctl = KernelCtl::new(WorkBudget::steps(done), &Never);
            assert_eq!(sum(&numbers, &ctl), Err(Stopped { done, by: By::Budget }));
            assert_eq!(ctl.done(), done);
            let told = After(Cell::new(done));
            let ctl = KernelCtl::new(WorkBudget::UNLIMITED, &told);
            assert_eq!(sum(&numbers, &ctl), Err(Stopped { done, by: By::Probe }));
        }
    }

    #[test]
    fn being_stopped_is_a_registered_refusal() {
        let stopped = Stopped { done: 312, by: By::Budget };
        assert_eq!((stopped.refusal_code().number(), stopped.refusal_code().exit()), (624, 3));
        assert_eq!(stopped.to_string(), "the calculation ended after 312 steps, because its budget was used up");
    }
}
