//! Self-contained HTML report for Lab 1.
//!
//! Every trajectory, table entry, and plot point in the report is computed by
//! Rust from the model in `crate::model`. The output is one HTML file with
//! inline CSS and inline SVG, so it opens directly as a local file.

use crate::model::{
    Run, RunKind, Sample, SpringCartModel, END_TIME_S, SAMPLE_INTERVAL_S, START_TIME_S, X0_M,
};
use std::f64::consts::TAU;
use std::fmt::Write;

// Shared SVG canvas geometry, in SVG user units. Both plots use these exact
// values so their time axes line up pixel for pixel.
const SVG_W: f64 = 960.0;
const SVG_H: f64 = 396.0;
const PLOT_L: f64 = 86.0;
const PLOT_R: f64 = 30.0;
const PLOT_T: f64 = 40.0;
const PLOT_B: f64 = 326.0;
const PLOT_W: f64 = SVG_W - PLOT_L - PLOT_R;
const PLOT_H: f64 = PLOT_B - PLOT_T;

// Interactive studio settings. Rust precomputes the exact cosine/sine basis
// for every (mass, spring) pair below, then embeds it in the report. The
// browser combines those Rust-generated samples with the chosen x0 and v0.
const STUDIO_X0_MIN: f64 = -0.5;
const STUDIO_X0_MAX: f64 = 0.5;
const STUDIO_X0_STEP: f64 = 0.05;
const STUDIO_V0_MIN: f64 = -1.5;
const STUDIO_V0_MAX: f64 = 1.5;
const STUDIO_V0_STEP: f64 = 0.1;
const STUDIO_MASS_VALUES: [f64; 5] = [0.5, 0.75, 1.0, 1.25, 1.5];
const STUDIO_SPRING_VALUES: [f64; 9] = [2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0];

#[derive(Clone, Copy)]
struct StudioPreset {
    id: &'static str,
    label: &'static str,
    x0: f64,
    v0: f64,
    mass: f64,
    spring: f64,
}

const STUDIO_PRESETS: [StudioPreset; 4] = [
    StudioPreset {
        id: "right",
        label: "Right +1 m/s",
        x0: 0.0,
        v0: 1.0,
        mass: 1.0,
        spring: 4.0,
    },
    StudioPreset {
        id: "left",
        label: "Left −1 m/s",
        x0: 0.0,
        v0: -1.0,
        mass: 1.0,
        spring: 4.0,
    },
    StudioPreset {
        id: "rest",
        label: "At rest",
        x0: 0.0,
        v0: 0.0,
        mass: 1.0,
        spring: 4.0,
    },
    StudioPreset {
        id: "release",
        label: "Released at +0.4 m",
        x0: 0.4,
        v0: 0.0,
        mass: 1.0,
        spring: 4.0,
    },
];

#[derive(Clone, Copy)]
enum PlotQuantity {
    Position,
    Velocity,
}

impl PlotQuantity {
    fn value(self, sample: &Sample) -> f64 {
        match self {
            PlotQuantity::Position => sample.x_m,
            PlotQuantity::Velocity => sample.v_m_per_s,
        }
    }

    fn aria_id(self) -> &'static str {
        match self {
            PlotQuantity::Position => "position-plot",
            PlotQuantity::Velocity => "velocity-plot",
        }
    }

    fn aria_title(self) -> &'static str {
        match self {
            PlotQuantity::Position => "Position x(t) of the spring cart",
            PlotQuantity::Velocity => "Signed velocity v(t) of the spring cart",
        }
    }

    fn y_axis_label(self) -> &'static str {
        match self {
            PlotQuantity::Position => "x (m)",
            PlotQuantity::Velocity => "v (m/s)",
        }
    }

    fn show_plus_ticks(self) -> bool {
        matches!(self, PlotQuantity::Velocity)
    }

    fn axis_name(self) -> &'static str {
        match self {
            PlotQuantity::Position => "position x(t) in metres",
            PlotQuantity::Velocity => "signed velocity v(t) in metres per second",
        }
    }
}

/// Render the complete standalone Lab 1 report.
pub fn render_report(model: &SpringCartModel, runs: &[Run]) -> String {
    let omega = model.omega();
    let period_s = TAU / omega;
    let sample_count = runs.first().map_or(0, |run| run.samples.len());
    let sample_rule = sample_time_formula();
    let turnaround_s = runs
        .iter()
        .find(|run| run.kind == RunKind::MovingRight)
        .and_then(|run| model.first_turnaround_time_s(run.start));

    let mut html = String::with_capacity(1_200_000);
    html.push_str(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light">
<meta name="description" content="Physics through Rust, Lab 1: how a spring cart's initial position and velocity shape its exact motion.">
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='14' fill='%2313272d'/%3E%3Cpath d='M10 32h10l5-12 7 24 7-24 7 24 5-12h7' fill='none' stroke='%23f1c58a' stroke-width='4' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E">
<title>Lab 1 · Spring cart — Physics through Rust</title>
"#,
    );
    html.push_str(STYLE);
    html.push_str(crate::review::STYLE);
    html.push_str("</head>\n<body>\n");

    let _ = write!(
        html,
        r#"<header class="hero">
  <div class="wrap">
    <div class="topline">
      <span class="brand"><svg class="brand-icon" viewBox="0 0 38 16" aria-hidden="true"><path d="M1 8h6l2.2-5 3 10 3-10 3 10 3-10 2.2 5H37" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>Physics through Rust</span>
      <div class="topline-actions">
        <a class="course-link" href="index.html"><span aria-hidden="true">←</span> Course contents</a>
        <span class="lab-id">Lab 01 · Spring cart</span>
      </div>
    </div>
    <div class="hero-grid">
      <div class="hero-copy">
        <p class="eyebrow">Interactive ideal spring · Frictionless 1D track</p>
        <h1>One spring cart.<span>Three starting velocities.</span></h1>
        <p class="lede">Play with where the cart starts, how fast it moves, and how stiff the spring is. Drag a slider, press play, and watch the exact solution drive the cart—no numerical stepping involved.</p>
      </div>
      <div class="hero-facts" role="list" aria-label="Lab at a glance">
        <div class="hero-fact" role="listitem"><span class="fact-value">{omega:.2} <small>rad/s</small></span><span class="fact-label">angular frequency, ω</span></div>
        <div class="hero-fact" role="listitem"><span class="fact-value">{period_s:.3} <small>s</small></span><span class="fact-label">period, T</span></div>
        <div class="hero-fact" role="listitem"><span class="fact-value">{sample_count} <small>points</small></span><span class="fact-label">samples in every run</span></div>
      </div>
    </div>
  </div>
</header>
"#,
        omega = omega,
        period_s = period_s,
        sample_count = sample_count,
    );

    html.push_str("<main class=\"wrap\">\n");
    html.push_str(&render_studio());
    html.push_str(
        r#"  <section class="inquiry" aria-labelledby="inquiry-title">
    <div class="inquiry-mark" aria-hidden="true">?</div>
    <div>
      <p class="section-kicker">Pause and predict</p>
      <h2 id="inquiry-title">Do the moving runs reach their first turnaround at the same time? What happens in the run that starts at rest?</h2>
      <p class="inquiry-hint"><strong>Try it above, then check below:</strong> use the sandbox to test your idea, then look for where <span class="inline-math">v(t)</span> crosses zero, where <span class="inline-math">x(t)</span> turns around, and what the third reference run does across the whole window.</p>
    </div>
  </section>
"#,
    );

    html.push_str("<section class=\"workspace\" aria-label=\"Lab setup and trajectories\">\n");
    html.push_str(&render_setup(model, runs, &sample_rule, sample_count));
    html.push_str("<div class=\"plot-column\">\n<h2 class=\"sr-only\">Trajectory plots</h2>\n");
    html.push_str(&render_legend(runs));
    html.push_str(&render_plots(model, runs, turnaround_s));
    html.push_str("</div>\n</section>\n");

    html.push_str(&render_debrief(model, runs, turnaround_s));
    html.push_str(LESSON_HTML);

    html.push_str(
        r#"</main>
<footer class="footer">
  <div class="wrap footer-inner">
    <span><strong>Physics through Rust</strong> · Lab 1</span>
    <span>Self-contained HTML, generated by <code>cargo run</code></span>
  </div>
</footer>
<script id="lab-data" type="application/json">
"#,
    );
    html.push_str(&studio_data_json());
    html.push_str("\n</script>\n<script>\n");
    html.push_str(STUDIO_SCRIPT);
    html.push_str("\n</script>\n");
    html.push_str(crate::review::MARKUP);
    html.push_str("\n<script>\n");
    html.push_str(crate::review::SCRIPT);
    html.push_str("\n</script>\n</body>\n</html>\n");

    html
}

fn render_setup(
    model: &SpringCartModel,
    runs: &[Run],
    sample_rule: &str,
    sample_count: usize,
) -> String {
    let omega = model.omega();
    let period_s = TAU / omega;
    let mass = format!("{:.2}", model.mass_kg);
    let spring = format!("{:.2}", model.spring_constant_n_per_m);
    let window = format!(
        "{}–{}",
        trim_number(START_TIME_S, 4),
        trim_number(END_TIME_S, 4)
    );
    let spacing = trim_number(SAMPLE_INTERVAL_S, 6);

    let mut out = String::new();
    let _ = write!(
        out,
        r#"<aside class="panel setup" aria-labelledby="setup-title">
  <p class="section-kicker setup-kicker">Reference setup</p>
  <h2 id="setup-title">Starting parameters</h2>
  <p class="setup-lede">Right is positive. <span class="inline-math">x</span> is the signed displacement from the spring’s equilibrium position.</p>
  <dl class="param-grid">
    <div class="param"><dt>Cart mass <span class="sym">m</span></dt><dd>{mass}<span class="unit">kg</span></dd></div>
    <div class="param"><dt>Spring constant <span class="sym">k</span></dt><dd>{spring}<span class="unit">N/m</span></dd></div>
    <div class="param"><dt>Angular frequency <span class="sym">ω</span></dt><dd>{omega:.2}<span class="unit">rad/s</span></dd></div>
    <div class="param"><dt>Period <span class="sym">T</span></dt><dd>{period_s:.3}<span class="unit">s</span></dd></div>
    <div class="param"><dt>Time window</dt><dd>{window}<span class="unit">s</span></dd></div>
    <div class="param"><dt>Sample spacing</dt><dd>{spacing}<span class="unit">s</span></dd></div>
  </dl>
  <p class="sample-note"><strong>{sample_count} samples</strong> per run. Sample <span class="inline-math">i</span> uses <code>{sample_rule}</code>.</p>
  <div class="table-heading">
    <h3 id="start-values-title">At t = 0</h3>
    <span>right positive</span>
  </div>
  <div class="table-wrap">
    <table class="start-table" aria-labelledby="start-values-title">
      <thead>
        <tr>
          <th scope="col">Run</th>
          <th scope="col"><span class="inline-math">x(0)</span><span class="unit">m</span></th>
          <th scope="col"><span class="inline-math">v(0)</span><span class="unit">m/s</span></th>
          <th scope="col"><span class="inline-math">a(0)</span><span class="unit">m/s²</span></th>
        </tr>
      </thead>
      <tbody>
"#,
        mass = mass,
        spring = spring,
        omega = omega,
        period_s = period_s,
        window = window,
        spacing = spacing,
        sample_count = sample_count,
        sample_rule = sample_rule,
    );

    for run in runs {
        let first = run
            .samples
            .first()
            .expect("a run always has at least one sample");
        let x0 = format_decimal(run.start.x_m, 2, false);
        let v0 = format_decimal(run.start.v_m_per_s, 2, true);
        let a0 = format_decimal(first.a_m_per_s2, 2, false);
        let _ = writeln!(
            out,
            r#"        <tr>
          <th scope="row">{}<span>{}</span></th>
          <td>{x0}</td>
          <td>{v0}</td>
          <td>{a0}</td>
        </tr>"#,
            swatch_svg(run.kind, 30),
            run.kind.label(),
        );
    }

    let initial_note = if X0_M == 0.0 {
        "Every run starts at equilibrium, so the spring is unstretched at t = 0 and a(0) = 0. Acceleration is listed for the starting instant only."
    } else {
        "Acceleration is evaluated at the starting instant; it changes as soon as x moves away from equilibrium."
    };

    let _ = write!(
        out,
        r#"      </tbody>
    </table>
  </div>
  <p class="setup-foot"><strong>Initial acceleration:</strong> {initial_note}</p>
</aside>
"#,
        initial_note = initial_note,
    );

    out
}

