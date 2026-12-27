# Physics through Rust — Lab 1: Spring cart

One small Cargo package for Lab 1. The single model in `src/model.rs` is a 1D
cart on a frictionless track attached to an ideal spring. It evaluates the
exact solution in `f64` SI units, so Lab 2 can use it as a numerical reference.

The Lab 1 report includes an interactive spring-cart animation: drag the
sliders or choose a preset, press play, step one 0.01 s tick at a time, scrub
time, and watch the exact motion. The lab opens paused at `t = 0`; changing
any control (or pressing **Restart**) resets the cart to `t = 0` and waits for
**Play**. The three fixed reference runs and their plots are included below it.

A worked-example lesson on the same page explains angular frequency and the
3.142 s period, the restoring force and `ω = √(k/m)` derivation, how to read a
paused frame at `t = 2.04 s`, the energy split, and three experiments. The
calculus derivation and experiment answers are expandable.

## Run

From this directory:

```sh
cargo test
cargo run
```

`cargo run` writes two standalone pages into `reports/`:

- `reports/index.html` — the separate course table of contents, with a link to
  each lab.
- `reports/lab01_spring_cart.html` — the Lab 1 report. Its header links back to
  `index.html` with “Course contents”.

Open `reports/index.html` first in a browser; no server or network is needed.

To write the report somewhere else: `cargo run -- path/to/report.html`
(`index.html` is written alongside it).

## Reviewing a page

Both generated pages have a built-in review layer. Click **Annotate** at the
bottom-right, click any element on the page, and type a note. Notes are saved
per page in this browser. Use **Copy notes** to copy a Markdown summary for
review, or **Download .md** to save it. Nothing is uploaded anywhere.

## Where to look

- **Edit the physics:** the `LAB 1 PARAMETERS` block at the top of `src/model.rs`
  (mass, spring constant, starting states, time window, and sample spacing).
- **Exact model and checks:** the rest of `src/model.rs`.
- **Course table of contents:** `src/course.rs`. Append a `CourseLab` entry to
  `COURSE_LABS` as each lab is published; there is no fixed limit and the page
  lists only real labs.
- **Interactive Lab 1 stage, plots, and layout:** `src/report.rs`.
- **Review / annotation overlay shared by both pages:** `src/review.rs`.
- **Page writer:** `src/main.rs`.
