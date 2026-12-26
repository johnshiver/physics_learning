//! Exact 1D ideal-spring model for Lab 1.
//!
//! A cart of mass `m` moves on a frictionless track attached to an ideal
//! spring with constant `k`. Its signed displacement from equilibrium is `x`
//! in metres, with right positive. The equations of motion are
//! `dx/dt = v` and `dv/dt = -(k/m) * x`. With `omega = sqrt(k / m)`, the
//! exact solution evaluated here is:
//!
//! ```text
//! x(t) = x0 * cos(omega * t) + (v0 / omega) * sin(omega * t)
//! v(t) = v0 * cos(omega * t) - omega * x0 * sin(omega * t)
//! a(t) = -(k / m) * x(t)
//! ```
//!
//! This exact solution is the reference trajectory for Lab 2.

// ============================================================================
// LAB 1 PARAMETERS — edit these values to explore the model.
// ============================================================================

/// Cart mass, in kilograms.
pub const MASS_KG: f64 = 1.0;

/// Spring constant, in newtons per metre.
pub const SPRING_CONSTANT_N_PER_M: f64 = 4.0;

/// Starting displacement shared by every run, in metres from equilibrium.
pub const X0_M: f64 = 0.0;

/// Starting velocity of the right-moving run, in metres per second.
pub const V0_RIGHT_M_PER_S: f64 = 1.0;

/// Starting velocity of the left-moving run, in metres per second.
pub const V0_LEFT_M_PER_S: f64 = -1.0;

/// Starting velocity of the at-rest reference run, in metres per second.
pub const V0_REST_M_PER_S: f64 = 0.0;

/// First sampled time, in seconds.
pub const START_TIME_S: f64 = 0.0;

/// Last sampled time, in seconds.
pub const END_TIME_S: f64 = 8.0;

/// Spacing between samples, in seconds.
pub const SAMPLE_INTERVAL_S: f64 = 0.01;

// ============================================================================
// Model
// ============================================================================

/// The cart's position and velocity at `t = 0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartingState {
    /// Signed displacement from equilibrium, in metres.
    pub x_m: f64,
    /// Signed velocity, in metres per second.
    pub v_m_per_s: f64,
}

/// One exact-solution snapshot of the cart at a single time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Time, in seconds.
    pub time_s: f64,
    /// Signed displacement from equilibrium, in metres.
    pub x_m: f64,
    /// Signed velocity, in metres per second.
    pub v_m_per_s: f64,
    /// Signed acceleration, in metres per second squared.
    pub a_m_per_s2: f64,
}

/// The three runs that make up Lab 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    MovingRight,
    MovingLeft,
    AtRest,
}

impl RunKind {
    /// The runs in display order.
    pub const ALL: [RunKind; 3] = [RunKind::MovingRight, RunKind::MovingLeft, RunKind::AtRest];

    /// Short, stable identifier used in the report markup.
    pub const fn slug(self) -> &'static str {
        match self {
            RunKind::MovingRight => "right",
            RunKind::MovingLeft => "left",
            RunKind::AtRest => "rest",
        }
    }

    /// Human-readable run name.
    pub const fn label(self) -> &'static str {
        match self {
            RunKind::MovingRight => "Moving right",
            RunKind::MovingLeft => "Moving left",
            RunKind::AtRest => "At rest",
        }
    }
}

/// A starting state together with its sampled exact trajectory.
#[derive(Clone, Debug)]
pub struct Run {
    pub kind: RunKind,
    pub start: StartingState,
    pub samples: Vec<Sample>,
}

/// The ideal spring-cart model. All quantities are `f64` in SI units.
#[derive(Clone, Copy, Debug)]
pub struct SpringCartModel {
    pub mass_kg: f64,
    pub spring_constant_n_per_m: f64,
}

impl SpringCartModel {
    /// Create a model, checking that `m` and `k` are positive and finite.
    pub fn new(mass_kg: f64, spring_constant_n_per_m: f64) -> Self {
        assert!(
            mass_kg.is_finite() && mass_kg > 0.0,
            "mass must be a positive finite number, got {mass_kg}"
        );
        assert!(
            spring_constant_n_per_m.is_finite() && spring_constant_n_per_m > 0.0,
            "spring constant must be a positive finite number, got {spring_constant_n_per_m}"
        );
        Self {
            mass_kg,
            spring_constant_n_per_m,
        }
    }

    /// The model configured with the editable Lab 1 parameters.
    pub fn lab1() -> Self {
        Self::new(MASS_KG, SPRING_CONSTANT_N_PER_M)
    }

    /// Angular frequency `omega = sqrt(k / m)`, in radians per second.
    pub fn omega(&self) -> f64 {
        (self.spring_constant_n_per_m / self.mass_kg).sqrt()
    }