fn render_legend(runs: &[Run]) -> String {
    let mut out = String::new();
    out.push_str(r#"<div class="legend" role="group" aria-label="Run styles">"#);
    out.push_str(r#"<span class="legend-heading">Legend</span>"#);

    for run in runs {
        let v0 = format_decimal(run.start.v_m_per_s, 2, true);
        let _ = write!(
            out,
            r#"<span class="legend-item">{swatch}<span><strong>{label}</strong><span class="legend-value">v<sub>0</sub> = {v0} m/s</span></span></span>"#,
            swatch = swatch_svg(run.kind, 46),
            label = run.kind.label(),
            v0 = v0,
        );
    }

    out.push_str("</div>\n");
    out
}

fn render_plots(model: &SpringCartModel, runs: &[Run], turnaround_s: Option<f64>) -> String {
    let guide_note = match turnaround_s {
        Some(t) => format!(
            "The dashed vertical guide marks the first exact turnaround of both moving runs at t ≈ {t:.3} s."
        ),
        None => String::new(),
    };
    let note = format!(
        "Reference runs use m = {mass:.2} kg and k = {spring:.2} N/m. Both panels share one time axis ({start}–{end} s) and the same sample times. {guide_note}",
        mass = model.mass_kg,
        spring = model.spring_constant_n_per_m,
        start = trim_number(START_TIME_S, 4),
        end = trim_number(END_TIME_S, 4),
    );

    let position_svg = render_plot_svg(runs, PlotQuantity::Position, turnaround_s);
    let velocity_svg = render_plot_svg(runs, PlotQuantity::Velocity, turnaround_s);

    format!(
        r#"<p class="scroll-hint">Swipe a plot sideways to see the full time axis.</p>
<figure class="plot-card">
  <figcaption class="plot-head">
    <div class="plot-title"><span class="plot-letter" aria-hidden="true">A</span><h3>Position, <span class="math">x(t)</span></h3></div>
    <span class="plot-meta">metres (m) against seconds (s)</span>
  </figcaption>
  <div class="plot-scroll">
{position_svg}
  </div>
</figure>
<figure class="plot-card">
  <figcaption class="plot-head">
    <div class="plot-title"><span class="plot-letter" aria-hidden="true">B</span><h3>Signed velocity, <span class="math">v(t)</span></h3></div>
    <span class="plot-meta">metres per second (m/s) against seconds (s)</span>
  </figcaption>
  <div class="plot-scroll">
{velocity_svg}
  </div>
</figure>
<p class="plot-note"><svg class="note-icon" width="20" height="20" viewBox="0 0 20 20" aria-hidden="true"><line x1="10" y1="2" x2="10" y2="18"/></svg><span>{note}</span></p>
"#,
        position_svg = position_svg,
        velocity_svg = velocity_svg,
        note = note,
    )
}

fn render_plot_svg(runs: &[Run], quantity: PlotQuantity, turnaround_s: Option<f64>) -> String {
    let view_w = SVG_W;
    let view_h = SVG_H;
    let left = PLOT_L;
    let top = PLOT_T;
    let bottom = PLOT_B;
    let plot_w = PLOT_W;
    let plot_h = PLOT_H;
    let right_edge = left + plot_w;

    let mut t_min = runs
        .iter()
        .filter_map(|run| run.samples.first())
        .map(|sample| sample.time_s)
        .fold(f64::INFINITY, f64::min);
    let mut t_max = runs
        .iter()
        .filter_map(|run| run.samples.last())
        .map(|sample| sample.time_s)
        .fold(f64::NEG_INFINITY, f64::max);
    if !(t_min.is_finite() && t_max.is_finite() && t_max > t_min) {
        t_min = START_TIME_S;
        t_max = END_TIME_S;
    }
    let duration = t_max - t_min;

    // Scale the vertical axis to a clean value just above the sampled data,
    // then add 20% headroom. The default lab gives limits of +/-0.6 m for
    // position and +/-1.2 m/s for velocity, with ticks at 0.25 m and 0.5 m/s.
    let max_abs = runs
        .iter()
        .flat_map(|run| run.samples.iter())
        .map(|sample| quantity.value(sample).abs())
        .fold(0.0_f64, f64::max);
    let scale = if max_abs > 0.0 {
        nice_ceiling(max_abs)
    } else {
        1.0
    };
    let y_limit = scale * 1.2;
    let y_step = scale / 2.0;
    let y_ticks: Vec<f64> = (-2..=2).map(|k| k as f64 * y_step).collect();
    let y_decimals = decimals_for_step(y_step).max(1);

    // Aim for about eight intervals across the time window.
    let time_step = nice_ceiling(duration / 8.0);
    let time_ticks = axis_ticks(t_min, t_max, time_step);

    let map_x = |time: f64| left + ((time - t_min) / duration) * plot_w;
    let map_y = |value: f64| top + ((y_limit - value) / (2.0 * y_limit)) * plot_h;

    let desc = match turnaround_s {
        Some(t) => format!(
            "Line plot of {} from {} to {} seconds. The moving-right run is solid, the moving-left run is dashed, and the at-rest run is dotted. A vertical dashed guide marks the first turnaround of both moving runs at about {:.3} seconds.",
            quantity.axis_name(),
            trim_number(t_min, 3),
            trim_number(t_max, 3),
            t,
        ),
        None => format!(
            "Line plot of {} from {} to {} seconds. The moving-right run is solid, the moving-left run is dashed, and the at-rest run is dotted.",
            quantity.axis_name(),
            trim_number(t_min, 3),
            trim_number(t_max, 3),
        ),
    };
    let aria_id = quantity.aria_id();

    let mut out = String::with_capacity(12 * 1024);
    let _ = writeln!(
        out,
        r#"<svg class="plot-svg" viewBox="0 0 {view_w} {view_h}" role="img" aria-labelledby="{aria_id}-title {aria_id}-desc" preserveAspectRatio="xMidYMid meet">"#
    );
    let _ = writeln!(
        out,
        r#"  <title id="{aria_id}-title">{title}</title>"#,
        title = quantity.aria_title()
    );
    let _ = writeln!(out, r#"  <desc id="{aria_id}-desc">{desc}</desc>"#);
    let _ = writeln!(
        out,
        r#"  <rect class="plot-bg" x="{left:.1}" y="{top:.1}" width="{plot_w:.1}" height="{plot_h:.1}" rx="5"/>"#
    );

    // Grid: vertical lines at each time tick, horizontal lines at each value tick.
    out.push_str("  <g aria-hidden=\"true\">\n");
    for tick in &time_ticks {
        let x = map_x(*tick);
        let _ = writeln!(
            out,
            r#"    <line class="grid-line" x1="{x:.2}" y1="{top:.2}" x2="{x:.2}" y2="{bottom:.2}"/>"#
        );
    }
    for tick in &y_ticks {
        let y = map_y(*tick);
        let class = if tick.abs() <= y_step * 1e-9 {
            "zero-line"
        } else {
            "grid-line"
        };
        let _ = writeln!(
            out,
            r#"    <line class="{class}" x1="{left:.2}" y1="{y:.2}" x2="{right_edge:.2}" y2="{y:.2}"/>"#
        );
    }
    out.push_str("  </g>\n");

    // Axes and tick marks.
    let tick_len = 6.0_f64;
    let _ = writeln!(
        out,
        r#"  <line class="axis-line" x1="{left:.2}" y1="{top:.2}" x2="{left:.2}" y2="{bottom:.2}"/>"#
    );
    let _ = writeln!(
        out,
        r#"  <line class="axis-line" x1="{left:.2}" y1="{bottom:.2}" x2="{right_edge:.2}" y2="{bottom:.2}"/>"#
    );
    for tick in &time_ticks {
        let x = map_x(*tick);
        let _ = writeln!(
            out,
            r#"  <line class="axis-tick" x1="{x:.2}" y1="{bottom:.2}" x2="{x:.2}" y2="{tick_end:.2}"/>"#,
            tick_end = bottom + tick_len
        );
    }
    for tick in &y_ticks {
        let y = map_y(*tick);
        let _ = writeln!(
            out,
            r#"  <line class="axis-tick" x1="{tick_start:.2}" y1="{y:.2}" x2="{left:.2}" y2="{y:.2}"/>"#,
            tick_start = left - tick_len
        );
    }

    // Axis titles.
    let _ = writeln!(
        out,
        r#"  <text class="axis-title" x="{left:.2}" y="{y_title_y:.2}" text-anchor="start">{y_title}</text>"#,
        y_title_y = top - 16.0,
        y_title = quantity.y_axis_label()
    );
    let _ = writeln!(
        out,
        r#"  <text class="axis-title" x="{x_title_x:.2}" y="{x_title_y:.2}" text-anchor="middle">Time t (s)</text>"#,
        x_title_x = left + plot_w / 2.0,
        x_title_y = view_h - 10.0
    );

    // Tick labels.
    let time_label_y = bottom + 25.0;
    for tick in &time_ticks {
        let x = map_x(*tick);
        let label = compact_axis_number(*tick, time_step);
        let _ = writeln!(
            out,
            r#"  <text class="tick-label" x="{x:.2}" y="{time_label_y:.2}" text-anchor="middle">{label}</text>"#
        );
    }
    for tick in &y_ticks {
        let y = map_y(*tick);
        let label = axis_number(*tick, y_decimals, quantity.show_plus_ticks());
        let _ = writeln!(
            out,
            r#"  <text class="tick-label" x="{label_x:.2}" y="{label_y:.2}" text-anchor="end">{label}</text>"#,
            label_x = left - 12.0,
            label_y = y + 4.8
        );
    }

    // First-turnaround guide, if the moving runs have one.
    if let Some(t) = turnaround_s.filter(|t| *t >= t_min && *t <= t_max) {
        let x = map_x(t);
        let _ = writeln!(
            out,
            r#"  <line class="turnaround-guide" x1="{x:.2}" y1="{top:.2}" x2="{x:.2}" y2="{bottom:.2}"/>"#
        );
        let _ = writeln!(
            out,
            r#"  <text class="turnaround-label" x="{label_x:.2}" y="{label_y:.2}">first turnaround · t ≈ {t:.3} s</text>"#,
            label_x = x + 8.0,
            label_y = top + 15.0
        );
    }

    // Trajectories. The at-rest run gets a thin background-coloured halo and is
    // drawn last, so its dotted line stays readable on top of the zero axis.
    out.push_str("  <g aria-hidden=\"true\">\n");
    for run in runs.iter().filter(|run| run.kind == RunKind::AtRest) {
        let points = polyline_points(run, quantity, t_min, duration, y_limit);
        let _ = writeln!(
            out,
            r#"    <polyline class="traj traj-rest-halo" points="{points}"/>"#
        );
    }
    for run in runs.iter().filter(|run| run.kind != RunKind::AtRest) {
        let points = polyline_points(run, quantity, t_min, duration, y_limit);
        let slug = run.kind.slug();
        let _ = writeln!(
            out,
            r#"    <polyline class="traj traj-{slug}" points="{points}"/>"#
        );
    }
    for run in runs.iter().filter(|run| run.kind == RunKind::AtRest) {
        let points = polyline_points(run, quantity, t_min, duration, y_limit);
        let _ = writeln!(
            out,
            r#"    <polyline class="traj traj-rest" points="{points}"/>"#
        );
    }
    out.push_str("  </g>\n");
    out.push_str("</svg>");

    out
}

fn polyline_points(
    run: &Run,
    quantity: PlotQuantity,
    t_min: f64,
    duration: f64,
    y_limit: f64,
) -> String {
    let mut points = String::with_capacity(run.samples.len() * 14);
    for (index, sample) in run.samples.iter().enumerate() {
        let px = PLOT_L + ((sample.time_s - t_min) / duration) * PLOT_W;
        let value = quantity.value(sample);
        let py = PLOT_T + ((y_limit - value) / (2.0 * y_limit)) * PLOT_H;
        if index > 0 {
            points.push(' ');
        }
        let _ = write!(points, "{px:.2},{py:.2}");
    }
    points
}

fn render_debrief(model: &SpringCartModel, runs: &[Run], turnaround_s: Option<f64>) -> String {
    let omega = model.omega();
    let period_s = TAU / omega;
    let sample_count = runs.first().map_or(0, |run| run.samples.len());
    let right = runs.iter().find(|run| run.kind == RunKind::MovingRight);
    let left = runs.iter().find(|run| run.kind == RunKind::MovingLeft);

    let energy_j = right
        .and_then(|run| run.samples.first())
        .map(|sample| model.energy_j(sample))
        .unwrap_or(0.0);
    let energy_text = format!("{energy_j:.3}");
    let amplitude_m = (2.0 * energy_j / model.spring_constant_n_per_m).sqrt();
    let amplitude_text = format!("{amplitude_m:.3}");

    let (turn_text, x_right_text, x_left_text) = match (turnaround_s, right, left) {
        (Some(t), Some(right), Some(left)) => {
            let right_turn = model.state_at(right.start, t);
            let left_turn = model.state_at(left.start, t);
            (
                format!("{t:.3}"),
                format_decimal(right_turn.x_m, 3, true),
                format_decimal(left_turn.x_m, 3, true),
            )
        }
        _ => ("—".to_string(), "—".to_string(), "—".to_string()),
    };

    format!(
        r#"<section class="debrief" aria-labelledby="debrief-title">
  <div class="section-intro">
    <div>
      <p class="section-kicker">Check your prediction</p>
      <h2 id="debrief-title">The start chooses the path. The spring sets the clock.</h2>
    </div>
    <p class="debrief-lede">The sign of the starting velocity decides which way the cart leaves equilibrium, and the energy in that start decides how far it swings. Neither changes the angular frequency, which belongs to the mass–spring system alone.</p>
  </div>
  <div class="concept-grid">
    <article class="concept-card card-mirror">
      <div class="card-top"><span class="card-no">01</span><span class="card-mark" aria-hidden="true">↔</span></div>
      <h3>Same clock, opposite sides</h3>
      <p>With <span class="inline-math">x<sub>0</sub> = 0</span>, the left-moving run is the exact mirror of the right-moving run: <span class="inline-math">x<sub>L</sub> = −x<sub>R</sub></span> and <span class="inline-math">v<sub>L</sub> = −v<sub>R</sub></span> at every sample.</p>
      <p>Both first reach <span class="inline-math">v = 0</span> at <span class="inline-math">t = π/(2ω) ≈ {turn_text} s</span>, at opposite turning points: <span class="inline-math">x ≈ {x_right_text} m</span> for the right-moving run and <span class="inline-math">x ≈ {x_left_text} m</span> for the left-moving run.</p>
    </article>
    <article class="concept-card card-rest">
      <div class="card-top"><span class="card-no">02</span><span class="card-mark" aria-hidden="true">0</span></div>
      <h3>Zero start, exact rest</h3>
      <p>The at-rest run begins at equilibrium with no velocity. The spring is unstretched there, so <span class="inline-math">a = −(k/m)x = 0</span> at <span class="inline-math">t = 0</span> and at every later instant.</p>
      <p>Position, velocity, and acceleration are exactly zero across all {sample_count} samples, and the cart’s mechanical energy is <span class="inline-math">0 J</span>. Nothing in the equations nudges it away.</p>
    </article>
    <article class="concept-card card-energy">
      <div class="card-top"><span class="card-no">03</span><span class="card-mark" aria-hidden="true">E</span></div>
      <h3>Energy sets the size, not the beat</h3>
      <p>Both moving runs begin with <span class="inline-math">E = {energy_text} J</span>. As each cart moves, energy trades between kinetic <span class="inline-math">½mv²</span> and spring potential <span class="inline-math">½kx²</span>; the total stays {energy_text} J at every sample, up to floating-point roundoff.</p>
      <p>That energy fixes the turning points at <span class="inline-math">x ≈ ±{amplitude_text} m</span>, while the shared <span class="inline-math">ω = {omega:.2} rad/s</span> fixes the period <span class="inline-math">T ≈ {period_s:.3} s</span>. A different <span class="inline-math">|v<sub>0</sub>|</span> would change the amplitude and energy, but not the period.</p>
    </article>
  </div>
</section>
"#,
        turn_text = turn_text,
        x_right_text = x_right_text,
        x_left_text = x_left_text,
        sample_count = sample_count,
        energy_text = energy_text,
        amplitude_text = amplitude_text,
        omega = omega,
        period_s = period_s,
    )
}

fn swatch_svg(kind: RunKind, width: u32) -> String {
    let x2 = width.saturating_sub(2);
    format!(
        r#"<svg class="swatch" width="{width}" height="14" viewBox="0 0 {width} 14" aria-hidden="true"><line class="traj traj-{slug}" x1="2" y1="7" x2="{x2}" y2="7"/></svg>"#,
        slug = kind.slug(),
    )
}

fn sample_time_formula() -> String {
    let interval = trim_number(SAMPLE_INTERVAL_S, 6);
    if START_TIME_S == 0.0 {
        format!("t = i × {interval} s")
    } else {
        format!("t = {} + i × {interval} s", trim_number(START_TIME_S, 6))
    }
}

fn decimals_for_step(step: f64) -> usize {
    for decimals in 0..=8 {
        let scaled = step * 10_f64.powi(decimals as i32);
        if (scaled - scaled.round()).abs() < 1e-9 {
            return decimals;
        }
    }
    8
}

/// Choose a 1, 2, 2.5, or 5 times a power of ten that is at least `raw`.
fn nice_ceiling(raw: f64) -> f64 {
    let exponent = raw.log10().floor();
    let power = 10_f64.powf(exponent);
    let fraction = raw / power;
    let nice_fraction = if fraction <= 1.0 {
        1.0
    } else if fraction <= 2.0 {
        2.0
    } else if fraction <= 2.5 {
        2.5
    } else if fraction <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice_fraction * power
}

/// Axis ticks at multiples of `step` inside `[min, max]`, including both ends.
fn axis_ticks(min: f64, max: f64, step: f64) -> Vec<f64> {
    let tolerance = step * 1e-9;
    let first = (min / step - 1e-9).ceil() as i64;
    let last = (max / step + 1e-9).floor() as i64;
    let mut ticks = Vec::new();

    for k in first..=last {
        let value = k as f64 * step;
        if value >= min - tolerance && value <= max + tolerance {
            ticks.push(if value.abs() < tolerance { 0.0 } else { value });
        }
    }
    if ticks
        .first()
        .is_none_or(|value| (value - min).abs() > tolerance)
    {
        ticks.insert(0, min);
    }
    if ticks
        .last()
        .is_none_or(|value| (value - max).abs() > tolerance)
    {
        ticks.push(max);
    }
    ticks
}

fn axis_number(value: f64, decimals: usize, show_plus: bool) -> String {
    let threshold = 0.5 * 10_f64.powi(-(decimals as i32));
    if value.abs() < threshold {
        return "0".to_string();
    }

    let mut text = format!("{:.*}", decimals, value.abs());
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.push('0');
    }

    if value < 0.0 {
        format!("−{text}")
    } else if show_plus {
        format!("+{text}")
    } else {
        text
    }
}

fn compact_axis_number(value: f64, step: f64) -> String {
    let decimals = decimals_for_step(step);
    let threshold = 0.5 * 10_f64.powi(-(decimals as i32));
    if value.abs() < threshold {
        return "0".to_string();
    }

    let mut text = format!("{:.*}", decimals, value.abs());
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }

    if value < 0.0 {
        format!("−{text}")
    } else {
        text
    }
}

/// Fixed-decimal display with a true minus sign and an optional leading plus.
fn format_decimal(value: f64, decimals: usize, show_plus: bool) -> String {
    let threshold = 0.5 * 10_f64.powi(-(decimals as i32));
    let magnitude = format!("{:.*}", decimals, value.abs());
    if value.abs() < threshold {
        magnitude
    } else if value < 0.0 {
        format!("−{magnitude}")
    } else if show_plus {
        format!("+{magnitude}")
    } else {
        magnitude
    }
}

/// Compact display with trailing zeros removed, e.g. `8`, `0.01`, `−1`.
fn trim_number(value: f64, decimals: usize) -> String {
    let threshold = 0.5 * 10_f64.powi(-(decimals as i32));
    let mut text = format!("{:.*}", decimals, value.abs());
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }

    if value.abs() < threshold {
        text
    } else if value < 0.0 {
        format!("−{text}")
    } else {
        text
    }
}

fn round_decimal(value: f64, decimals: u32) -> f64 {
    let factor = 10_f64.powi(decimals as i32);
    (value * factor).round() / factor
}

fn studio_x0_values() -> Vec<f64> {
    let steps = ((STUDIO_X0_MAX - STUDIO_X0_MIN) / STUDIO_X0_STEP).round() as usize;
    (0..=steps)
        .map(|i| round_decimal(STUDIO_X0_MIN + i as f64 * STUDIO_X0_STEP, 2))
        .collect()
}

fn studio_v0_values() -> Vec<f64> {
    let steps = ((STUDIO_V0_MAX - STUDIO_V0_MIN) / STUDIO_V0_STEP).round() as usize;
    (0..=steps)
        .map(|i| round_decimal(STUDIO_V0_MIN + i as f64 * STUDIO_V0_STEP, 1))
        .collect()
}

fn push_json_number_array(
    out: &mut String,
    name: &str,
    values: &[f64],
    decimals: usize,
    trailing_comma: bool,
) {
    let _ = write!(out, "\"{name}\":[");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(out, "{:.*}", decimals, value);
    }
    out.push(']');
    if trailing_comma {
        out.push(',');
    }
}

/// Exact-solution data for the interactive studio, generated in Rust and
/// embedded as JSON. For each (mass, spring) pair the report stores
/// `cos(omega t_i)` and `sin(omega t_i)` at every sampled time. The browser
/// combines those Rust-generated samples with the chosen `x0` and `v0`.
fn studio_data_json() -> String {
    let x0_values = studio_x0_values();
    let v0_values = studio_v0_values();
    let sample_count = ((END_TIME_S - START_TIME_S) / SAMPLE_INTERVAL_S).round() as usize + 1;

    let mut out = String::with_capacity(1_050_000);
    out.push('{');
    let _ = write!(
        out,
        "\"dt\":{:.2},\"startTime\":{:.4},\"endTime\":{:.4},\"sampleCount\":{sample_count},",
        SAMPLE_INTERVAL_S, START_TIME_S, END_TIME_S
    );
    push_json_number_array(&mut out, "x0Values", &x0_values, 2, true);
    push_json_number_array(&mut out, "v0Values", &v0_values, 1, true);
    push_json_number_array(&mut out, "massValues", &STUDIO_MASS_VALUES, 2, true);
    push_json_number_array(&mut out, "springValues", &STUDIO_SPRING_VALUES, 1, true);

    out.push_str("\"presets\":[");
    for (index, preset) in STUDIO_PRESETS.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"id\":\"{}\",\"x0\":{:.2},\"v0\":{:.1},\"m\":{:.2},\"k\":{:.1}}}",
            preset.id, preset.x0, preset.v0, preset.mass, preset.spring
        );
    }
    out.push_str("],\"combos\":[");

    let mut first_combo = true;
    for &mass in &STUDIO_MASS_VALUES {
        for &spring in &STUDIO_SPRING_VALUES {
            if !first_combo {
                out.push(',');
            }
            first_combo = false;

            let model = SpringCartModel::new(mass, spring);
            let omega = model.omega();
            let _ = write!(
                out,
                "{{\"m\":{mass:.2},\"k\":{spring:.1},\"omega\":{omega:.12},\"cos\":["
            );
            for index in 0..sample_count {
                if index > 0 {
                    out.push(',');
                }
                let time_s = START_TIME_S + index as f64 * SAMPLE_INTERVAL_S;
                let (_, cos) = (omega * time_s).sin_cos();
                let _ = write!(out, "{cos:.7}");
            }
            out.push_str("],\"sin\":[");
            for index in 0..sample_count {
                if index > 0 {
                    out.push(',');
                }
                let time_s = START_TIME_S + index as f64 * SAMPLE_INTERVAL_S;
                let (sin, _) = (omega * time_s).sin_cos();
                let _ = write!(out, "{sin:.7}");
            }
            out.push_str("]}");
        }
    }
    out.push_str("]}");
    out
}

