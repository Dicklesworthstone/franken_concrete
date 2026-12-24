//! A motor or a cylinder that follows its lever with limited speed,
//! acceleration and jerk. Ours; the crane and the pump boom move by it.

/// What one drive can do: speed, acceleration and jerk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub speed: f64,
    pub gain: f64,
    pub jerk: f64,
}

impl Limits {
    /// The speed that still stops in this much room at three quarters of the brakes.
    #[must_use]
    pub fn stops_in(&self, room: f64) -> f64 {
        let gain = 0.75 * self.gain;
        let reach = 0.5 * gain * gain / self.jerk;
        (reach * reach + 2.0 * gain * room.max(0.0)).sqrt() - reach
    }
}

/// Place, speed and acceleration of one drive.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Drive {
    pub at: f64,
    pub speed: f64,
    pub gain: f64,
}

impl Drive {
    #[must_use]
    pub fn still(at: f64) -> Self {
        Self {
            at,
            ..Self::default()
        }
    }

    /// The same drive after `t` seconds of steady jerk.
    #[must_use]
    pub fn after(self, t: f64, jerk: f64) -> Self {
        Self {
            at: self.at + t * (self.speed + t * (0.5 * self.gain + t * jerk / 6.0)),
            speed: self.speed + t * (self.gain + 0.5 * t * jerk),
            gain: self.gain + t * jerk,
        }
    }

    /// The jerk for the next step on the way to the speed the lever asks for. It is
    /// never one after which the drive could not stop before the ends of its travel
    /// on three quarters of its brakes, whatever the lever does.
    #[must_use]
    pub fn jerk(self, lever: f64, limits: Limits, ends: Option<[f64; 2]>, dt: f64) -> f64 {
        let short = lever.clamp(-limits.speed, limits.speed) - self.speed;
        // The gain that can still fall to nothing by the time the speed is right. A fifth of
        // the jerk is kept back, because the answer always comes one step late.
        let gain = short.signum() * (1.6 * limits.jerk * short.abs()).sqrt().min(limits.gain);
        let wanted = ((gain - self.gain) / dt).clamp(-limits.jerk, limits.jerk);
        let Some([low, high]) = ends else {
            return wanted;
        };
        let back = Self {
            at: -self.at,
            speed: -self.speed,
            gain: -self.gain,
        };
        -back.before(-low, -self.before(high, wanted, limits, dt), limits, dt)
    }