    /// Evaluate the exact solution at one time.
    pub fn state_at(&self, start: StartingState, time_s: f64) -> Sample {
        let omega = self.omega();
        let (sin, cos) = (omega * time_s).sin_cos();

        let x_m = start.x_m * cos + (start.v_m_per_s / omega) * sin;
        let v_m_per_s = start.v_m_per_s * cos - omega * start.x_m * sin;
        let a_m_per_s2 = -(self.spring_constant_n_per_m / self.mass_kg) * x_m;

        Sample {
            time_s,
            x_m,
            v_m_per_s,
            a_m_per_s2,
        }
    }

    /// Sample the exact solution from `start_time_s` to `end_time_s`.
    ///
    /// Sample `i` is evaluated at `start_time_s + i as f64 * sample_interval_s`,
    /// never by repeatedly adding the interval.
    pub fn trajectory(
        &self,
        start: StartingState,
        start_time_s: f64,
        end_time_s: f64,
        sample_interval_s: f64,
    ) -> Vec<Sample> {
        assert!(
            sample_interval_s.is_finite() && sample_interval_s > 0.0,
            "sample interval must be a positive finite number"
        );
        assert!(
            start_time_s.is_finite() && end_time_s.is_finite() && end_time_s >= start_time_s,
            "time window must be finite with end_time_s >= start_time_s"
        );

        let steps = ((end_time_s - start_time_s) / sample_interval_s).round() as usize;
        (0..=steps)
            .map(|i| {
                let time_s = start_time_s + i as f64 * sample_interval_s;
                self.state_at(start, time_s)
            })
            .collect()
    }

    /// Mechanical energy `E = 0.5 * m * v^2 + 0.5 * k * x^2`, in joules.
    pub fn energy_j(&self, sample: &Sample) -> f64 {
        0.5 * self.mass_kg * sample.v_m_per_s.powi(2)
            + 0.5 * self.spring_constant_n_per_m * sample.x_m.powi(2)
    }

    /// First time after `t = 0` at which `v(t) = 0`, if the cart ever moves.
    ///
    /// With `v(t) = v0 cos(omega t) - omega x0 sin(omega t)`, the velocity is
    /// zero when `omega t + phase = pi/2 + n pi`, where
    /// `phase = atan2(omega x0, v0)`. For the Lab 1 runs (`x0 = 0`) this is
    /// simply the quarter period `pi / (2 omega)`.
    pub fn first_turnaround_time_s(&self, start: StartingState) -> Option<f64> {
        let omega = self.omega();
        let speed_amplitude = start.v_m_per_s.hypot(omega * start.x_m);
        if speed_amplitude == 0.0 {
            return None;
        }

        let phase = (omega * start.x_m).atan2(start.v_m_per_s);
        let mut angle = (std::f64::consts::FRAC_PI_2 - phase).rem_euclid(std::f64::consts::PI);
        if angle == 0.0 {
            angle = std::f64::consts::PI;
        }
        Some(angle / omega)
    }
}

/// Starting state for one of the three Lab 1 runs.
pub fn lab1_start(kind: RunKind) -> StartingState {
    let v_m_per_s = match kind {
        RunKind::MovingRight => V0_RIGHT_M_PER_S,
        RunKind::MovingLeft => V0_LEFT_M_PER_S,
        RunKind::AtRest => V0_REST_M_PER_S,
    };
    StartingState {
        x_m: X0_M,
        v_m_per_s,
    }
}