fn render_studio() -> String {
    let mut preset_buttons = String::new();
    for (index, preset) in STUDIO_PRESETS.iter().enumerate() {
        let (class, pressed) = if index == 0 {
            ("preset is-active", "true")
        } else {
            ("preset", "false")
        };
        let _ = write!(
            preset_buttons,
            r#"<button class="{class}" type="button" data-preset="{id}" aria-pressed="{pressed}">{label}</button>"#,
            class = class,
            id = preset.id,
            pressed = pressed,
            label = preset.label,
        );
    }

    let time_start = trim_number(START_TIME_S, 4);
    let time_end = trim_number(END_TIME_S, 4);
    let time_step = trim_number(SAMPLE_INTERVAL_S, 4);
    let last_tick = ((END_TIME_S - START_TIME_S) / SAMPLE_INTERVAL_S).round() as usize;

    format!(
        r#"<section class="studio" id="studio" aria-labelledby="studio-title">
  <div class="studio-head">
    <div>
      <p class="section-kicker studio-kicker">Interactive motion lab</p>
      <h2 id="studio-title">Make the cart move.</h2>
      <p class="studio-lede">Drag a slider or pick a starting state, then press play—or step through one {time_step} s tick at a time. Rust precomputes the exact motion data; the browser combines it with your chosen starting state and plays it back.</p>
    </div>
    <div class="preset-group" role="group" aria-label="Preset starting states">{preset_buttons}</div>
  </div>
  <div class="studio-grid">
    <div class="stage-card">
      <div class="stage-top">
        <div class="stage-title"><span class="live-dot" aria-hidden="true"></span><span>Spring cart on a frictionless track</span></div>
        <div class="stage-status" id="stage-status">m = 1.00 kg · k = 4.0 N/m · ω = 2.00 rad/s</div>
      </div>
      <p class="scroll-hint stage-scroll-hint">Swipe the stage sideways to follow the cart.</p>
      <div class="stage-scroll">
{stage_svg}
      </div>
      <div class="readouts" aria-label="Live values">
        <div class="readout readout-time"><span class="readout-label">time, t</span><span class="readout-value"><span id="readout-t">0.00</span><small>s</small></span></div>
        <div class="readout"><span class="readout-label"><span class="inline-math">x(t)</span></span><span class="readout-value"><span id="readout-x">0.000</span><small>m</small></span></div>
        <div class="readout"><span class="readout-label"><span class="inline-math">v(t)</span></span><span class="readout-value"><span id="readout-v">+1.000</span><small>m/s</small></span></div>
        <div class="readout"><span class="readout-label"><span class="inline-math">a(t)</span></span><span class="readout-value"><span id="readout-a">0.000</span><small>m/s²</small></span></div>
        <div class="readout readout-energy"><span class="readout-label">energy, E</span><span class="readout-value"><span id="readout-e">0.500</span><small>J</small></span></div>
      </div>
      <div class="transport">
        <button id="play-toggle" class="transport-btn primary" type="button" aria-label="Play animation">Play</button>
        <button id="step-btn" class="transport-btn" type="button" aria-label="Advance one tick, {time_step} seconds" title="Advance one tick ({time_step} s)">Step <span class="step-amount">+{time_step} s</span></button>
        <button id="restart-btn" class="transport-btn" type="button">Restart</button>
        <div class="timeline-wrap">
          <input id="time-scrub" class="timeline" type="range" min="{time_start}" max="{time_end}" step="{time_step}" value="{time_start}" aria-label="Scrub time">
          <div class="timeline-ends"><span id="timeline-start">{time_start} s</span><span id="timeline-now">tick 0 / {last_tick} · t = 0.00 s</span><span id="timeline-end">{time_end} s</span></div>
        </div>
        <label class="speed-control" for="play-speed">Speed
          <select id="play-speed">
            <option value="0.5">0.5×</option>
            <option value="1" selected>1×</option>
            <option value="1.5">1.5×</option>
          </select>
        </label>
      </div>
    </div>
{controls}
  </div>
  <noscript><p class="noscript-note">The animation and sliders need JavaScript. The three fixed reference runs and their plots below work without it.</p></noscript>
</section>
"#,
        preset_buttons = preset_buttons,
        stage_svg = STAGE_SVG,
        controls = STUDIO_CONTROLS_HTML,
        time_start = time_start,
        time_end = time_end,
        time_step = time_step,
        last_tick = last_tick,
    )
}

const STAGE_SVG: &str = r##"<svg id="cart-stage" class="stage-svg" viewBox="0 0 1000 410" role="img" aria-labelledby="stage-svg-title stage-svg-desc">
  <title id="stage-svg-title">Animated spring cart on a frictionless track</title>
  <desc id="stage-svg-desc">A cart attached to a wall by a spring moves along a track. Use the sliders, presets, and play controls to explore its exact motion.</desc>
  <defs>
    <linearGradient id="trackGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#dfd8ca"/>
      <stop offset="1" stop-color="#c7bdab"/>
    </linearGradient>
    <linearGradient id="cartGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#1a82a5"/>
      <stop offset="1" stop-color="#0b5874"/>
    </linearGradient>
    <linearGradient id="wallGrad" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#1b373f"/>
      <stop offset="1" stop-color="#2a505c"/>
    </linearGradient>
    <pattern id="wallHatch" width="12" height="12" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
      <line x1="0" y1="0" x2="0" y2="12" stroke="rgba(255,255,255,.09)" stroke-width="3"/>
    </pattern>
    <marker id="arrowhead" markerWidth="9" markerHeight="9" refX="7" refY="4.5" orient="auto" markerUnits="strokeWidth">
      <path d="M0 0 L9 4.5 L0 9 Z" fill="#b34b24"/>
    </marker>
  </defs>
  <rect x="0" y="0" width="1000" height="410" rx="18" fill="#fcfaf4"/>
  <text x="948" y="58" text-anchor="end" class="stage-dir">+x (right) →</text>
  <line x1="550" y1="134" x2="550" y2="367" class="stage-eq-line"/>
  <text x="550" y="119" text-anchor="middle" class="stage-eq-label">equilibrium · x = 0</text>
  <rect x="96" y="324" width="856" height="24" rx="12" fill="url(#trackGrad)"/>
  <line x1="112" y1="328" x2="936" y2="328" stroke="rgba(255,255,255,.58)" stroke-width="2" stroke-linecap="round"/>
  <text x="948" y="314" text-anchor="end" class="stage-soft">frictionless track</text>
  <rect x="58" y="148" width="40" height="218" rx="10" fill="url(#wallGrad)"/>
  <rect x="58" y="148" width="40" height="218" rx="10" fill="url(#wallHatch)"/>
  <rect x="84" y="176" width="14" height="20" rx="4" fill="#0e1f24"/>
  <text x="78" y="138" text-anchor="middle" class="stage-soft">anchor</text>
  <path id="spring" class="stage-spring" d="M 98 274 L 494 274"/>
  <circle cx="98" cy="274" r="5.5" fill="#9a5d23" stroke="#fcfaf4" stroke-width="2"/>
  <g id="ruler" aria-hidden="true"></g>
  <g id="velocity-arrow" opacity="0" aria-hidden="true">
    <line id="velocity-arrow-line" x1="550" y1="202" x2="550" y2="202" class="stage-arrow-line" marker-end="url(#arrowhead)"/>
    <text id="velocity-arrow-label" x="550" y="188" text-anchor="middle" class="stage-arrow-label">v</text>
  </g>
  <g id="cart" transform="translate(550 0)">
    <ellipse cx="0" cy="332" rx="62" ry="6" fill="rgba(24,39,45,.12)"/>
    <rect x="-56" y="238" width="112" height="72" rx="16" fill="url(#cartGrad)"/>
    <rect x="-47" y="247" width="94" height="9" rx="4.5" fill="rgba(255,255,255,.15)"/>
    <text id="cart-mass-label" x="0" y="281" text-anchor="middle" class="stage-cart-label">m = 1.00 kg</text>
    <circle cx="-32" cy="317" r="12" fill="#182a31"/>
    <circle cx="-32" cy="317" r="4.8" fill="#d7d0c2"/>
    <circle cx="32" cy="317" r="12" fill="#182a31"/>
    <circle cx="32" cy="317" r="4.8" fill="#d7d0c2"/>
  </g>
  <text x="948" y="402" text-anchor="end" class="stage-soft">x (m), measured from equilibrium; right is positive</text>
</svg>"##;

const STUDIO_CONTROLS_HTML: &str = r##"    <aside class="control-card" aria-label="Spring cart controls">
      <div class="control-head">
        <h3>Try it yourself</h3>
        <button id="reset-controls" class="control-reset" type="button">Lab defaults</button>
      </div>
      <p class="control-hint">Choose where the cart starts and how fast it is moving. Then tune the cart and spring to change the rhythm.</p>
      <div class="control">
        <div class="control-label"><label for="x0-slider">Initial position, <span class="inline-math">x<sub>0</sub></span></label><output id="x0-output" for="x0-slider">0.00 m</output></div>
        <input id="x0-slider" class="range range-orange" type="range" min="-0.5" max="0.5" step="0.05" value="0" aria-label="Initial position in metres">
        <div class="control-scale" aria-hidden="true"><span>−0.5 m · left</span><span>equilibrium</span><span>+0.5 m · right</span></div>
      </div>
      <div class="control">
        <div class="control-label"><label for="v0-slider">Initial velocity, <span class="inline-math">v<sub>0</sub></span></label><output id="v0-output" for="v0-slider">+1.00 m/s</output></div>
        <input id="v0-slider" class="range range-gold" type="range" min="-1.5" max="1.5" step="0.1" value="1" aria-label="Initial velocity in metres per second">
        <div class="control-scale" aria-hidden="true"><span>left</span><span>0 m/s</span><span>right</span></div>
      </div>
      <div class="control-pair">
        <div class="control">
          <div class="control-label"><label for="mass-slider">Cart mass, <span class="inline-math">m</span></label><output id="mass-output" for="mass-slider">1.00 kg</output></div>
          <input id="mass-slider" class="range range-teal" type="range" min="0.5" max="1.5" step="0.25" value="1" aria-label="Cart mass in kilograms">
        </div>
        <div class="control">
          <div class="control-label"><label for="k-slider">Spring constant, <span class="inline-math">k</span></label><output id="k-output" for="k-slider">4.0 N/m</output></div>
          <input id="k-slider" class="range range-teal" type="range" min="2" max="6" step="0.5" value="4" aria-label="Spring constant in newtons per metre">
        </div>
      </div>
      <div class="control-summary" aria-label="Computed motion properties">
        <div><span>Angular frequency</span><strong id="summary-omega">2.00 rad/s</strong></div>
        <div><span>Period</span><strong id="summary-period">3.142 s</strong></div>
        <div><span>Amplitude</span><strong id="summary-amplitude">0.500 m</strong></div>
        <div><span>Energy</span><strong id="summary-energy">0.500 J</strong></div>
      </div>
      <a class="omega-link" href="#lesson-omega">
        <span class="omega-link-kicker">Why 3.142 s?</span>
        <span class="omega-link-text"><strong>At the defaults, ω sets the rhythm.</strong> A full turn is 2π, so 2π ÷ 2.00 rad/s = 3.142 s per cycle.</span>
        <span class="omega-link-cta">Walk through angular frequency <span aria-hidden="true">↓</span></span>
      </a>
    </aside>"##;