    /// As much of the `wanted` jerk as still lets the drive stop short of `end`.
    fn before(self, end: f64, wanted: f64, limits: Limits, dt: f64) -> f64 {
        let brakes = Limits {
            gain: 0.75 * limits.gain,
            jerk: 0.75 * limits.jerk,
            ..limits
        };
        let fits = |jerk: f64| {
            let next = self.after(dt, jerk);
            next.at + next.stopping(brakes) <= end
        };
        let mut low = ((-limits.gain - self.gain) / dt).max(-limits.jerk);
        if wanted <= low || fits(wanted) {
            return wanted;
        }
        let mut high = wanted;
        for _ in 0..30 {
            let middle = 0.5 * (low + high);
            if fits(middle) {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    }

    /// How far forward the drive still goes if from now on it brakes as hard as
    /// `limits` let it and eases off in time to stand still.
    fn stopping(self, limits: Limits) -> f64 {
        let from = Self { at: 0.0, ..self };
        let braked = 0.5 * self.gain * self.gain;
        // Braking hard enough already: all that is left is to ease off, and the speed is gone first.
        if self.gain < 0.0 && limits.jerk * self.speed <= braked {
            if self.speed <= 0.0 {
                return 0.0;
            }
            let ease = (2.0 * (braked - limits.jerk * self.speed)).sqrt();
            return from.after((-self.gain - ease) / limits.jerk, limits.jerk).at;
        }
        // The brakes go on until as much speed is left as easing off takes away.
        let square = limits.jerk * self.speed + braked;
        if square <= 0.0 {
            return 0.0;
        }
        let peak = square.sqrt().min(limits.gain).max(-self.gain);
        let on = from.after((self.gain + peak) / limits.jerk, -limits.jerk);
        let hold = (on.speed - 0.5 * peak * peak / limits.jerk).max(0.0) / peak;
        on.after(hold, 0.0).after(peak / limits.jerk, limits.jerk).at
    }

    /// The lever that brings the drive to `goal` and stops it there.
    #[must_use]
    pub fn towards(self, goal: f64, limits: Limits) -> f64 {
        let way = goal - self.at;
        way.signum() * limits.stops_in(way.abs()).min(2.0 * way.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every move stays inside its limits, ends where it was sent and does not
    /// run past it by more than a hair.
    #[test]
    fn a_drive_goes_where_it_is_sent() {
        let limits = Limits {
            speed: 0.1,
            gain: 0.05,
            jerk: 0.2,
        };
        let dt = 1.0 / 240.0;
        for way in [1.3, -0.2, 0.004] {
            let mut d = Drive::still(0.0);
            let mut far = 0.0_f64;
            for _ in 0..(40.0 / dt) as usize {
                let jerk = d.jerk(d.towards(way, limits), limits, None, dt);
                assert!(jerk.abs() <= limits.jerk);
                d = d.after(dt, jerk);
                far = far.max(d.at * way.signum());
                assert!(d.speed.abs() <= limits.speed * 1.001 && d.gain.abs() <= limits.gain * 1.001);
            }
            println!("sent {way}: stands at {:.6}, went {:.6}", d.at, far);
            assert!((d.at - way).abs() < 1e-4);
            assert!(far - way.abs() < 0.01 * way.abs() + 1e-4);
        }
    }

    /// Run at either end from anywhere, with a steady hand or one that lets go and
    /// grabs again, no drive passes the end. A steady hand brings it there and leaves
    /// it there, in little more than the least time that any drive with these
    /// limits needs from rest to rest.
    #[test]
    fn no_run_up_passes_an_end() {
        let winch = Limits {
            speed: 1.6,
            gain: 0.35,
            jerk: 0.7,
        };
        let ram = Limits {
            speed: 0.0268,
            gain: 0.0223,
            jerk: 0.0744,
        };
        for (limits, span, dt) in [(winch, 30.0, 1.0 / 480.0), (ram, 1.6, 1.0 / 240.0)] {
            let (mut most, mut latest) = (f64::NEG_INFINITY, 0.0_f64);
            for k in 0..58 {
                let room = 0.0005 * span * 1.14_f64.powi(k);
                let least = (room / limits.speed)
                    .max(2.0 * (room / limits.gain).sqrt())
                    .max((32.0 * room / limits.jerk).cbrt());
                for (way, steady) in [(1.0, true), (-1.0, true), (1.0, false), (-1.0, false)] {
                    let ends = if way > 0.0 { [room - span, room] } else { [-room, span - room] };
                    let mut d = Drive::still(0.0);
                    let mut came = None;
                    for n in 0..((2.0 * least + 5.0) / dt) as usize {
                        let t = n as f64 * dt;
                        let hand = if steady || (1.3 * t) as usize % 3 != 1 { 9.0 } else { -4.0 };
                        d = d.after(dt, d.jerk(way * hand, limits, Some(ends), dt));
                        most = most.max(way * d.at - room);
                        assert!(d.speed.abs() <= limits.speed * 1.001 && d.gain.abs() <= limits.gain * 1.001);
                        if came.is_none() && way * d.at > 0.995 * room {
                            came = Some(t);
                        }
                    }
                    if steady {
                        assert!((way * d.at - room).abs() < 1e-6, "{room} m away it stands at {}", d.at);
                        latest = latest.max(came.unwrap() / least);
                    }
                }
            }
            println!("{:.1e} m past an end at most; there in {latest:.2} of the least time", most);
            assert!(most < 1e-9);
            assert!(latest < 1.35, "{latest}");
        }
    }
}