/// Build the three Lab 1 runs using the current parameters.
pub fn lab1_runs(model: &SpringCartModel) -> Vec<Run> {
    RunKind::ALL
        .into_iter()
        .map(|kind| {
            let start = lab1_start(kind);
            let samples = model.trajectory(start, START_TIME_S, END_TIME_S, SAMPLE_INTERVAL_S);
            Run {
                kind,
                start,
                samples,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    const TOLERANCE: f64 = 1e-12;

    fn test_runs() -> (SpringCartModel, Vec<Run>) {
        let model = SpringCartModel::lab1();
        let runs = lab1_runs(&model);
        (model, runs)
    }

    fn run(runs: &[Run], kind: RunKind) -> &Run {
        runs.iter()
            .find(|run| run.kind == kind)
            .expect("Lab 1 must include every run kind")
    }

    #[test]
    fn starting_values_match_the_lab_parameters() {
        let (model, runs) = test_runs();

        assert_eq!(runs.len(), 3);
        assert_eq!(model.mass_kg, 1.0);
        assert_eq!(model.spring_constant_n_per_m, 4.0);
        assert_eq!(model.omega(), 2.0);
        assert!((model.omega() - 2.0).abs() < TOLERANCE);

        let expected = [
            (RunKind::MovingRight, 0.0, 1.0),
            (RunKind::MovingLeft, 0.0, -1.0),
            (RunKind::AtRest, 0.0, 0.0),
        ];

        for (kind, x0, v0) in expected {
            let first = run(&runs, kind)
                .samples
                .first()
                .expect("every run must have samples");
            assert_eq!(
                first.time_s,
                START_TIME_S,
                "{} run start time",
                kind.label()
            );
            assert_eq!(first.x_m, x0, "{} run x(0)", kind.label());
            assert_eq!(first.v_m_per_s, v0, "{} run v(0)", kind.label());
            assert_eq!(
                first.a_m_per_s2,
                0.0,
                "{} run a(0) = -(k/m)x(0)",
                kind.label()
            );
        }
    }

    #[test]
    fn moving_runs_are_exact_reflections_of_each_other() {
        let (_, runs) = test_runs();
        let right = run(&runs, RunKind::MovingRight);
        let left = run(&runs, RunKind::MovingLeft);

        assert_eq!(right.samples.len(), left.samples.len());

        for (r, l) in right.samples.iter().zip(&left.samples) {
            assert_eq!(r.time_s, l.time_s);
            assert!(
                (r.x_m + l.x_m).abs() < TOLERANCE,
                "x- is not -x+ at t = {} s",
                r.time_s
            );
            assert!(
                (r.v_m_per_s + l.v_m_per_s).abs() < TOLERANCE,
                "v- is not -v+ at t = {} s",
                r.time_s
            );
            assert!(
                (r.a_m_per_s2 + l.a_m_per_s2).abs() < TOLERANCE,
                "a- is not -a+ at t = {} s",
                r.time_s
            );
        }
    }

    #[test]
    fn equilibrium_run_stays_exactly_at_rest() {
        let (_, runs) = test_runs();
        let rest = run(&runs, RunKind::AtRest);

        assert!(!rest.samples.is_empty());
        for sample in &rest.samples {
            assert_eq!(
                sample.x_m, 0.0,
                "x must be exactly zero at t = {} s",
                sample.time_s
            );
            assert_eq!(
                sample.v_m_per_s, 0.0,
                "v must be exactly zero at t = {} s",
                sample.time_s
            );
            assert_eq!(
                sample.a_m_per_s2, 0.0,
                "a must be exactly zero at t = {} s",
                sample.time_s
            );
        }
    }

    #[test]
    fn moving_runs_keep_energy_close_to_half_a_joule() {
        let (model, runs) = test_runs();
        let expected_j = 0.5 * model.mass_kg * V0_RIGHT_M_PER_S.powi(2)
            + 0.5 * model.spring_constant_n_per_m * X0_M.powi(2);
        assert!(
            (expected_j - 0.5).abs() < TOLERANCE,
            "this lab expects a moving-run energy of 0.5 J, got {expected_j} J"
        );

        for kind in [RunKind::MovingRight, RunKind::MovingLeft] {
            let moving = run(&runs, kind);
            let max_error_j = moving
                .samples
                .iter()
                .map(|sample| (model.energy_j(sample) - 0.5).abs())
                .fold(0.0_f64, f64::max);
            assert!(
                max_error_j < TOLERANCE,
                "{} run energy drifted from 0.5 J by {max_error_j:e} J",
                kind.label()
            );
        }
    }

    #[test]
    fn sampling_uses_index_times_and_includes_both_endpoints() {
        let (_, runs) = test_runs();

        for run in &runs {
            assert_eq!(run.samples.len(), 801);
            for (i, sample) in run.samples.iter().enumerate() {
                let expected_time = START_TIME_S + i as f64 * SAMPLE_INTERVAL_S;
                assert_eq!(sample.time_s, expected_time);
            }
            assert!((run.samples.last().unwrap().time_s - END_TIME_S).abs() < TOLERANCE);
        }
    }

    #[test]
    fn both_moving_runs_turn_around_at_the_shared_quarter_period() {
        let model = SpringCartModel::lab1();
        let and_rest = lab1_start(RunKind::AtRest);
        let expected = FRAC_PI_2 / model.omega();
        let right = model
            .first_turnaround_time_s(lab1_start(RunKind::MovingRight))
            .expect("the right-moving run must turn around");
        let left = model
            .first_turnaround_time_s(lab1_start(RunKind::MovingLeft))
            .expect("the left-moving run must turn around");

        assert!((right - expected).abs() < TOLERANCE);
        assert!((left - expected).abs() < TOLERANCE);
        assert!((right - left).abs() < TOLERANCE);
        assert_eq!(model.first_turnaround_time_s(and_rest), None);
    }
}