const STUDIO_SCRIPT: &str = r#"(function () {
  'use strict';

  const dataNode = document.getElementById('lab-data');
  if (!dataNode) return;

  let data;
  try {
    data = JSON.parse(dataNode.textContent);
  } catch (error) {
    console.error('Could not read Lab 1 trajectory data.', error);
    return;
  }

  const $ = function (id) { return document.getElementById(id); };
  const dt = data.dt;
  const sampleCount = data.sampleCount;
  const tStart = data.startTime;
  const tEnd = data.endTime;
  const springCount = data.springValues.length;

  const cart = $('cart');
  const spring = $('spring');
  const ruler = $('ruler');
  const cartMassLabel = $('cart-mass-label');
  const arrow = $('velocity-arrow');
  const arrowLine = $('velocity-arrow-line');
  const arrowLabel = $('velocity-arrow-label');

  const readoutT = $('readout-t');
  const readoutX = $('readout-x');
  const readoutV = $('readout-v');
  const readoutA = $('readout-a');
  const readoutE = $('readout-e');
  const stageStatus = $('stage-status');

  const x0Slider = $('x0-slider');
  const v0Slider = $('v0-slider');
  const massSlider = $('mass-slider');
  const kSlider = $('k-slider');
  const x0Output = $('x0-output');
  const v0Output = $('v0-output');
  const massOutput = $('mass-output');
  const kOutput = $('k-output');
  const summaryOmega = $('summary-omega');
  const summaryPeriod = $('summary-period');
  const summaryAmplitude = $('summary-amplitude');
  const summaryEnergy = $('summary-energy');

  const playToggle = $('play-toggle');
  const stepButton = $('step-btn');
  const restartButton = $('restart-btn');
  const resetControls = $('reset-controls');
  const timeScrub = $('time-scrub');
  const timelineNow = $('timeline-now');
  const timelineStart = $('timeline-start');
  const timelineEnd = $('timeline-end');
  const speedSelect = $('play-speed');
  const stageCard = document.querySelector('.stage-card');
  const stageScroll = document.querySelector('.stage-scroll');
  const presetButtons = Array.prototype.slice.call(document.querySelectorAll('[data-preset]'));

  const STAGE_VIEW_WIDTH = 1000;
  const WALL_X = 98;
  const EQUILIBRIUM_PX = 550;
  const TRAVEL_PX = 310;
  const CART_HALF_WIDTH = 56;
  const SPRING_Y = 274;

  function nearestIndex(values, target) {
    let best = 0;
    let bestDistance = Infinity;
    for (let i = 0; i < values.length; i += 1) {
      const distance = Math.abs(values[i] - target);
      if (distance < bestDistance) {
        best = i;
        bestDistance = distance;
      }
    }
    return best;
  }

  function clamp(value, min, max) {
    return Math.max(min, Math.min(max, value));
  }

  function centerStage() {
    if (!stageScroll) return;
    const overflow = stageScroll.scrollWidth - stageScroll.clientWidth;
    if (overflow <= 0) {
      stageScroll.scrollLeft = 0;
      return;
    }
    // Center the viewport on the cart's equilibrium line, not the canvas centre.
    const target = (EQUILIBRIUM_PX / STAGE_VIEW_WIDTH) * stageScroll.scrollWidth - stageScroll.clientWidth / 2;
    stageScroll.scrollLeft = clamp(Math.round(target), 0, overflow);
  }

  function formatNumber(value, decimals, showPlus) {
    const threshold = 0.5 * Math.pow(10, -decimals);
    const magnitude = Math.abs(value).toFixed(decimals);
    if (Math.abs(value) < threshold) return magnitude;
    if (value < 0) return '−' + magnitude;
    if (showPlus) return '+' + magnitude;
    return magnitude;
  }

  function formatTrim(value, decimals) {
    let text = Math.abs(value).toFixed(decimals);
    if (text.indexOf('.') >= 0) {
      text = text.replace(/0+$/, '').replace(/\.$/, '');
    }
    if (Number(text) === 0) return '0';
    return (value < 0 ? '−' : '') + text;
  }

  function formatTick(value, decimals) {
    const trimmed = formatTrim(value, decimals);
    if (trimmed === '0') return '0';
    return value > 0 ? '+' + trimmed : trimmed;
  }

  const state = {
    x0Index: nearestIndex(data.x0Values, 0),
    v0Index: nearestIndex(data.v0Values, 1),
    massIndex: nearestIndex(data.massValues, 1),
    springIndex: nearestIndex(data.springValues, 4),
    time: tStart,
    playing: false,
    speed: 1,
    rafId: null,
    lastTimestamp: null,
    range: null
  };

  timelineStart.textContent = formatTrim(tStart, 2) + ' s';
  timelineEnd.textContent = formatTrim(tEnd, 2) + ' s';

  function currentScenario() {
    const x0 = data.x0Values[state.x0Index];
    const v0 = data.v0Values[state.v0Index];
    const mass = data.massValues[state.massIndex];
    const springConstant = data.springValues[state.springIndex];
    const combo = data.combos[state.massIndex * springCount + state.springIndex];
    const omega = combo.omega;
    const amplitude = Math.sqrt(x0 * x0 + (v0 * v0) / (omega * omega));
    const energy = 0.5 * mass * v0 * v0 + 0.5 * springConstant * x0 * x0;
    const period = (2 * Math.PI) / omega;
    return {
      x0: x0,
      v0: v0,
      mass: mass,
      springConstant: springConstant,
      combo: combo,
      omega: omega,
      amplitude: amplitude,
      energy: energy,
      period: period
    };
  }

  function sampleAt(scenario, time) {
    const position = clamp((time - tStart) / dt, 0, sampleCount - 1);
    const lower = Math.floor(position);
    const upper = Math.min(lower + 1, sampleCount - 1);
    const blend = position - lower;
    const cos = scenario.combo.cos[lower] * (1 - blend) + scenario.combo.cos[upper] * blend;
    const sin = scenario.combo.sin[lower] * (1 - blend) + scenario.combo.sin[upper] * blend;
    const x = scenario.x0 * cos + (scenario.v0 / scenario.omega) * sin;
    const v = scenario.v0 * cos - scenario.omega * scenario.x0 * sin;
    const a = -(scenario.springConstant / scenario.mass) * x;
    return { time: time, x: x, v: v, a: a };
  }

  function niceRange(amplitude) {
    const needed = Math.max(0.75, amplitude * 1.12);
    return Math.ceil(needed * 4 - 1e-9) / 4;
  }

  function renderRuler(range) {
    const lastTick = Math.round(range / 0.25);
    let markup = '';
    for (let index = -lastTick; index <= lastTick; index += 1) {
      const value = index * 0.25;
      const px = EQUILIBRIUM_PX + (value / range) * TRAVEL_PX;
      const isZero = index === 0;
      const tickLength = isZero ? 11 : 8;
      const zeroClass = isZero ? ' is-zero' : '';
      markup += '<line class="stage-tick' + zeroClass + '" x1="' + px.toFixed(2) + '" y1="349" x2="' + px.toFixed(2) + '" y2="' + (349 + tickLength) + '"/>';
      markup += '<text class="stage-tick-label' + zeroClass + '" x="' + px.toFixed(2) + '" y="378" text-anchor="middle">' + formatTick(value, 2) + '</text>';
    }
    ruler.innerHTML = markup;
  }

  function springPath(startX, endX, y) {
    const length = Math.max(24, endX - startX);
    const lead = Math.min(24, length * 0.18);
    const coilLength = Math.max(2, length - lead * 2);
    const turns = clamp(Math.round(length / 36), 6, 11);
    const halfSteps = turns * 2;
    const step = coilLength / halfSteps;
    const amplitude = length > 140 ? 14 : 11;
    let path = 'M ' + startX.toFixed(2) + ' ' + y + ' L ' + (startX + lead).toFixed(2) + ' ' + y;
    for (let i = 0; i < halfSteps; i += 1) {
      const px = startX + lead + step * (i + 0.5);
      const py = y + (i % 2 === 0 ? -amplitude : amplitude);
      path += ' L ' + px.toFixed(2) + ' ' + py;
    }
    path += ' L ' + (endX - lead).toFixed(2) + ' ' + y + ' L ' + endX.toFixed(2) + ' ' + y;
    return path;
  }

  function render() {
    const scenario = currentScenario();
    const sample = sampleAt(scenario, state.time);
    const range = niceRange(scenario.amplitude);
    if (range !== state.range) {
      state.range = range;
      renderRuler(range);
    }

    const cartX = EQUILIBRIUM_PX + (sample.x / range) * TRAVEL_PX;
    cart.setAttribute('transform', 'translate(' + cartX.toFixed(2) + ' 0)');
    spring.setAttribute('d', springPath(WALL_X, cartX - CART_HALF_WIDTH, SPRING_Y));

    if (Math.abs(sample.v) < 0.012) {
      arrow.setAttribute('opacity', '0');
    } else {
      const direction = sample.v >= 0 ? 1 : -1;
      const length = 20 + 52 * Math.min(Math.abs(sample.v), 1.8);
      const tipX = cartX + direction * length;
      arrow.setAttribute('opacity', '1');
      arrowLine.setAttribute('x1', cartX.toFixed(2));
      arrowLine.setAttribute('x2', tipX.toFixed(2));
      arrowLabel.setAttribute('x', (tipX + direction * 12).toFixed(2));
      arrowLabel.setAttribute('text-anchor', direction > 0 ? 'start' : 'end');
    }

    readoutT.textContent = sample.time.toFixed(2);
    readoutX.textContent = formatNumber(sample.x, 3, true);
    readoutV.textContent = formatNumber(sample.v, 3, true);
    readoutA.textContent = formatNumber(sample.a, 3, true);
    readoutE.textContent = scenario.energy.toFixed(3);
    const tick = Math.round((sample.time - tStart) / dt);
    timelineNow.textContent = 'tick ' + tick + ' / ' + (sampleCount - 1) + ' · t = ' + sample.time.toFixed(2) + ' s';
    timeScrub.value = clamp(state.time, tStart, tEnd).toFixed(2);
    stepButton.disabled = tick >= sampleCount - 1;
  }

  function updateSliderFill(slider, centerOnZero) {
    const min = parseFloat(slider.min);
    const max = parseFloat(slider.max);
    const value = parseFloat(slider.value);
    const percent = ((value - min) / (max - min)) * 100;
    let low = 0;
    let high = percent;
    if (centerOnZero) {
      const zero = ((0 - min) / (max - min)) * 100;
      low = Math.min(zero, percent);
      high = Math.max(zero, percent);
    }
    slider.style.setProperty('--lo', low.toFixed(2) + '%');
    slider.style.setProperty('--hi', high.toFixed(2) + '%');
  }

  function findPreset(id) {
    for (let i = 0; i < data.presets.length; i += 1) {
      if (data.presets[i].id === id) return data.presets[i];
    }
    return null;
  }

  function renderControls() {
    const scenario = currentScenario();
    const x0Text = formatNumber(scenario.x0, 2, true) + ' m';
    const v0Text = formatNumber(scenario.v0, 2, true) + ' m/s';
    const massText = scenario.mass.toFixed(2) + ' kg';
    const springText = scenario.springConstant.toFixed(1) + ' N/m';

    x0Output.textContent = x0Text;
    v0Output.textContent = v0Text;
    massOutput.textContent = massText;
    kOutput.textContent = springText;
    summaryOmega.textContent = scenario.omega.toFixed(2) + ' rad/s';
    summaryPeriod.textContent = scenario.period.toFixed(3) + ' s';
    summaryAmplitude.textContent = scenario.amplitude.toFixed(3) + ' m';
    summaryEnergy.textContent = scenario.energy.toFixed(3) + ' J';
    stageStatus.textContent = 'm = ' + scenario.mass.toFixed(2) + ' kg · k = ' + scenario.springConstant.toFixed(1) + ' N/m · ω = ' + scenario.omega.toFixed(2) + ' rad/s';
    cartMassLabel.textContent = 'm = ' + scenario.mass.toFixed(2) + ' kg';

    x0Slider.setAttribute('aria-valuetext', x0Text);
    v0Slider.setAttribute('aria-valuetext', v0Text);
    massSlider.setAttribute('aria-valuetext', massText);
    kSlider.setAttribute('aria-valuetext', springText);

    updateSliderFill(x0Slider, true);
    updateSliderFill(v0Slider, true);
    updateSliderFill(massSlider, false);
    updateSliderFill(kSlider, false);

    presetButtons.forEach(function (button) {
      const preset = findPreset(button.getAttribute('data-preset'));
      const active = preset !== null
        && Math.abs(preset.x0 - scenario.x0) < 1e-9
        && Math.abs(preset.v0 - scenario.v0) < 1e-9
        && Math.abs(preset.m - scenario.mass) < 1e-9
        && Math.abs(preset.k - scenario.springConstant) < 1e-9;
      button.classList.toggle('is-active', active);
      button.setAttribute('aria-pressed', active ? 'true' : 'false');
    });
  }

  function readControls() {
    state.x0Index = nearestIndex(data.x0Values, parseFloat(x0Slider.value));
    state.v0Index = nearestIndex(data.v0Values, parseFloat(v0Slider.value));
    state.massIndex = nearestIndex(data.massValues, parseFloat(massSlider.value));
    state.springIndex = nearestIndex(data.springValues, parseFloat(kSlider.value));
    x0Slider.value = String(data.x0Values[state.x0Index]);
    v0Slider.value = String(data.v0Values[state.v0Index]);
    massSlider.value = String(data.massValues[state.massIndex]);
    kSlider.value = String(data.springValues[state.springIndex]);
  }

  function stopLoop() {
    if (state.rafId !== null) {
      cancelAnimationFrame(state.rafId);
      state.rafId = null;
    }
    state.lastTimestamp = null;
  }

  function animationFrame(timestamp) {
    state.rafId = null;
    if (!state.playing) return;
    if (state.lastTimestamp === null) state.lastTimestamp = timestamp;
    const elapsed = Math.min(0.1, Math.max(0, (timestamp - state.lastTimestamp) / 1000));
    state.lastTimestamp = timestamp;
    state.time += elapsed * state.speed;
    const span = tEnd - tStart;
    if (span > 0 && state.time >= tEnd) {
      state.time = tStart + ((state.time - tStart) % span);
    }
    render();
    state.rafId = requestAnimationFrame(animationFrame);
  }

  function startLoop() {
    if (state.rafId !== null) cancelAnimationFrame(state.rafId);
    state.rafId = null;
    state.lastTimestamp = null;
    state.rafId = requestAnimationFrame(animationFrame);
  }

  function updatePlayButton() {
    playToggle.textContent = state.playing ? 'Pause' : 'Play';
    playToggle.setAttribute('aria-label', state.playing ? 'Pause animation' : 'Play animation');
    stageCard.classList.toggle('is-playing', state.playing);
  }

  function setPlaying(playing) {
    state.playing = playing;
    updatePlayButton();
    if (playing) {
      startLoop();
    } else {
      stopLoop();
    }
    render();
  }

  function resetMotion() {
    state.time = tStart;
    state.playing = false;
    state.lastTimestamp = null;
    stopLoop();
    updatePlayButton();
    renderControls();
    render();
  }

  function stepOneTick() {
    const lastTick = sampleCount - 1;
    // Step from the tick currently shown in the readouts to the next sample.
    const currentTick = Math.round((state.time - tStart) / dt);
    const nextTick = clamp(currentTick + 1, 0, lastTick);
    state.time = Math.min(tEnd, Math.max(tStart, tStart + nextTick * dt));
    if (state.playing) {
      state.playing = false;
      stopLoop();
      updatePlayButton();
    }
    render();
  }

  function applySettings(x0, v0, mass, springConstant) {
    state.x0Index = nearestIndex(data.x0Values, x0);
    state.v0Index = nearestIndex(data.v0Values, v0);
    state.massIndex = nearestIndex(data.massValues, mass);
    state.springIndex = nearestIndex(data.springValues, springConstant);
    x0Slider.value = String(data.x0Values[state.x0Index]);
    v0Slider.value = String(data.v0Values[state.v0Index]);
    massSlider.value = String(data.massValues[state.massIndex]);
    kSlider.value = String(data.springValues[state.springIndex]);
    centerStage();
    resetMotion();
  }

  function applyPreset(preset) {
    if (preset === null) return;
    applySettings(preset.x0, preset.v0, preset.m, preset.k);
  }

  [x0Slider, v0Slider, massSlider, kSlider].forEach(function (slider) {
    slider.addEventListener('input', function () {
      readControls();
      centerStage();
      resetMotion();
    });
  });

  window.addEventListener('resize', centerStage);

  presetButtons.forEach(function (button) {
    button.addEventListener('click', function () {
      applyPreset(findPreset(button.getAttribute('data-preset')));
    });
  });

  playToggle.addEventListener('click', function () {
    if (state.playing) {
      setPlaying(false);
    } else {
      if (state.time >= tEnd - 1e-9) state.time = tStart;
      setPlaying(true);
    }
  });

  stepButton.addEventListener('click', stepOneTick);

  restartButton.addEventListener('click', resetMotion);

  resetControls.addEventListener('click', function () {
    applyPreset(findPreset('right'));
  });

  timeScrub.addEventListener('input', function () {
    if (state.playing) {
      state.playing = false;
      stopLoop();
      updatePlayButton();
    }
    state.time = clamp(parseFloat(timeScrub.value), tStart, tEnd);
    render();
  });

  speedSelect.addEventListener('change', function () {
    const parsed = parseFloat(speedSelect.value);
    state.speed = Number.isFinite(parsed) && parsed > 0 ? parsed : 1;
  });

  document.addEventListener('visibilitychange', function () {
    if (document.hidden) {
      stopLoop();
    } else if (state.playing) {
      startLoop();
    }
  });

  applySettings(
    data.x0Values[state.x0Index],
    data.v0Values[state.v0Index],
    data.massValues[state.massIndex],
    data.springValues[state.springIndex]
  );
}());"#;

