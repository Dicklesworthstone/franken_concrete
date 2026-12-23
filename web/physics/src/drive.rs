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

    /// The jerk for the next step on the way to the speed the lever asks for,
    /// slowing in time for the end stops.
    #[must_use]
    pub fn jerk(self, lever: f64, limits: Limits, ends: Option<[f64; 2]>, dt: f64) -> f64 {
        let mut goal = lever.clamp(-limits.speed, limits.speed);
        if let Some([low, high]) = ends {
            goal = goal.clamp(-limits.stops_in(self.at - low), limits.stops_in(high - self.at));
        }
        let short = goal - self.speed;
        // The gain that can still fall to nothing by the time the speed is right. A fifth of
        // the jerk is kept back, because the answer always comes one step late.
        let gain = short.signum() * (1.6 * limits.jerk * short.abs()).sqrt().min(limits.gain);
        ((gain - self.gain) / dt).clamp(-limits.jerk, limits.jerk)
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
}