const LESSON_HTML: &str = r##"<section class="lesson" id="lesson" aria-labelledby="lesson-title">
  <div class="lesson-intro">
    <div>
      <p class="section-kicker lesson-kicker">Read the motion</p>
      <h2 id="lesson-title">What the cart is doing, and why.</h2>
    </div>
    <div>
      <p class="lesson-lede">The studio gives you the motion. This walkthrough teaches you to read it: start with what you can see, then explain why it happens, then write the equations. Every question can be tested with the controls above.</p>
      <a class="lesson-back-link" href="#studio">↑ Back to the interactive cart</a>
    </div>
  </div>

  <div class="lesson-defaults">
    <span class="defaults-badge">Worked examples</span>
    <p><strong>Unless a step says otherwise, everything below uses the default setup:</strong> <span class="inline-math">m = 1.00 kg</span>, <span class="inline-math">k = 4.00 N/m</span>, <span class="inline-math">x<sub>0</sub> = 0 m</span>, and the <strong>Right +1 m/s</strong> preset. These are fixed worked examples; the live studio above may show different values after you move a slider.</p>
  </div>

  <section class="lesson-block" id="lesson-omega" aria-labelledby="lesson-omega-title">
    <div class="lesson-q-head">
      <span class="lesson-q-num" aria-hidden="true">1</span>
      <div>
        <p class="section-kicker lesson-kicker">The rhythm</p>
        <h3 id="lesson-omega-title">Why does the cart repeat its motion every 3.142 seconds?</h3>
      </div>
    </div>
    <div class="lesson-copy">
      <p class="lesson-lead">Picture a dot moving around a circle. Its shadow on a line moves back and forth. The shadow slows down at the ends and moves fastest through the center, just like the cart. The dot’s angle tells you where you are in the cycle. We call that angle the <strong>phase</strong>.</p>
      <p><strong>Angular frequency</strong> tells you how quickly that angle advances. A full turn is <span class="inline-math">2π</span> radians. With the default angular frequency of <strong>2 radians per second</strong>, a full cycle takes <span class="math-line">2π ÷ 2 = 3.142 s</span>. That’s the <strong>period</strong>. In cycles per second, the same motion has a frequency of about <strong>0.318 Hz</strong>.</p>
      <p>For the <strong>Right +1 m/s</strong> preset, position is <span class="math-line">x(t) = 0.5 sin(2t)</span>, with <span class="inline-math">t</span> in seconds and <span class="inline-math">x</span> in meters. The <strong>0.5</strong> is the <strong>amplitude</strong>, the farthest the cart gets from center. The <strong>2</strong> tells you how quickly the input to the sine advances through a cycle.</p>
    </div>

    <div class="lesson-table-wrap">
      <table class="lesson-table">
        <caption>Worked example · default Right +1 m/s run · exact values at key times</caption>
        <thead><tr><th scope="col">Time</th><th scope="col">Position</th><th scope="col">Velocity</th></tr></thead>
        <tbody>
          <tr><td>0.000 s</td><td>Center</td><td>+1 m/s</td></tr>
          <tr><td>0.785 s</td><td>Rightmost point, +0.50 m</td><td>0 m/s</td></tr>
          <tr><td>1.571 s</td><td>Center</td><td>−1 m/s</td></tr>
          <tr><td>2.356 s</td><td>Leftmost point, −0.50 m</td><td>0 m/s</td></tr>
          <tr><td>3.142 s</td><td>Center</td><td>+1 m/s</td></tr>
        </tbody>
      </table>
    </div>
    <div class="lesson-copy">
      <p>At <strong>1.571 s</strong> the cart is back at the same position it had at <strong>0.000 s</strong>—but it is going the opposite direction: <span class="inline-math">v</span> has flipped from <strong>+1 m/s</strong> to <strong>−1 m/s</strong>. At <strong>3.142 s</strong> both its position and its velocity match the starting state, so one full cycle is complete.</p>
    </div>
    <div class="try-it"><span class="try-it-mark">Try it</span><p>Use <strong>Restart</strong>, then move the timeline scrubber to the nearest ticks: <strong>0.79 s</strong>, <strong>1.57 s</strong>, <strong>2.36 s</strong>, and <strong>3.14 s</strong>. The scrubber moves in 0.01 s steps, so these are the closest samples to the exact times in the table; use <strong>Step +0.01 s</strong> to land on a tick. Press <strong>Play</strong> only when you want continuous motion.</p></div>

    <div class="lesson-subhead"><span class="subhead-rule" aria-hidden="true"></span><h4>What sets the rhythm?</h4></div>
    <div class="lesson-copy">
      <p>The spring constant <span class="inline-math">k</span> measures stiffness. At the default <strong>4 N/m</strong>, stretching or compressing the spring by <strong>0.10&nbsp;m</strong> produces a <strong>0.40&nbsp;N</strong> force toward equilibrium. A stiffer spring produces more force at the same displacement. A heavier cart gets less acceleration from the same force.</p>
    </div>
    <div class="force-example">
      <p><strong>Hooke’s law</strong> writes the spring force as <span class="math-line">F = −kx</span>. <strong>Newton’s second law</strong> writes <span class="math-line">F = ma</span>. Setting them equal gives <span class="math-line">ma = −kx</span>, so <span class="math-line">a = −(k/m)x</span>.</p>
      <p>The minus sign is the restoring direction: when <span class="inline-math">x</span> is positive (right of center), the force and acceleration point left; when <span class="inline-math">x</span> is negative, they point right. The acceleration always points back toward equilibrium.</p>
    </div>
    <details class="lesson-details">
      <summary>Derive ω = √(k/m) from the sine solution</summary>
      <div class="lesson-details-body">
        <p>First use a scaling picture. If the same swing takes half as much time, the motion is twice as fast. At corresponding points in the swing, the velocity is twice as large. Acceleration is the rate of change of velocity, so with twice the velocity change in half the time, acceleration is four times as large.</p>
        <p>Now start from a sine-shaped position with amplitude <span class="inline-math">A</span> and phase <span class="inline-math">φ</span>:</p>
        <span class="math-line derivation-line">x(t) = A sin(ωt + φ)</span>
        <p>Differentiate once. Each time derivative of <span class="inline-math">sin(ωt)</span> brings out a factor of <span class="inline-math">ω</span>:</p>
        <span class="math-line derivation-line">v(t) = dx/dt = Aω cos(ωt + φ)</span>
        <p>Differentiate again. A second factor of <span class="inline-math">ω</span> comes out, and the sine returns with a minus sign:</p>
        <span class="math-line derivation-line">a(t) = dv/dt = −Aω² sin(ωt + φ) = −ω² x(t)</span>
        <p>Hooke’s law and Newton’s second law already gave <span class="math-line">a = −(k/m)x</span>. Matching the two expressions for acceleration gives <span class="math-line">−ω²x = −(k/m)x</span>, so <span class="math-line">ω² = k/m</span> and therefore <span class="math-line">ω = √(k/m)</span>.</p>
      </div>
    </details>
  </section>

  <section class="lesson-block" id="lesson-frame" aria-labelledby="lesson-frame-title">
    <div class="lesson-q-head">
      <span class="lesson-q-num" aria-hidden="true">2</span>
      <div>
        <p class="section-kicker lesson-kicker">A paused frame</p>
        <h3 id="lesson-frame-title">How can it move left while accelerating right?</h3>
      </div>
    </div>
    <div class="lesson-copy">
      <p>Pause the default <strong>Right +1 m/s</strong> run at <span class="inline-math">t = 2.04 s</span>. Three readings tell the whole story: where the cart is, which way it is moving, and which way its velocity is changing.</p>
    </div>
    <div class="frame-card">
      <div class="frame-head"><strong>Worked frame · default Right +1 m/s run</strong><span>t = 2.04 s (tick 204)</span></div>
      <div class="frame-readings">
        <div class="frame-reading"><span class="frame-reading-label">Position, x</span><span class="frame-reading-value">−0.403 m</span><p>The cart is left of equilibrium, so the spring is compressed and pushes it to the right.</p></div>
        <div class="frame-reading"><span class="frame-reading-label">Velocity, v</span><span class="frame-reading-value">−0.591 m/s</span><p>The negative sign says the cart is moving left.</p></div>
        <div class="frame-reading"><span class="frame-reading-label">Acceleration, a</span><span class="frame-reading-value">+1.613 m/s²</span><p>The positive sign says the velocity is changing toward the right. The leftward speed is falling, and the cart will turn around near 2.36 s.</p></div>
      </div>
    </div>
    <div class="lesson-copy frame-copy">
      <p>This is not a contradiction. <strong>Velocity</strong> says how the position is changing right now; <strong>acceleration</strong> says how the velocity is changing. A left-moving cart with a right-pointing acceleration is slowing down on its way to the leftmost point. At the turnaround near <strong>2.36 s</strong>, its velocity reaches zero before it heads back to the right.</p>
    </div>
    <div class="slope-pair">
      <div class="slope-card"><strong>On the position plot:</strong> the slope of <span class="inline-math">x(t)</span> gives velocity <span class="inline-math">v(t)</span>. At 2.04 s the curve slopes downward, matching <span class="inline-math">v = −0.591 m/s</span>.</div>
      <div class="slope-card"><strong>On the velocity plot:</strong> the slope of <span class="inline-math">v(t)</span> gives acceleration <span class="inline-math">a(t)</span>. At 2.04 s the curve slopes upward, matching <span class="inline-math">a = +1.613 m/s²</span>.</div>
    </div>
    <div class="energy-card">
      <div class="energy-head"><strong>Where the 0.500 J is sitting</strong><span>E = ½mv² + ½kx²</span></div>
      <div class="energy-bar" role="img" aria-label="About 35 percent kinetic energy and 65 percent spring potential energy"><span class="energy-kinetic" style="width:35%"></span><span class="energy-spring" style="width:65%"></span></div>
      <div class="energy-legend"><span><i class="energy-dot kinetic" aria-hidden="true"></i>Kinetic, ½mv² ≈ 0.175 J (about 35%)</span><span><i class="energy-dot spring" aria-hidden="true"></i>Spring potential, ½kx² ≈ 0.325 J (about 65%)</span></div>
      <p class="energy-copy">Energy shifts between these two forms as the cart moves. At a center crossing, <span class="inline-math">x = 0</span> and all 0.500 J is kinetic. At a turnaround, <span class="inline-math">v = 0</span> and all 0.500 J is stored in the spring. The total stays fixed at 0.500 J for this frictionless model.</p>
    </div>
    <div class="try-it"><span class="try-it-mark">Try it</span><p>Choose <strong>Right +1 m/s</strong>, press <strong>Restart</strong>, then move the scrubber to <strong>2.04 s</strong> (or start at tick 0 and press <strong>Step +0.01 s</strong> 204 times). Compare the live readouts with the worked frame above, then scrub toward <strong>2.36 s</strong> and watch the velocity approach zero.</p></div>
  </section>

  <section class="lesson-block" id="lesson-controls" aria-labelledby="lesson-controls-title">
    <div class="lesson-q-head">
      <span class="lesson-q-num" aria-hidden="true">3</span>
      <div>
        <p class="section-kicker lesson-kicker">The controls</p>
        <h3 id="lesson-controls-title">Which sliders change the rhythm, and which change the starting state or the size of the swing?</h3>
      </div>
    </div>
    <div class="lesson-copy">
      <p><strong>Mass and stiffness set the natural frequency.</strong> With those fixed, the initial position and velocity set where in the cycle the cart starts and how far it swings.</p>
    </div>
    <div class="lesson-table-wrap">
      <table class="lesson-table slider-table">
        <caption>Worked guide · what each slider does</caption>
        <thead><tr><th scope="col">Slider</th><th scope="col">What it sets</th><th scope="col">What changes</th></tr></thead>
        <tbody>
          <tr><td>Cart mass, <span class="inline-math">m</span></td><td>Inertia and rhythm</td><td>A heavier cart has a lower <span class="inline-math">ω = √(k/m)</span>, so the period is longer. From equilibrium with a fixed <span class="inline-math">v<sub>0</sub></span>, it also swings farther: <span class="inline-math">A = |v<sub>0</sub>|√(m/k)</span>.</td></tr>
          <tr><td>Spring constant, <span class="inline-math">k</span></td><td>Stiffness and rhythm</td><td>A stiffer spring has a higher <span class="inline-math">ω</span>, so the period is shorter. From equilibrium with a fixed <span class="inline-math">v<sub>0</sub></span>, the turning distance is smaller: <span class="inline-math">A = |v<sub>0</sub>|√(m/k)</span>.</td></tr>
          <tr><td>Initial position, <span class="inline-math">x<sub>0</sub></span></td><td>Starting point in the cycle</td><td>Moves the start away from the center and changes the initial spring energy. With <span class="inline-math">v<sub>0</sub> = 0</span>, the amplitude is <span class="inline-math">A = |x<sub>0</sub>|</span>; the period is unchanged.</td></tr>
          <tr><td>Initial velocity, <span class="inline-math">v<sub>0</sub></span></td><td>Starting direction and speed</td><td>Flips which way the cycle begins. With <span class="inline-math">x<sub>0</sub> = 0</span>, the amplitude is <span class="inline-math">A = |v<sub>0</sub>|/ω</span> and the energy is <span class="inline-math">E = ½mv<sub>0</sub>²</span>; the period is unchanged.</td></tr>
        </tbody>
      </table>
    </div>
    <div class="lesson-copy">
      <p>For any starting state, the amplitude follows from energy conservation: <span class="math-line">A = √(x<sub>0</sub>² + (v<sub>0</sub>/ω)²)</span>. That is why changing <span class="inline-math">x<sub>0</sub></span> or <span class="inline-math">v<sub>0</sub></span> changes the size of the swing, while changing <span class="inline-math">m</span> or <span class="inline-math">k</span> changes the rhythm.</p>
    </div>
    <div class="preset-compare">
      <article class="compare-card">
        <h4>Preset · Right +1 m/s</h4>
        <strong>Starts at the center</strong>
        <dl class="compare-stats"><div><dt>Start</dt><dd>x = 0, v = +1 m/s</dd></div><div><dt>Amplitude</dt><dd>0.50 m</dd></div><div><dt>Period</dt><dd>3.142 s</dd></div></dl>
      </article>
      <article class="compare-card">
        <h4>Preset · Released at +0.4 m</h4>
        <strong>Starts at a turnaround</strong>
        <dl class="compare-stats"><div><dt>Start</dt><dd>x = +0.4 m, v = 0</dd></div><div><dt>Amplitude</dt><dd>0.40 m</dd></div><div><dt>Period</dt><dd>3.142 s</dd></div></dl>
      </article>
    </div>
    <div class="lesson-copy">
      <p>Both presets use <span class="inline-math">m = 1.00 kg</span> and <span class="inline-math">k = 4.00 N/m</span>, so both have the same <strong>3.142 s</strong> period. The first starts at the center with a <strong>0.50 m</strong> amplitude; the second starts at a turnaround with a <strong>0.40 m</strong> amplitude. The starting state chooses a different place in the same cycle and a different size of swing.</p>
    </div>
  </section>

  <section class="lesson-experiments" id="lesson-experiments" aria-labelledby="lesson-experiments-title">
    <div class="lesson-intro experiments-intro">
      <div>
        <p class="section-kicker lesson-kicker">Try it yourself</p>
        <h3 id="lesson-experiments-title">Experiments with the existing controls</h3>
      </div>
      <p class="lesson-lede">Make a prediction first. Then try it in the studio above and open the answer only after you have tested your idea. Each experiment starts from the default setup unless a step says otherwise.</p>
    </div>
    <div class="experiment-grid">
      <article class="experiment-card">
        <div class="experiment-top"><span class="experiment-num" aria-hidden="true">01</span><span class="example-tag">Default setup</span></div>
        <h4>Halve the starting velocity</h4>
        <p class="experiment-try">Keep the cart at equilibrium and change <span class="inline-math">v<sub>0</sub></span> from <strong>+1</strong> to <strong>+0.5 m/s</strong>.</p>
        <p class="experiment-predict"><strong>Predict:</strong> what happens to the amplitude, the period, and the energy?</p>
        <details class="lesson-details answer-details">
          <summary>Show answer</summary>
          <div class="lesson-details-body">
            <p>The amplitude halves to <strong>0.25 m</strong>, the period stays at <strong>3.142 s</strong>, and the energy falls to <strong>0.125 J</strong> because it scales with speed squared: <span class="inline-math">E = ½mv<sub>0</sub>²</span>.</p>
          </div>
        </details>
      </article>
      <article class="experiment-card">
        <div class="experiment-top"><span class="experiment-num" aria-hidden="true">02</span><span class="example-tag">Defaults, then raise k</span></div>
        <h4>Change the spring stiffness</h4>
        <p class="experiment-try">Reset to the defaults, then raise <span class="inline-math">k</span> while holding mass and the starting state fixed—for example, <strong>k = 6 N/m</strong> with <span class="inline-math">m = 1.00 kg</span>, <span class="inline-math">x<sub>0</sub> = 0</span>, and <span class="inline-math">v<sub>0</sub> = +1.00 m/s</span>.</p>
        <p class="experiment-predict"><strong>Predict:</strong> which way do the period and the turning distance move—longer or shorter, larger or smaller?</p>
        <details class="lesson-details answer-details">
          <summary>Show answer</summary>
          <div class="lesson-details-body">
            <p><strong>Both shrink</strong> for this start at equilibrium with fixed velocity. The period becomes <span class="inline-math">2π√(m/k)</span>, so a stiffer spring beats faster; the amplitude becomes <span class="inline-math">|v<sub>0</sub>|√(m/k)</span>, so the cart turns around closer to center. At <span class="inline-math">k = 6 N/m</span>, the worked values are about <strong>2.565 s</strong> and <strong>0.408 m</strong>.</p>
          </div>
        </details>
      </article>
      <article class="experiment-card">
        <div class="experiment-top"><span class="experiment-num" aria-hidden="true">03</span><span class="example-tag">Default setup</span></div>
        <h4>Look for the full cycle</h4>
        <p class="experiment-try">Start with <strong>Right +1 m/s</strong> and find the first two center crossings after launch. Use the velocity arrow to see which way the cart is moving at each one.</p>
        <p class="experiment-predict"><strong>Predict:</strong> which crossing completes a full cycle, and how do you know from the arrow?</p>
        <details class="lesson-details answer-details">
          <summary>Show answer</summary>
          <div class="lesson-details-body">
            <p>The first center crossing is near <strong>1.571 s</strong> (nearest scrubber tick: 1.57 s). The cart is at <span class="inline-math">x = 0</span> with <span class="inline-math">v = −1 m/s</span>, and the arrow points <strong>left</strong>—this is only half a cycle. The second crossing is near <strong>3.142 s</strong> (nearest tick: 3.14 s). The cart is at <span class="inline-math">x = 0</span> with <span class="inline-math">v = +1 m/s</span>, and the arrow points <strong>right</strong>, matching the launch. That second crossing completes the full cycle.</p>
          </div>
        </details>
      </article>
    </div>
  </section>

  <section class="next-lab" aria-labelledby="next-lab-title">
    <div class="next-lab-mark" aria-hidden="true">→</div>
    <div>
      <p class="next-lab-kicker">Next · Lab 2</p>
      <h3 id="next-lab-title">From exact samples to step-by-step estimates</h3>
      <p>The 801 points are samples of the exact formula at times from 0 to 8 seconds, inclusive, spaced 0.01 seconds apart. Each sample can be calculated directly from its time. In the next lab, we’ll estimate each new state from the previous state and use the exact curve and conserved energy to check how well that works.</p>
    </div>
  </section>
</section>
"##;

const STYLE: &str = r#"<style>
:root {
  --paper: #f2ede2;
  --paper-deep: #e8e0cf;
  --card: #fffdf8;
  --plot-bg: #fcfaf4;
  --ink: #1c2a31;
  --ink-soft: #33464d;
  --muted: #586466;
  --faint: #756f64;
  --rule: #dbd2c2;
  --rule-soft: #ece5d9;
  --run-right: #0b6e99;
  --run-left: #c24a1a;
  --run-rest: #58636e;
  --guide: #7c6b57;
  --accent: #b34b24;
  --deep: #13272d;
  --cream: #f7f1e4;
  --font-display: "Iowan Old Style", "Palatino Linotype", "Book Antiqua", Palatino, Georgia, serif;
  --font-sans: -apple-system, BlinkMacSystemFont, "Segoe UI", "Helvetica Neue", Arial, sans-serif;
  --font-mono: ui-monospace, "SFMono-Regular", "Cascadia Code", Menlo, Consolas, monospace;
  --shadow-card: 0 14px 36px rgba(58, 44, 24, .06);
}

*, *::before, *::after { box-sizing: border-box; }
html { scroll-behavior: smooth; }
body {
  margin: 0;
  color: var(--ink);
  background:
    radial-gradient(1100px 540px at 88% 8%, #f8f4eb 0%, rgba(248, 244, 235, 0) 62%),
    var(--paper);
  font-family: var(--font-sans);
  font-size: 16px;
  line-height: 1.6;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}
.wrap { width: min(1340px, calc(100% - 64px)); margin-inline: auto; }
.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}
sub { line-height: 0; }
.inline-math, .math {
  font-family: "STIX Two Text", "Cambria Math", Cambria, Georgia, var(--font-display);
  font-style: italic;
  font-size: 1.04em;
  letter-spacing: .005em;
  white-space: nowrap;
}
.inline-math sub, .math sub { font-size: .68em; line-height: 0; font-style: normal; }

/* Hero */
.hero {
  position: relative;
  overflow: hidden;
  padding: 22px 0 36px;
  color: var(--cream);
  background:
    radial-gradient(900px 420px at 88% -10%, rgba(236, 164, 92, .24), transparent 62%),
    radial-gradient(720px 360px at 4% 112%, rgba(27, 130, 160, .28), transparent 62%),
    linear-gradient(135deg, #13272d 0%, #172f35 55%, #102329 100%);
}
.hero::before {
  content: "";
  position: absolute;
  inset: 0;
  background-image:
    linear-gradient(rgba(255, 255, 255, .035) 1px, transparent 1px),
    linear-gradient(90deg, rgba(255, 255, 255, .035) 1px, transparent 1px);
  background-size: 44px 44px;
  -webkit-mask-image: linear-gradient(to bottom, rgba(0, 0, 0, .85), transparent 88%);
  mask-image: linear-gradient(to bottom, rgba(0, 0, 0, .85), transparent 88%);
  pointer-events: none;
}
.hero .wrap { position: relative; z-index: 1; }
.topline {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 16px;
  padding-bottom: 24px;
  border-bottom: 1px solid rgba(247, 241, 228, .14);
}
.brand {
  display: inline-flex;
  align-items: center;
  gap: 11px;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: .16em;
  text-transform: uppercase;
  color: #f4ead7;
}
.brand-icon { width: 38px; height: 16px; color: #f0ba7a; flex: none; }
.lab-id {
  padding: 7px 12px;
  border: 1px solid rgba(247, 241, 228, .22);
  border-radius: 999px;
  color: #d2ddd9;
  font-family: var(--font-mono);
  font-size: 11.5px;
  letter-spacing: .08em;
  text-transform: uppercase;
  white-space: nowrap;
}
.topline-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 8px 14px;
}
.course-link {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 2px;
  border-bottom: 1px solid transparent;
  color: #d2ddd9;
  font-family: var(--font-mono);
  font-size: 11.5px;
  letter-spacing: .06em;
  line-height: 1.3;
  text-decoration: none;
  text-transform: uppercase;
  white-space: nowrap;
  transition: color .15s ease, border-color .15s ease;
}
.course-link:hover { color: #fffaf0; border-bottom-color: #efc38c; }
.course-link:focus-visible {
  outline: 3px solid rgba(240, 186, 122, .4);
  outline-offset: 4px;
  border-radius: 4px;
}
.hero-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.55fr) minmax(260px, .62fr);
  gap: 44px;
  align-items: end;
  padding-top: 34px;
}
.eyebrow {
  margin: 0 0 12px;
  color: #f0ba7a;
  font-size: 12.5px;
  font-weight: 700;
  letter-spacing: .16em;
  text-transform: uppercase;
}
.hero h1 {
  margin: 0;
  color: #fffaf0;
  font-family: var(--font-display);
  font-size: clamp(2.9rem, 5.6vw, 4.95rem);
  font-weight: 600;
  line-height: .96;
  letter-spacing: -.03em;
  text-wrap: balance;
}
.hero h1 span {
  display: block;
  color: #f1c58a;
  font-style: italic;
  font-weight: 500;
}
.lede {
  max-width: 720px;
  margin: 20px 0 0;
  color: #c8d5d2;
  font-size: clamp(1rem, 1.25vw, 1.16rem);
  line-height: 1.65;
}
.lede .inline-math { color: #f5d3a4; }
.hero-facts {
  display: grid;
  border-top: 1px solid rgba(247, 241, 228, .22);
  border-bottom: 1px solid rgba(247, 241, 228, .22);
}
.hero-fact {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 16px;
  padding: 14px 2px;
  border-bottom: 1px solid rgba(247, 241, 228, .12);
}
.hero-fact:last-child { border-bottom: 0; }
.fact-value {
  color: #fffaf0;
  font-family: var(--font-display);
  font-size: 1.65rem;
  font-weight: 600;
  line-height: 1.2;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.fact-value small {
  margin-left: 3px;
  color: #efc38c;
  font-family: var(--font-sans);
  font-size: .66rem;
  font-weight: 700;
  letter-spacing: .07em;
  text-transform: uppercase;
}
.fact-label {
  max-width: 130px;
  color: #aebfbc;
  font-size: .78rem;
  line-height: 1.35;
  text-align: right;
}

/* Interactive studio */
.studio { margin-top: 28px; }
.studio-head {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 24px;
  align-items: end;
  margin-bottom: 18px;
}
.studio-kicker { color: #176174; }
.studio-head h2 {
  max-width: 18ch;
  margin: 0 0 8px;
  font-family: var(--font-display);
  font-size: clamp(2rem, 3.5vw, 3.05rem);
  font-weight: 600;
  line-height: 1.02;
  letter-spacing: -.027em;
  text-wrap: balance;
}
.studio-lede {
  max-width: 68ch;
  margin: 0;
  color: var(--ink-soft);
  font-size: .97rem;
  line-height: 1.65;
}
.preset-group {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 8px;
  max-width: 480px;
}
.preset {
  appearance: none;
  -webkit-appearance: none;
  padding: 8px 13px;
  border: 1px solid var(--rule);
  border-radius: 999px;
  background: #fbf8f0;
  color: var(--ink-soft);
  font-family: var(--font-sans);
  font-size: .76rem;
  font-weight: 700;
  line-height: 1.2;
  white-space: nowrap;
  cursor: pointer;
  transition: background .15s ease, border-color .15s ease, color .15s ease, transform .15s ease;
}
.preset:hover { background: #fffdf8; border-color: #b9ad9a; transform: translateY(-1px); }
.preset.is-active { background: var(--deep); border-color: var(--deep); color: #fffaf0; }
.preset:focus-visible, .transport-btn:focus-visible, .control-reset:focus-visible, .speed-control select:focus-visible {
  outline: 3px solid rgba(179, 75, 36, .35);
  outline-offset: 2px;
}
.studio-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.62fr) minmax(330px, .78fr);
  gap: 18px;
  align-items: stretch;
}
.stage-card {
  display: flex;
  flex-direction: column;
  min-width: 0;
  padding: 16px 18px 16px;
  background: var(--card);
  border: 1px solid var(--rule);
  border-radius: 22px;
  box-shadow: var(--shadow-card);
}
.stage-top {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 6px 14px;
  padding: 2px 4px 9px;
}
.stage-title {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  color: var(--ink-soft);
  font-size: .8rem;
  font-weight: 700;
  letter-spacing: .015em;
}
.live-dot {
  width: 8px;
  height: 8px;
  flex: none;
  border-radius: 50%;
  background: #2a9d74;
  box-shadow: 0 0 0 4px rgba(42, 157, 116, .16);
}
.stage-card.is-playing .live-dot { animation: livePulse 2.2s ease-in-out infinite; }
@keyframes livePulse {
  0%, 100% { box-shadow: 0 0 0 3px rgba(42, 157, 116, .15); }
  50% { box-shadow: 0 0 0 6px rgba(42, 157, 116, .04); }
}
.stage-status {
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: .7rem;
  line-height: 1.45;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.stage-scroll {
  margin: 0 -4px;
  padding: 0 4px;
  overflow-x: auto;
  overscroll-behavior-x: contain;
  border-radius: 14px;
}
.stage-svg { display: block; width: 100%; height: auto; border-radius: 14px; }
.stage-dir { fill: #59686b; font-family: var(--font-mono); font-size: 15px; font-weight: 600; letter-spacing: .02em; }
.stage-soft { fill: #7d776c; font-family: var(--font-sans); font-size: 13px; font-weight: 600; letter-spacing: .015em; }
.stage-eq-line { stroke: #b8b0a2; stroke-width: 1.6; stroke-dasharray: 5 7; }
.stage-eq-label { fill: #6a655c; font-family: var(--font-sans); font-size: 14px; font-weight: 700; letter-spacing: .015em; }
.stage-spring { fill: none; stroke: #b25a24; stroke-width: 3.3; stroke-linecap: round; stroke-linejoin: round; }
.stage-cart-label { fill: #fffaf0; font-family: var(--font-sans); font-size: 16px; font-weight: 700; letter-spacing: .01em; }
.stage-arrow-line { stroke: #b34b24; stroke-width: 4; stroke-linecap: round; }
.stage-arrow-label { fill: #a54320; font-family: "STIX Two Text", "Cambria Math", Cambria, Georgia, var(--font-display); font-size: 19px; font-style: italic; font-weight: 700; }
.stage-tick { stroke: #9e978a; stroke-width: 1.5; stroke-linecap: round; }
.stage-tick.is-zero { stroke: #5f6c6f; stroke-width: 2; }
.stage-tick-label { fill: #6c6b65; font-family: var(--font-mono); font-size: 13px; font-weight: 500; font-variant-numeric: tabular-nums; }
.stage-tick-label.is-zero { fill: var(--ink); font-weight: 700; }
.readouts {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  margin-top: 11px;
  overflow: hidden;
  background: #fbf8f0;
  border: 1px solid var(--rule-soft);
  border-radius: 14px;
}
.readout { min-width: 0; padding: 9px 13px 10px; border-right: 1px solid var(--rule-soft); }
.readout:last-child { border-right: 0; }
.readout-label {
  display: block;
  color: var(--muted);
  font-size: 9.5px;
  font-weight: 750;
  letter-spacing: .095em;
  line-height: 1.4;
  text-transform: uppercase;
  white-space: nowrap;
}
.readout-label .inline-math { font-size: .95rem; letter-spacing: 0; text-transform: none; color: var(--ink-soft); }
.readout-value {
  display: flex;
  align-items: baseline;
  gap: 4px;
  margin-top: 1px;
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: 1rem;
  font-weight: 650;
  line-height: 1.35;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.readout-value small {
  color: var(--muted);
  font-family: var(--font-sans);
  font-size: .62rem;
  font-weight: 700;
  letter-spacing: .015em;
}
.readout-time .readout-value { color: #176174; }
.readout-energy .readout-value { color: #98521b; }
.transport {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 9px 10px;
  margin-top: 11px;
}
.transport-btn {
  appearance: none;
  -webkit-appearance: none;
  padding: 9px 14px;
  border: 1px solid var(--rule);
  border-radius: 11px;
  background: #fffdf8;
  color: var(--ink);
  font-family: var(--font-sans);
  font-size: .78rem;
  font-weight: 700;
  line-height: 1.2;
  white-space: nowrap;
  cursor: pointer;
  transition: background .15s ease, border-color .15s ease, transform .12s ease;
}
.transport-btn:hover { background: #f7f2e8; border-color: #bcb09e; }
.transport-btn:active { transform: translateY(1px); }
.transport-btn.primary { min-width: 78px; background: var(--deep); border-color: var(--deep); color: #fffaf0; }
.transport-btn.primary:hover { background: #1b3941; border-color: #1b3941; }
.transport-btn:disabled { opacity: .42; cursor: not-allowed; transform: none; }
.transport-btn:disabled:hover { background: #fffdf8; border-color: var(--rule); }
.step-amount {
  margin-left: 2px;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: .67rem;
  font-weight: 600;
  letter-spacing: -.02em;
}
.timeline-wrap { flex: 1 1 210px; min-width: 180px; padding: 0 4px; }
.timeline { display: block; width: 100%; height: 18px; margin: 0; accent-color: var(--accent); cursor: pointer; }
.timeline-ends {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  margin-top: 1px;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: .64rem;
  line-height: 1.35;
  font-variant-numeric: tabular-nums;
}
.timeline-ends #timeline-now { color: var(--ink-soft); font-weight: 700; }
.speed-control {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  color: var(--muted);
  font-size: .72rem;
  font-weight: 650;
  white-space: nowrap;
}
.speed-control select {
  appearance: none;
  -webkit-appearance: none;
  padding: 7px 25px 7px 10px;
  border: 1px solid var(--rule);
  border-radius: 9px;
  background-color: #fbf8f0;
  background-image:
    linear-gradient(45deg, transparent 50%, var(--muted) 50%),
    linear-gradient(135deg, var(--muted) 50%, transparent 50%);
  background-position: calc(100% - 13px) 50%, calc(100% - 9px) 50%;
  background-size: 4px 4px, 4px 4px;
  background-repeat: no-repeat;
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: .72rem;
  font-weight: 650;
  cursor: pointer;
}
.control-card {
  display: flex;
  flex-direction: column;
  min-width: 0;
  padding: 22px 23px 21px;
  border-radius: 22px;
  background:
    radial-gradient(360px 220px at 100% 0%, rgba(236, 164, 92, .16), transparent 65%),
    linear-gradient(155deg, #17323a 0%, #12282e 63%, #10242a 100%);
  color: #f7f1e4;
  box-shadow: 0 18px 44px rgba(17, 39, 45, .16);
}
.control-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 7px;
}
.control-head h3 {
  margin: 0;
  color: #fffaf0;
  font-family: var(--font-display);
  font-size: 1.62rem;
  font-weight: 600;
  line-height: 1.1;
  letter-spacing: -.015em;
}
.control-reset {
  appearance: none;
  -webkit-appearance: none;
  padding: 5px 10px;
  border: 1px solid rgba(247, 241, 228, .24);
  border-radius: 999px;
  background: transparent;
  color: #d9e3df;
  font-family: var(--font-sans);
  font-size: .67rem;
  font-weight: 700;
  letter-spacing: .03em;
  white-space: nowrap;
  cursor: pointer;
}
.control-reset:hover { background: rgba(255, 255, 255, .08); border-color: rgba(247, 241, 228, .42); }
.control-hint { margin: 0 0 16px; color: #b9cbc8; font-size: .82rem; line-height: 1.55; }
.control { margin-bottom: 13px; }
.control-pair {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
  margin-bottom: 14px;
}
.control-pair .control { margin-bottom: 0; }
.control-label {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 1px;
}
.control-label label { color: #d2dfdc; font-size: .74rem; font-weight: 650; line-height: 1.35; }
.control-label label .inline-math { color: #f4d3a6; font-size: 1.05em; }
.control-label output {
  color: #fff7e8;
  font-family: var(--font-mono);
  font-size: .78rem;
  font-weight: 700;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.control-pair .control-label { gap: 6px; }
.control-pair .control-label label { font-size: .71rem; }
.control-pair .control-label output { font-size: .75rem; }
.range {
  --range-accent: #e98b5d;
  --lo: 0%;
  --hi: 50%;
  -webkit-appearance: none;
  appearance: none;
  display: block;
  width: 100%;
  height: 22px;
  margin: 0;
  background: transparent;
  cursor: pointer;
}
.range-orange { --range-accent: #e98b5d; }
.range-gold { --range-accent: #efbd82; }
.range-teal { --range-accent: #5bb6c4; }
.range::-webkit-slider-runnable-track {
  width: 100%;
  height: 6px;
  border-radius: 999px;
  background: linear-gradient(to right, rgba(247, 241, 228, .2) 0 var(--lo), var(--range-accent) var(--lo) var(--hi), rgba(247, 241, 228, .2) var(--hi) 100%);
}
.range::-moz-range-track { width: 100%; height: 6px; border-radius: 999px; background: rgba(247, 241, 228, .2); }
.range::-moz-range-progress { height: 6px; border-radius: 999px; background: var(--range-accent); }
.range::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 20px;
  height: 20px;
  margin-top: -7px;
  border: 3px solid var(--range-accent);
  border-radius: 50%;
  background: #fffaf0;
  box-shadow: 0 2px 8px rgba(8, 24, 28, .35);
  cursor: grab;
}
.range::-moz-range-thumb {
  width: 15px;
  height: 15px;
  border: 3px solid var(--range-accent);
  border-radius: 50%;
  background: #fffaf0;
  box-shadow: 0 2px 8px rgba(8, 24, 28, .35);
  cursor: grab;
}
.range:focus-visible { outline: none; }
.range:focus-visible::-webkit-slider-thumb {
  box-shadow: 0 0 0 5px rgba(246, 187, 119, .28), 0 2px 8px rgba(8, 24, 28, .35);
}
.range:focus-visible::-moz-range-thumb {
  box-shadow: 0 0 0 5px rgba(246, 187, 119, .28), 0 2px 8px rgba(8, 24, 28, .35);
}
.control-scale {
  display: flex;
  justify-content: space-between;
  gap: 6px;
  margin-top: -3px;
  color: #96afab;
  font-size: .62rem;
  line-height: 1.35;
}
.control-summary {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  margin-top: auto;
  border-top: 1px solid rgba(247, 241, 228, .16);
  border-bottom: 1px solid rgba(247, 241, 228, .16);
}
.control-summary > div { display: flex; flex-direction: column; gap: 1px; padding: 9px 0 8px; }
.control-summary > div:nth-child(odd) { padding-right: 12px; border-right: 1px solid rgba(247, 241, 228, .12); }
.control-summary > div:nth-child(even) { padding-left: 14px; }
.control-summary > div:nth-child(-n+2) { border-bottom: 1px solid rgba(247, 241, 228, .12); }
.control-summary span {
  color: #9fb7b4;
  font-size: 9.5px;
  font-weight: 750;
  letter-spacing: .1em;
  line-height: 1.4;
  text-transform: uppercase;
}
.control-summary strong {
  color: #fff8ea;
  font-family: var(--font-mono);
  font-size: .8rem;
  font-weight: 650;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.omega-link {
  display: block;
  margin-top: 11px;
  padding: 10px 12px 11px;
  border: 1px solid rgba(247, 241, 228, .16);
  border-left: 3px solid #efbd82;
  border-radius: 10px;
  background: rgba(255, 255, 255, .045);
  color: #c8d8d5;
  font-size: .72rem;
  line-height: 1.5;
  text-decoration: none;
  transition: background .15s ease, border-color .15s ease;
}
.omega-link:hover { background: rgba(255, 255, 255, .085); border-color: rgba(247, 241, 228, .3); border-left-color: #fff0d6; }
.omega-link:focus-visible { outline: 3px solid rgba(240, 186, 122, .6); outline-offset: 2px; }
.omega-link-kicker {
  display: block;
  margin-bottom: 2px;
  color: #efbd82;
  font-size: 9px;
  font-weight: 800;
  letter-spacing: .12em;
  line-height: 1.4;
  text-transform: uppercase;
}
.omega-link-text { display: block; }
.omega-link-text strong { color: #fff8ea; font-weight: 700; }
.omega-link-cta {
  display: inline-block;
  margin-top: 4px;
  color: #f1c58a;
  font-weight: 750;
  border-bottom: 1px solid rgba(241, 197, 138, .45);
}
.omega-link:hover .omega-link-cta { border-bottom-color: #f1c58a; }
.noscript-note {
  margin: 14px 0 0;
  padding: 11px 14px;
  border: 1px solid #e2c9a6;
  border-radius: 12px;
  background: #fff5e6;
  color: #77451f;
  font-size: .82rem;
  line-height: 1.5;
}

/* Inquiry */
.inquiry {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 22px;
  align-items: start;
  margin-top: 32px;
  padding: 26px 30px 26px 26px;
  background: linear-gradient(100deg, #fffaf0 0%, #fffdf8 72%);
  border: 1px solid #e6d8c1;
  border-left: 6px solid var(--accent);
  border-radius: 6px 20px 20px 6px;
  box-shadow: 0 16px 38px rgba(65, 47, 24, .075);
}
.inquiry-mark {
  display: grid;
  place-items: center;
  width: 48px;
  height: 48px;
  padding-bottom: 3px;
  border-radius: 50%;
  background: var(--accent);
  color: #fff9ee;
  font-family: var(--font-display);
  font-size: 31px;
  font-weight: 600;
  line-height: 1;
  box-shadow: 0 6px 16px rgba(178, 74, 34, .24);
}
.section-kicker {
  margin: 0 0 7px;
  color: var(--accent);
  font-size: 11.5px;
  font-weight: 800;
  letter-spacing: .15em;
  line-height: 1.4;
  text-transform: uppercase;
}
.inquiry h2 {
  max-width: 63ch;
  margin: 0;
  color: var(--ink);
  font-family: var(--font-display);
  font-size: clamp(1.45rem, 2.45vw, 2.06rem);
  font-weight: 600;
  line-height: 1.24;
  letter-spacing: -.015em;
  text-wrap: balance;
}
.inquiry-hint {
  margin: 10px 0 0;
  color: var(--muted);
  font-size: .88rem;
  line-height: 1.55;
}
.inquiry-hint strong { color: var(--ink-soft); font-weight: 700; }

/* Workspace */
.workspace {
  display: grid;
  grid-template-columns: 356px minmax(0, 1fr);
  gap: 28px;
  align-items: start;
  margin-top: 28px;
}
.panel {
  background: var(--card);
  border: 1px solid var(--rule);
  border-radius: 20px;
  box-shadow: var(--shadow-card);
}
.setup { padding: 25px 24px 24px; }
.setup-kicker { color: #176174; }
.setup h2 {
  margin: 0 0 7px;
  font-family: var(--font-display);
  font-size: 1.86rem;
  font-weight: 600;
  line-height: 1.08;
  letter-spacing: -.02em;
}
.setup-lede {
  margin: 0 0 17px;
  color: var(--muted);
  font-size: .86rem;
  line-height: 1.55;
}
.param-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  margin: 0;
  border-top: 1px solid var(--rule-soft);
  border-bottom: 1px solid var(--rule-soft);
}
.param { padding: 13px 0 12px; border-bottom: 1px solid var(--rule-soft); }
.param:nth-child(odd) { padding-right: 12px; border-right: 1px solid var(--rule-soft); }
.param:nth-child(even) { padding-left: 16px; }
.param:nth-last-child(-n+2) { border-bottom: 0; }
.param dt {
  color: var(--muted);
  font-size: 10.5px;
  font-weight: 750;
  letter-spacing: .095em;
  line-height: 1.35;
  text-transform: uppercase;
}
.param dt .sym {
  margin-left: 2px;
  color: var(--ink-soft);
  font-family: var(--font-display);
  font-size: 12.5px;
  font-style: italic;
  font-weight: 600;
  letter-spacing: 0;
  text-transform: none;
}
.param dd {
  margin: 4px 0 0;
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: 1.22rem;
  font-weight: 650;
  line-height: 1.35;
  letter-spacing: -.025em;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.param dd .unit {
  margin-left: 4px;
  color: var(--muted);
  font-family: var(--font-sans);
  font-size: .66rem;
  font-weight: 700;
  letter-spacing: .02em;
}
.sample-note {
  margin: 13px 0 19px;
  padding: 10px 12px;
  border-radius: 10px;
  background: #f5f1e7;
  color: var(--muted);
  font-size: .78rem;
  line-height: 1.5;
}
.sample-note strong { color: var(--ink-soft); font-weight: 700; }
.sample-note code, .setup-foot code {
  font-family: var(--font-mono);
  font-size: .92em;
  font-variant-numeric: tabular-nums;
}
.sample-note code { color: var(--ink-soft); white-space: nowrap; }
.table-heading {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 8px;
}
.table-heading h3 {
  margin: 0;
  font-family: var(--font-display);
  font-size: 1.2rem;
  font-weight: 600;
  line-height: 1.2;
  letter-spacing: -.005em;
}
.table-heading > span {
  color: var(--faint);
  font-size: 9.5px;
  font-weight: 750;
  letter-spacing: .09em;
  text-transform: uppercase;
  white-space: nowrap;
}
.table-wrap { overflow-x: auto; }
.start-table {
  width: 100%;
  border-collapse: collapse;
  font-size: .8rem;
}
.start-table th, .start-table td {
  padding: 9px 5px;
  border-top: 1px solid var(--rule-soft);
  text-align: right;
  vertical-align: middle;
}
.start-table thead th {
  padding: 0 5px 8px;
  border-top: 0;
  border-bottom: 1px solid var(--rule);
  color: var(--muted);
  font-size: 10.5px;
  font-weight: 750;
  letter-spacing: .045em;
  line-height: 1.3;
  text-transform: uppercase;
  white-space: nowrap;
}
.start-table thead th:first-child, .start-table tbody th { text-align: left; padding-left: 0; }
.start-table thead th:last-child, .start-table tbody td:last-child { padding-right: 0; }
.start-table thead .unit {
  display: block;
  margin-top: 1px;
  color: var(--faint);
  font-size: 9.5px;
  font-weight: 650;
  letter-spacing: .03em;
  text-transform: none;
}
.start-table tbody th {
  color: var(--ink);
  font-size: .78rem;
  font-weight: 650;
  white-space: nowrap;
}
.start-table tbody td {
  color: var(--ink-soft);
  font-family: var(--font-mono);
  font-size: .8rem;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.start-table tbody tr:last-child th, .start-table tbody tr:last-child td { border-bottom: 1px solid var(--rule-soft); }
.start-table .swatch { display: inline-block; margin-right: 7px; vertical-align: middle; }
.setup-foot {
  margin: 13px 0 0;
  color: var(--muted);
  font-size: .75rem;
  line-height: 1.52;
}
.setup-foot strong { color: var(--ink-soft); font-weight: 700; }

/* Legend and plots */
.plot-column { min-width: 0; }
.legend {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 20px;
  margin-bottom: 16px;
  padding: 11px 17px;
  background: #fbf8f0;
  border: 1px solid var(--rule);
  border-radius: 14px;
}
.legend-heading {
  margin-right: 1px;
  color: var(--faint);
  font-size: 10px;
  font-weight: 800;
  letter-spacing: .13em;
  text-transform: uppercase;
}
.legend-item {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  color: var(--ink-soft);
  font-size: .8rem;
  line-height: 1.35;
  white-space: nowrap;
}
.legend-item strong { font-weight: 700; }
.legend-value {
  margin-left: 5px;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: .72rem;
  font-variant-numeric: tabular-nums;
}
.legend-value sub { font-family: var(--font-sans); }
.swatch { display: block; flex: none; overflow: visible; }
.scroll-hint {
  display: none;
  margin: 0 0 8px;
  color: var(--muted);
  font-size: .76rem;
  line-height: 1.4;
}
.plot-card {
  margin: 0;
  padding: 19px 21px 12px;
  background: var(--card);
  border: 1px solid var(--rule);
  border-radius: 20px;
  box-shadow: var(--shadow-card);
}
.plot-card + .plot-card { margin-top: 17px; }
.plot-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px 14px;
  padding: 0 4px 5px;
}
.plot-title { display: flex; align-items: center; gap: 11px; min-width: 0; }
.plot-letter {
  display: grid;
  place-items: center;
  width: 29px;
  height: 29px;
  flex: none;
  border-radius: 50%;
  background: #173d45;
  color: #fffaf0;
  font-family: var(--font-mono);
  font-size: 12px;
  font-weight: 700;
}
.plot-head h3 {
  margin: 0;
  color: var(--ink);
  font-family: var(--font-display);
  font-size: clamp(1.35rem, 2vw, 1.62rem);
  font-weight: 600;
  line-height: 1.15;
  letter-spacing: -.01em;
}
.plot-meta {
  padding: 5px 10px;
  border: 1px solid var(--rule-soft);
  border-radius: 999px;
  background: #f7f3ea;
  color: var(--muted);
  font-size: 11.5px;
  font-weight: 600;
  line-height: 1.35;
  white-space: nowrap;
}
.plot-scroll {
  margin: 0 -4px;
  padding: 0 4px 2px;
  overflow-x: auto;
  overscroll-behavior-x: contain;
}
.plot-svg { display: block; width: 100%; min-width: 640px; height: auto; }
.plot-svg .plot-bg { fill: var(--plot-bg); }
.plot-svg .grid-line { stroke: #ebe4d8; stroke-width: 1; }
.plot-svg .zero-line { stroke: #a9a294; stroke-width: 1.35; }
.plot-svg .axis-line { stroke: #8b8579; stroke-width: 1.35; fill: none; }
.plot-svg .axis-tick { stroke: #8b8579; stroke-width: 1.2; }
.plot-svg .tick-label {
  fill: #566164;
  font-family: var(--font-mono);
  font-size: 14px;
  font-variant-numeric: tabular-nums;
}
.plot-svg .axis-title {
  fill: var(--ink);
  font-family: var(--font-sans);
  font-size: 15.5px;
  font-weight: 750;
  letter-spacing: .01em;
}
.plot-svg .turnaround-guide { stroke: var(--guide); stroke-width: 1.6; stroke-dasharray: 4 6; }
.plot-svg .turnaround-label {
  fill: #6d5e4c;
  font-family: var(--font-sans);
  font-size: 13.5px;
  font-weight: 700;
}
.traj { fill: none; stroke-linejoin: round; }
.traj-right { stroke: var(--run-right); stroke-width: 3; stroke-linecap: round; }
.traj-left { stroke: var(--run-left); stroke-width: 3; stroke-dasharray: 11 7; stroke-linecap: round; }
.traj-rest { stroke: var(--run-rest); stroke-width: 3.2; stroke-dasharray: 0.1 8.5; stroke-linecap: round; }
.traj-rest-halo { stroke: var(--plot-bg); stroke-width: 8.5; }
.plot-note {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  margin: 14px 4px 0;
  color: var(--muted);
  font-size: .79rem;
  line-height: 1.55;
}
.note-icon { flex: none; margin-top: 2px; overflow: visible; }
.note-icon line { stroke: var(--guide); stroke-width: 1.6; stroke-dasharray: 4 5; }

/* Debrief */
.debrief { margin-top: 48px; }
.section-intro {
  display: grid;
  grid-template-columns: minmax(0, .95fr) minmax(0, 1.05fr);
  gap: 36px;
  align-items: end;
  margin-bottom: 21px;
}
.debrief h2 {
  max-width: 20ch;
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(2rem, 3.5vw, 3rem);
  font-weight: 600;
  line-height: 1.05;
  letter-spacing: -.027em;
  text-wrap: balance;
}
.debrief-lede {
  justify-self: end;
  max-width: 61ch;
  margin: 0;
  color: var(--ink-soft);
  font-size: 1rem;
  line-height: 1.68;
}
.concept-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 18px;
}
.concept-card {
  position: relative;
  display: flex;
  flex-direction: column;
  padding: 23px 23px 24px;
  overflow: hidden;
  background: var(--card);
  border: 1px solid var(--rule);
  border-radius: 18px;
  box-shadow: 0 10px 28px rgba(58, 44, 24, .045);
}
.concept-card::before {
  content: "";
  position: absolute;
  top: 0;
  left: 23px;
  right: 23px;
  height: 3px;
  border-radius: 0 0 4px 4px;
}
.card-mirror::before { background: linear-gradient(90deg, var(--run-right) 0 48%, transparent 48% 52%, var(--run-left) 52% 100%); }
.card-rest::before { background: var(--run-rest); }
.card-energy::before { background: linear-gradient(90deg, #d08a36, #e4b36a); }
.card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 24px;
}
.card-no {
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: .1em;
}
.card-mark {
  display: grid;
  place-items: center;
  width: 36px;
  height: 36px;
  border-radius: 50%;
  font-family: var(--font-display);
  font-size: 1.22rem;
  font-style: italic;
  font-weight: 600;
  line-height: 1;
}
.card-mirror .card-mark { background: #e7f1f6; color: var(--run-right); }
.card-rest .card-mark { background: #eaedf0; color: var(--run-rest); font-style: normal; }
.card-energy .card-mark { background: #faecd8; color: #9c5a17; }
.concept-card h3 {
  margin: 0 0 10px;
  font-family: var(--font-display);
  font-size: 1.48rem;
  font-weight: 600;
  line-height: 1.15;
  letter-spacing: -.012em;
}
.concept-card p {
  margin: 0;
  color: var(--ink-soft);
  font-size: .91rem;
  line-height: 1.67;
}
.concept-card p + p { margin-top: 10px; }

/* Lesson */
.lesson { margin-top: 48px; }
.lesson-intro {
  display: grid;
  grid-template-columns: minmax(0, .95fr) minmax(0, 1.05fr);
  gap: 36px;
  align-items: end;
  margin-bottom: 18px;
}
.lesson-kicker { margin-bottom: 6px; color: #176174; }
.lesson-intro h2 {
  max-width: 21ch;
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(2rem, 3.5vw, 3rem);
  font-weight: 600;
  line-height: 1.05;
  letter-spacing: -.027em;
  text-wrap: balance;
}
.lesson-intro h3 {
  max-width: 22ch;
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(1.9rem, 3.2vw, 2.6rem);
  font-weight: 600;
  line-height: 1.07;
  letter-spacing: -.024em;
  text-wrap: balance;
}
.lesson-lede {
  justify-self: end;
  max-width: 64ch;
  margin: 0;
  color: var(--ink-soft);
  font-size: 1rem;
  line-height: 1.68;
}
.lesson-back-link {
  display: inline-flex;
  margin-top: 10px;
  border-bottom: 1px solid rgba(23, 97, 116, .35);
  color: #176174;
  font-size: .78rem;
  font-weight: 700;
  line-height: 1.35;
  text-decoration: none;
}
.lesson-back-link:hover { border-bottom-color: #176174; }
.lesson-defaults {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  margin-bottom: 16px;
  padding: 12px 15px;
  border: 1px solid #e2d3bc;
  border-left: 4px solid var(--accent);
  border-radius: 5px 14px 14px 5px;
  background: #fffaf0;
  color: var(--ink-soft);
  font-size: .82rem;
  line-height: 1.58;
}
.defaults-badge {
  flex: none;
  padding: 4px 9px;
  border-radius: 999px;
  background: var(--accent);
  color: #fffaf0;
  font-size: 9.5px;
  font-weight: 800;
  letter-spacing: .09em;
  line-height: 1.35;
  text-transform: uppercase;
  white-space: nowrap;
}
.lesson-defaults p { margin: 0; }
.lesson-defaults strong { color: var(--ink); font-weight: 700; }
.lesson-block {
  scroll-margin-top: 18px;
  margin-top: 16px;
  padding: 27px 30px 28px;
  background: var(--card);
  border: 1px solid var(--rule);
  border-radius: 20px;
  box-shadow: var(--shadow-card);
}
.lesson-q-head { display: flex; align-items: flex-start; gap: 15px; margin-bottom: 16px; }
.lesson-q-num {
  display: grid;
  place-items: center;
  width: 42px;
  height: 42px;
  flex: none;
  border: 1px solid rgba(23, 97, 116, .22);
  border-radius: 50%;
  background: #eef5f5;
  color: #176174;
  font-family: var(--font-mono);
  font-size: 13px;
  font-weight: 700;
  line-height: 1;
}
.lesson-q-head h3 {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(1.6rem, 2.6vw, 2.15rem);
  font-weight: 600;
  line-height: 1.12;
  letter-spacing: -.018em;
  text-wrap: balance;
}
.lesson-copy p {
  max-width: 80ch;
  margin: 0 0 12px;
  color: var(--ink-soft);
  font-size: 1rem;
  line-height: 1.72;
}
.lesson-copy p:last-child { margin-bottom: 0; }
.lesson-copy strong { color: var(--ink); font-weight: 700; }
.lesson-lead { color: var(--ink) !important; font-size: 1.04rem !important; }
.math-line {
  display: inline;
  padding: 1px 2px 2px;
  border-bottom: 2px solid #e4d5bd;
  border-radius: 3px;
  background: #f8f4ec;
  color: var(--ink);
  font-family: "STIX Two Text", "Cambria Math", Cambria, Georgia, serif;
  font-size: 1.06em;
  line-height: inherit;
  white-space: nowrap;
  -webkit-box-decoration-break: clone;
  box-decoration-break: clone;
}
.lesson-table-wrap {
  margin: 17px 0 13px;
  overflow-x: auto;
  border: 1px solid var(--rule-soft);
  border-radius: 14px;
  background: #fbf8f0;
}
.lesson-table { width: 100%; min-width: 500px; border-collapse: collapse; }
.lesson-table caption {
  padding: 10px 14px 9px;
  background: #fffdf8;
  border-bottom: 1px solid var(--rule-soft);
  color: var(--muted);
  font-size: .71rem;
  font-weight: 700;
  letter-spacing: .02em;
  line-height: 1.45;
  text-align: left;
  caption-side: top;
}
.lesson-table th {
  padding: 8px 14px;
  background: #fffdf8;
  border-bottom: 1px solid var(--rule);
  color: var(--muted);
  font-size: 9.5px;
  font-weight: 800;
  letter-spacing: .1em;
  line-height: 1.4;
  text-align: left;
  text-transform: uppercase;
  white-space: nowrap;
}
.lesson-table td {
  padding: 10px 14px;
  border-top: 1px solid var(--rule-soft);
  color: var(--ink-soft);
  font-size: .86rem;
  line-height: 1.5;
  vertical-align: top;
}
.lesson-table td:first-child, .lesson-table td:last-child {
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: .8rem;
  font-weight: 650;
  white-space: nowrap;
}
.slider-table { min-width: 720px; }
.slider-table td:first-child, .slider-table td:last-child {
  font-family: var(--font-sans);
  font-size: .86rem;
  font-weight: 400;
  white-space: normal;
}
.slider-table td:first-child { color: var(--ink); font-weight: 700; white-space: nowrap; }
.try-it {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  margin-top: 14px;
  padding: 11px 13px;
  border: 1px solid #d6e2df;
  border-radius: 12px;
  background: #f3f8f7;
}
.try-it-mark {
  flex: none;
  padding: 3px 8px;
  border-radius: 999px;
  background: #176174;
  color: #fffaf0;
  font-size: 9px;
  font-weight: 800;
  letter-spacing: .09em;
  line-height: 1.45;
  text-transform: uppercase;
  white-space: nowrap;
}
.try-it p { margin: 0; color: var(--ink-soft); font-size: .86rem; line-height: 1.62; }
.lesson-subhead { display: flex; align-items: center; gap: 12px; margin: 24px 0 12px; }
.subhead-rule { width: 30px; height: 2px; flex: none; border-radius: 2px; background: var(--accent); }
.lesson-subhead h4 {
  margin: 0;
  font-family: var(--font-display);
  font-size: 1.55rem;
  font-weight: 600;
  line-height: 1.15;
  letter-spacing: -.015em;
}
.force-example {
  margin-top: 15px;
  padding: 14px 16px 15px;
  border: 1px solid var(--rule-soft);
  border-left: 4px solid var(--accent);
  border-radius: 4px 13px 13px 4px;
  background: #fbf8f0;
}
.force-example p { margin: 0 0 8px; color: var(--ink-soft); font-size: .93rem; line-height: 1.7; }
.force-example p:last-child { margin-bottom: 0; }
.force-example strong { color: var(--ink); font-weight: 700; }
.lesson-details {
  margin-top: 16px;
  overflow: hidden;
  border: 1px solid var(--rule);
  border-radius: 13px;
  background: #fbf8f0;
}
.lesson-details summary {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 15px;
  color: var(--ink);
  font-size: .87rem;
  font-weight: 700;
  line-height: 1.4;
  list-style: none;
  cursor: pointer;
}
.lesson-details summary::-webkit-details-marker { display: none; }
.lesson-details summary::before {
  content: "+";
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  flex: none;
  border-radius: 50%;
  background: var(--deep);
  color: #fffaf0;
  font-family: var(--font-mono);
  font-size: 14px;
  font-weight: 600;
  line-height: 1;
}
.lesson-details[open] summary::before { content: "−"; }
.lesson-details summary:hover { background: #fffdf8; }
.lesson-details summary:focus-visible { outline: 3px solid rgba(179, 75, 36, .32); outline-offset: -3px; }
.lesson-details-body {
  padding: 2px 18px 18px 47px;
  border-top: 1px solid var(--rule-soft);
  background: #fffdf8;
}
.lesson-details-body p { margin: 12px 0 0; color: var(--ink-soft); font-size: .92rem; line-height: 1.7; }
.derivation-line {
  display: block;
  width: fit-content;
  margin: 9px 0 2px;
  padding: 5px 10px;
  border-bottom: 0;
  border-radius: 6px;
  background: #f3eee4;
  font-size: 1.1rem;
}
.frame-card {
  margin-top: 14px;
  overflow: hidden;
  border: 1px solid #d6e0dd;
  border-radius: 16px;
  background: #f8fbfa;
}
.frame-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 5px 14px;
  padding: 10px 16px;
  background: #173d45;
  color: #fffaf0;
}
.frame-head strong { font-size: .78rem; font-weight: 700; letter-spacing: .015em; }
.frame-head span { color: #bdd0cc; font-family: var(--font-mono); font-size: .69rem; white-space: nowrap; }
.frame-readings { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); }
.frame-reading { min-width: 0; padding: 14px 16px 15px; border-right: 1px solid #e0e8e5; }
.frame-reading:last-child { border-right: 0; }
.frame-reading-label {
  display: block;
  color: var(--muted);
  font-size: 9px;
  font-weight: 800;
  letter-spacing: .1em;
  line-height: 1.4;
  text-transform: uppercase;
}
.frame-reading-value {
  display: block;
  margin: 3px 0 6px;
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: 1.15rem;
  font-weight: 700;
  line-height: 1.25;
  letter-spacing: -.025em;
  white-space: nowrap;
}
.frame-reading p { margin: 0; color: var(--ink-soft); font-size: .82rem; line-height: 1.55; }
.frame-copy { margin-top: 14px; }
.slope-pair { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; margin-top: 13px; }
.slope-card {
  padding: 12px 14px;
  border: 1px solid var(--rule-soft);
  border-radius: 12px;
  background: #fbf8f0;
  color: var(--ink-soft);
  font-size: .87rem;
  line-height: 1.63;
}
.slope-card strong { color: var(--ink); font-weight: 700; }
.energy-card {
  margin-top: 14px;
  padding: 14px 16px 15px;
  border: 1px solid var(--rule-soft);
  border-radius: 14px;
  background: #fbf8f0;
}
.energy-head { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 5px 14px; }
.energy-head strong { font-family: var(--font-display); font-size: 1.22rem; font-weight: 600; line-height: 1.2; }
.energy-head span { color: var(--muted); font-family: var(--font-mono); font-size: .74rem; white-space: nowrap; }
.energy-bar { display: flex; height: 15px; margin: 11px 0 9px; overflow: hidden; border-radius: 999px; background: #ebe4d8; }
.energy-kinetic { background: #176174; }
.energy-spring { background: #d08a36; }
.energy-legend { display: flex; flex-wrap: wrap; gap: 5px 18px; color: var(--ink-soft); font-size: .78rem; line-height: 1.5; }
.energy-legend > span { display: inline-flex; align-items: center; gap: 6px; }
.energy-dot { display: inline-block; width: 9px; height: 9px; flex: none; border-radius: 50%; }
.energy-dot.kinetic { background: #176174; }
.energy-dot.spring { background: #d08a36; }
.energy-copy { margin: 10px 0 0; color: var(--ink-soft); font-size: .88rem; line-height: 1.66; }
.preset-compare { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 13px; margin-top: 14px; }
.compare-card {
  padding: 15px 16px 14px;
  border: 1px solid var(--rule-soft);
  border-radius: 14px;
  background: #fbf8f0;
}
.compare-card h4 {
  margin: 0 0 3px;
  color: #176174;
  font-family: var(--font-sans);
  font-size: 9.5px;
  font-weight: 800;
  letter-spacing: .1em;
  line-height: 1.4;
  text-transform: uppercase;
}
.compare-card > strong {
  display: block;
  margin-bottom: 9px;
  color: var(--ink);
  font-family: var(--font-display);
  font-size: 1.25rem;
  font-weight: 600;
  line-height: 1.2;
  letter-spacing: -.01em;
}
.compare-stats { display: grid; gap: 5px; margin: 0; }
.compare-stats > div {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  padding-top: 5px;
  border-top: 1px solid var(--rule-soft);
}
.compare-stats dt { color: var(--muted); font-size: .72rem; font-weight: 650; line-height: 1.45; }
.compare-stats dd {
  margin: 0;
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: .72rem;
  font-weight: 650;
  line-height: 1.45;
  text-align: right;
}
.lesson-experiments { scroll-margin-top: 18px; margin-top: 34px; }
.experiments-intro { margin-bottom: 16px; }
.experiment-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; align-items: start; }
.experiment-card {
  display: flex;
  flex-direction: column;
  padding: 20px 20px 19px;
  background: var(--card);
  border: 1px solid var(--rule);
  border-radius: 18px;
  box-shadow: var(--shadow-card);
}
.experiment-top { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-bottom: 14px; }
.experiment-num {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border-radius: 50%;
  background: var(--deep);
  color: #fffaf0;
  font-family: var(--font-mono);
  font-size: 10.5px;
  font-weight: 700;
  line-height: 1;
}
.example-tag {
  padding: 3px 8px;
  border: 1px solid #e4d5bd;
  border-radius: 999px;
  background: #fffaf0;
  color: #8b5a2b;
  font-size: 9px;
  font-weight: 800;
  letter-spacing: .07em;
  line-height: 1.4;
  text-transform: uppercase;
  white-space: nowrap;
}
.experiment-card h4 {
  margin: 0 0 9px;
  font-family: var(--font-display);
  font-size: 1.45rem;
  font-weight: 600;
  line-height: 1.15;
  letter-spacing: -.012em;
}
.experiment-try { margin: 0; color: var(--ink-soft); font-size: .88rem; line-height: 1.64; }
.experiment-predict {
  margin: 11px 0 0;
  padding: 10px 11px;
  border: 1px solid #d9e5e2;
  border-radius: 10px;
  background: #f3f8f7;
  color: var(--ink-soft);
  font-size: .86rem;
  line-height: 1.58;
}
.experiment-predict strong { color: #176174; font-weight: 750; }
.answer-details { margin-top: 12px; background: #fbf8f0; }
.answer-details summary { padding: 10px 12px; font-size: .82rem; }
.answer-details .lesson-details-body { padding: 2px 13px 14px; }
.answer-details .lesson-details-body p { margin-top: 10px; font-size: .87rem; line-height: 1.65; }
.next-lab {
  display: flex;
  align-items: flex-start;
  gap: 17px;
  margin-top: 22px;
  padding: 23px 25px 24px;
  border-radius: 20px;
  background:
    radial-gradient(420px 240px at 92% 0%, rgba(236, 164, 92, .17), transparent 68%),
    linear-gradient(135deg, #17323a 0%, #12282e 62%, #10242a 100%);
  color: #c5d4d1;
  box-shadow: 0 16px 38px rgba(17, 39, 45, .16);
}
.next-lab-mark {
  display: grid;
  place-items: center;
  width: 40px;
  height: 40px;
  flex: none;
  border-radius: 50%;
  background: #f1c58a;
  color: #13272d;
  font-family: var(--font-sans);
  font-size: 1.15rem;
  font-weight: 800;
  line-height: 1;
}
.next-lab-kicker {
  margin: 0 0 4px;
  color: #efbd82;
  font-size: 10.5px;
  font-weight: 800;
  letter-spacing: .14em;
  line-height: 1.4;
  text-transform: uppercase;
}
.next-lab h3 {
  margin: 0 0 7px;
  color: #fffaf0;
  font-family: var(--font-display);
  font-size: clamp(1.45rem, 2.4vw, 1.9rem);
  font-weight: 600;
  line-height: 1.15;
  letter-spacing: -.018em;
}
.next-lab p:last-child { max-width: 84ch; margin: 0; color: #c5d4d1; font-size: .93rem; line-height: 1.68; }

/* Footer */
.footer {
  margin-top: 48px;
  padding: 25px 0 34px;
  border-top: 1px solid var(--rule);
}
.footer-inner {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 8px 24px;
  color: var(--muted);
  font-size: .77rem;
  line-height: 1.55;
}
.footer strong { color: var(--ink-soft); font-weight: 700; }
.footer code { font-family: var(--font-mono); font-size: .92em; }

/* Responsive */
@media (prefers-reduced-motion: reduce) {
  .stage-card.is-playing .live-dot { animation: none; }
  .preset, .transport-btn, .omega-link { transition: none; }
}
@media (max-width: 1260px) {
  .studio-head { grid-template-columns: minmax(0, 1fr); gap: 14px; align-items: start; }
  .preset-group { justify-content: flex-start; max-width: none; }
  .studio-grid { grid-template-columns: minmax(0, 1fr); }
}
@media (min-width: 901px) and (max-width: 1260px) {
  .control-card {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    column-gap: 28px;
    align-items: start;
  }
  .control-head, .control-hint, .omega-link { grid-column: 1 / -1; }
  .control-summary { margin-top: 0; }
  .omega-link { margin-top: 12px; }
}
@media (max-width: 1120px) {
  .workspace { grid-template-columns: minmax(0, 1fr); }
  .setup { padding: 26px 28px 25px; }
  .param-grid { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .param:nth-child(odd) { padding-right: 16px; border-right: 1px solid var(--rule-soft); }
  .param:nth-child(even) { padding-left: 16px; }
  .param:nth-child(3n) { padding-right: 0; border-right: 0; }
  .param:nth-child(3n+1) { padding-left: 0; }
  .param:nth-last-child(-n+2) { border-bottom: 1px solid var(--rule-soft); }
  .param:nth-last-child(-n+3) { border-bottom: 0; }
  .start-table { font-size: .86rem; }
  .start-table thead th { font-size: 11px; }
  .start-table tbody th, .start-table tbody td { font-size: .86rem; padding-top: 11px; padding-bottom: 11px; }
}
@media (max-width: 940px) {
  .hero-grid { grid-template-columns: minmax(0, 1fr); gap: 32px; align-items: start; padding-top: 36px; }
  .hero-facts { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .hero-fact {
    display: block;
    padding: 14px 18px 15px;
    border-right: 1px solid rgba(247, 241, 228, .14);
    border-bottom: 0;
  }
  .hero-fact:first-child { padding-left: 0; }
  .hero-fact:last-child { padding-right: 0; border-right: 0; }
  .fact-label { max-width: none; margin-top: 2px; text-align: left; }
  .section-intro { grid-template-columns: minmax(0, 1fr); gap: 14px; align-items: start; }
  .debrief-lede { justify-self: start; }
  .concept-grid { grid-template-columns: minmax(0, 1fr); }
  .concept-card { padding: 24px 24px 25px; }
  .card-top { margin-bottom: 17px; }
  .lesson-intro { grid-template-columns: minmax(0, 1fr); gap: 12px; align-items: start; }
  .lesson-lede { justify-self: start; }
  .experiment-grid { grid-template-columns: minmax(0, 1fr); }
  .frame-readings { grid-template-columns: minmax(0, 1fr); }
  .frame-reading { border-right: 0; border-bottom: 1px solid #e0e8e5; }
  .frame-reading:last-child { border-bottom: 0; }
}
@media (max-width: 760px) {
  .scroll-hint { display: block; }
  .stage-svg { min-width: 620px; }
}
@media (max-width: 640px) {
  .wrap { width: calc(100% - 32px); }
  .hero { padding: 20px 0 34px; }
  .topline { flex-wrap: wrap; gap: 10px; padding-bottom: 20px; }
  .lab-id { font-size: 10px; }
  .hero-grid { padding-top: 28px; gap: 26px; }
  .hero h1 { font-size: clamp(2.3rem, 11vw, 3.1rem); }
  .lede { margin-top: 16px; font-size: .96rem; }
  .hero-facts { display: none; }
  .hero-grid { gap: 0; padding-top: 24px; }
  .studio { margin-top: 20px; }
  .studio-head { margin-bottom: 14px; gap: 12px; }
  .studio-head h2 { font-size: 1.95rem; }
  .studio-lede { font-size: .9rem; }
  .preset-group {
    flex-wrap: wrap;
    gap: 7px;
    max-width: 100%;
    padding: 2px 0;
  }
  .preset { flex: none; padding: 7px 10px; font-size: .7rem; }
  .studio-grid { gap: 14px; }
  .stage-card { padding: 12px 11px 12px; border-radius: 18px; }
  .stage-top { gap: 3px 10px; padding: 1px 3px 7px; }
  .stage-title { font-size: .74rem; }
  .stage-status { font-size: .64rem; white-space: normal; }
  .stage-svg { min-width: 620px; }
  .readouts { grid-template-columns: repeat(3, minmax(0, 1fr)); margin-top: 9px; }
  .readout { padding: 8px 9px 9px; border-bottom: 1px solid var(--rule-soft); }
  .readout:nth-child(3) { border-right: 0; }
  .readout:nth-child(4) { border-bottom: 0; }
  .readout:nth-child(5) { grid-column: span 2; border-right: 0; border-bottom: 0; }
  .readout-label { font-size: 8.5px; letter-spacing: .07em; }
  .readout-value { gap: 3px; font-size: .9rem; }
  .readout-energy .readout-value { font-size: .95rem; }
  .transport { gap: 8px; margin-top: 10px; }
  .transport-btn { padding: 8px 10px; font-size: .75rem; }
  .transport-btn.primary { min-width: 56px; }
  .step-amount { display: none; }
  .timeline-wrap { order: 5; flex: 0 0 100%; min-width: 0; padding: 1px 0 0; }
  .speed-control { margin-left: auto; }
  .control-card { padding: 19px 17px 18px; border-radius: 18px; }
  .control-head h3 { font-size: 1.48rem; }
  .control-pair { gap: 11px; }
  .control-label { flex-wrap: wrap; gap: 1px 8px; }
  .control-label label { font-size: .72rem; }
  .control-label output { font-size: .75rem; }
  .control-scale { font-size: .58rem; }
  .control-summary strong { font-size: .76rem; }
  .inquiry { grid-template-columns: auto minmax(0, 1fr); gap: 13px; margin-top: 20px; padding: 19px 17px 20px 16px; border-left-width: 5px; }
  .inquiry-mark { width: 38px; height: 38px; font-size: 25px; }
  .inquiry h2 { font-size: 1.36rem; line-height: 1.3; }
  .inquiry-hint { font-size: .82rem; }
  .workspace { margin-top: 20px; gap: 18px; }
  .setup { padding: 21px 18px 20px; }
  .setup h2 { font-size: 1.68rem; }
  .param-grid { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); }
  .param:nth-child(3n) { padding-right: 12px; border-right: 1px solid var(--rule-soft); }
  .param:nth-child(3n+1) { padding-left: 0; }
  .param:nth-child(even) { padding-left: 14px; padding-right: 0; border-right: 0; }
  .param:nth-last-child(-n+3) { border-bottom: 1px solid var(--rule-soft); }
  .param:nth-last-child(-n+2) { border-bottom: 0; }
  .start-table th, .start-table td { padding-left: 4px; padding-right: 4px; }
  .start-table .swatch { width: 24px; margin-right: 5px; }
  .legend { gap: 8px 15px; padding: 10px 13px; }
  .plot-card { padding: 16px 13px 9px; border-radius: 17px; }
  .plot-head { padding-bottom: 7px; }
  .plot-meta { font-size: 10.5px; white-space: normal; }
  .plot-svg { min-width: 630px; }
  .plot-note { font-size: .76rem; }
  .debrief { margin-top: 36px; }
  .debrief h2 { font-size: 2rem; }
  .debrief-lede { font-size: .93rem; }
  .concept-grid { gap: 14px; }
  .concept-card { padding: 21px 19px 22px; }
  .concept-card h3 { font-size: 1.4rem; }
  .omega-link { padding: 10px 11px 11px; }
  .lesson { margin-top: 36px; }
  .lesson-intro h2 { font-size: 2rem; }
  .lesson-intro h3 { font-size: 1.85rem; }
  .lesson-lede { font-size: .93rem; }
  .lesson-defaults { flex-direction: column; gap: 8px; padding: 11px 12px; font-size: .8rem; }
  .lesson-block { padding: 20px 17px 21px; border-radius: 17px; }
  .lesson-q-head { gap: 11px; margin-bottom: 13px; }
  .lesson-q-num { width: 35px; height: 35px; font-size: 11.5px; }
  .lesson-q-head h3 { font-size: 1.45rem; }
  .lesson-copy p { font-size: .94rem; line-height: 1.68; }
  .lesson-lead { font-size: .97rem !important; }
  .math-line { font-size: 1rem; white-space: normal; }
  .lesson-table caption { font-size: .67rem; }
  .lesson-table th { padding: 8px 12px; }
  .lesson-table td { padding: 9px 12px; font-size: .82rem; }
  .try-it { flex-direction: column; gap: 7px; padding: 11px 12px; }
  .lesson-subhead { gap: 9px; margin-top: 20px; }
  .subhead-rule { width: 22px; }
  .lesson-subhead h4 { font-size: 1.35rem; }
  .force-example { padding: 12px 13px 13px; }
  .force-example p { font-size: .89rem; }
  .lesson-details summary { padding: 11px 12px; font-size: .82rem; }
  .lesson-details-body { padding: 2px 13px 15px; }
  .lesson-details-body p { font-size: .88rem; }
  .frame-head { padding: 10px 13px; }
  .frame-reading { padding: 12px 13px 13px; }
  .frame-reading-value { font-size: 1.05rem; }
  .slope-pair { grid-template-columns: minmax(0, 1fr); gap: 9px; }
  .slope-card { padding: 11px 12px; font-size: .84rem; }
  .energy-card { padding: 13px 13px 14px; }
  .energy-legend { font-size: .74rem; }
  .energy-copy { font-size: .84rem; }
  .preset-compare { grid-template-columns: minmax(0, 1fr); }
  .compare-card > strong { font-size: 1.18rem; }
  .experiment-grid { gap: 13px; }
  .experiment-card { padding: 18px 16px 17px; border-radius: 16px; }
  .experiment-card h4 { font-size: 1.35rem; }
  .next-lab { gap: 12px; padding: 19px 17px 20px; border-radius: 17px; }
  .next-lab-mark { width: 34px; height: 34px; font-size: 1rem; }
  .next-lab p:last-child { font-size: .88rem; }
  .footer { margin-top: 34px; padding-bottom: 26px; }
}
</style>
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{lab1_runs, lab1_start, RunKind, StartingState};
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    fn amplitude(model: &SpringCartModel, x0: f64, v0: f64) -> f64 {
        let omega = model.omega();
        (x0 * x0 + (v0 / omega).powi(2)).sqrt()
    }

    #[test]
    fn lesson_worked_examples_match_the_default_model() {
        let model = SpringCartModel::lab1();
        let omega = model.omega();
        let period = TAU / omega;
        assert_eq!(model.mass_kg, 1.0);
        assert_eq!(model.spring_constant_n_per_m, 4.0);
        assert!((period - PI).abs() < 1e-12);
        assert_eq!(format!("{period:.3}"), "3.142");
        assert_eq!(format!("{:.3}", 1.0 / period), "0.318");

        // Rhythm table: 0, quarter, half, three-quarter, and full cycle.
        let right = lab1_start(RunKind::MovingRight);
        let table = [
            (FRAC_PI_4, 0.5, 0.0),
            (FRAC_PI_2, 0.0, -1.0),
            (3.0 * FRAC_PI_4, -0.5, 0.0),
            (PI, 0.0, 1.0),
        ];
        for (time_s, expected_x, expected_v) in table {
            let sample = model.state_at(right, time_s);
            assert!((sample.x_m - expected_x).abs() < 1e-12);
            assert!((sample.v_m_per_s - expected_v).abs() < 1e-12);
        }

        // Paused frame: default Right +1 m/s run at t = 2.04 s (sample 204).
        let runs = lab1_runs(&model);
        let right_run = runs
            .iter()
            .find(|run| run.kind == RunKind::MovingRight)
            .expect("the default lab includes the right-moving run");
        let frame = &right_run.samples[204];
        assert!((frame.time_s - 2.04).abs() < 1e-12);
        assert!((frame.x_m - (-0.403)).abs() < 0.0005);
        assert!((frame.v_m_per_s - (-0.591)).abs() < 0.0005);
        assert!((frame.a_m_per_s2 - 1.613).abs() < 0.0005);
        let kinetic_j = 0.5 * model.mass_kg * frame.v_m_per_s.powi(2);
        let spring_j = 0.5 * model.spring_constant_n_per_m * frame.x_m.powi(2);
        assert!((kinetic_j - 0.175).abs() < 0.0005);
        assert!((spring_j - 0.325).abs() < 0.0005);
        assert!((kinetic_j + spring_j - 0.5).abs() < 1e-12);

        // Preset comparison and experiment values.
        let release = StartingState {
            x_m: 0.4,
            v_m_per_s: 0.0,
        };
        assert!((amplitude(&model, right.x_m, right.v_m_per_s) - 0.5).abs() < 1e-12);
        assert!((amplitude(&model, release.x_m, release.v_m_per_s) - 0.4).abs() < 1e-12);
        assert!((amplitude(&model, 0.0, 0.5) - 0.25).abs() < 1e-12);
        assert!(
            (0.5 * model.mass_kg * 0.5_f64.powi(2) + 0.5 * model.spring_constant_n_per_m * 0.0
                - 0.125)
                .abs()
                < 1e-12
        );

        let stiff = SpringCartModel::new(1.0, 6.0);
        assert!((TAU / stiff.omega() - 2.565).abs() < 0.0005);
        assert!((amplitude(&stiff, 0.0, 1.0) - 0.408).abs() < 0.0005);

        // The generated page carries the lesson, default labels, and no removed section.
        let html = render_report(&model, &runs);
        assert!(html.contains("Why does the cart repeat its motion every 3.142 seconds?"));
        assert!(html.contains("How can it move left while accelerating right?"));
        assert!(html.contains("−0.403 m"));
        assert!(html.contains("−0.591 m/s"));
        assert!(html.contains("+1.613 m/s²"));
        assert!(html.contains("Released at +0.4 m"));
        assert!(html.contains("The 801 points are samples of the exact formula"));
        assert!(!html.contains("A closed-form baseline for Lab 2"));
        assert!(!html.contains("THE EXACT REFERENCE"));
    }
}
