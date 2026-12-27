# AGENTS.md

Guidance for coding agents working in this repository.

## What this is

**Physics through Rust** is a growing course of small Rust physics labs, each
paired with a standalone interactive browser report.

The repository currently contains:

- `reports/index.html` — the separate course table of contents.
- `reports/lab01_spring_cart.html` — the Lab 1 report.

Keep the project small: one Cargo package, plain Rust, no external crates
unless there is a clear reason.

## Commands

Run from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

`cargo run` regenerates both HTML pages. After changing the model, generated
data, or UI, verify the pages in a browser at desktop and narrow viewport
widths.

## Code layout

- `src/model.rs` — the single Lab 1 physics model, exact solution, editable
  parameter block at the top, and model tests.
- `src/report.rs` — the Lab 1 standalone report: HTML/CSS, static reference
  plots, interactive spring-cart studio, JavaScript, and Rust-generated
  embedded trajectory data.
- `src/course.rs` — the separate course table of contents page and the
  `COURSE_LABS` list.
- `src/review.rs` — shared inline review/annotation overlay included in every
  generated page.
- `src/main.rs` — writes the lab report and its sibling `index.html`.
- `src/lib.rs` — module exports.

## Invariants

### Physics and data

- Use `f64` and SI units. The model is a 1D cart on a frictionless track with
  an ideal spring: `dx/dt = v`, `dv/dt = -(k/m)x`.
- Evaluate the exact solution, not numerical integration:
  `x(t) = x0 cos(ωt) + (v0/ω) sin(ωt)`,
  `v(t) = v0 cos(ωt) - ωx0 sin(ωt)`, `a(t) = -(k/m)x(t)`, with `ω = sqrt(k/m)`.
- Lab 1 defaults: `m = 1 kg`, `k = 4 N/m`, `x0 = 0 m`, `v0 = +1, -1, 0 m/s`,
  sampled from `0` to `8 s` every `0.01 s` (801 samples). Compute each sample
  time from its index, never by repeatedly adding the interval.
- Rust generates all trajectory data. The interactive studio uses exact
  cosine/sine arrays precomputed by Rust for each `(mass, spring)` pair; the
  browser only combines those Rust-generated samples with the selected `x0`
  and `v0` and animates them.
- Reports must be fully self-contained when opened from disk: inline CSS and
  JavaScript, inline SVG plots, no network requests, no external fonts or
  scripts.
- Do not hand-edit files under `reports/`. They are generated artifacts;
  change the Rust source and run `cargo run`.

### Interactive lab behavior

These behaviors were explicitly requested and must not regress:

- The lab opens **paused** at `t = 0`.
- The simulation starts moving **only when the user presses Play**. Never
  autoplay on page load or after a parameter change.
- Changing any slider, clicking a preset, clicking **Lab defaults**, or
  clicking **Restart** resets to `t = 0` and stays paused.
- **Step** advances exactly one tick (one sample = `0.01 s`) and pauses if the
  simulation was playing. Scrub pauses and jumps to the chosen time.
- The timeline shows the current tick out of 800.
- At `t = 8.00 s`, **Step** is disabled. Pressing **Play** from the end starts
  again from `t = 0`.
- The animation loops only while Play is active.

### Pages and navigation

- The course table of contents is a **separate page**, `reports/index.html`.
  Never put a table of contents on a lab page.
- A lab page may have a small **← Course contents** back link to `index.html`.
- The contents page lists only labs that actually exist. Do not add fixed
  slots, placeholder cards, or artificial limits; append to `COURSE_LABS` in
  `src/course.rs` as each lab is published.
- Each published lab card links to its standalone HTML report by relative
  filename in the same `reports/` directory.
- Keep the prediction question above the three fixed reference plots on the
  Lab 1 page.
- The Lab 1 page has no separate "Exact reference / closed-form baseline for
  Lab 2" section. Do not add that block back unless explicitly requested; the
  physics documentation belongs in code comments, `AGENTS.md`, and `README.md`.
- The Lab 1 studio's angular-frequency summary links to `#lesson-omega`; keep
  that short explanation/link and the fuller lesson section (`LESSON_HTML` in
  `src/report.rs`) in sync.
- Lesson content is worked-example content for the default setup and must stay
  visibly labeled as such (default banner, table captions, frame header).
  Derivations and experiment answers stay in `<details>` disclosures; main
  explanations stay visible. `report::tests` checks the lesson numbers, the
  2.04 s frame, presets, and that the removed reference block is absent.
- End the Lab 1 lesson with the short Lab 2 bridge; keep the existing
  references to 801 samples, 0–8 s inclusive, and 0.01 s spacing accurate.

### Review annotations

- Both generated pages include the shared overlay from `src/review.rs`:
  a floating **Annotate** button opens a drawer, clicking any page element
  selects it, and reviewers can attach or edit a note for it.
- Annotation notes are stored per page in browser `localStorage` using the
  page filename key. They are never uploaded or required by page behavior.
- **Copy notes** / **Download .md** export Markdown keyed by a stable CSS
  selector and element label so notes can be pasted into a review conversation.
- Annotation UI roots use IDs/classes prefixed with `annotate-`; keep all
  overlay markup, selectors, and events inside `#annotate-root` /
  `.annotate-ui` so page selectors and interactions stay unaffected when the
  drawer is closed.
- Review mode must stay self-contained and work from `file://` with no network
  requests.

## Tests and verification

- Model checks in `src/model.rs` cover starting values, moving-run reflection
  symmetry, exact rest in the equilibrium run, energy within tolerance of
  `0.5 J` at every sample, index-based sampling, and shared turnaround time.
- `src/course.rs` checks that the contents page lists only published labs and
  contains no placeholder text.
- When changing studio JavaScript or markup, manually verify: no autoplay,
  Play/Pause, parameter changes reset paused, Restart stays paused, Step is
  exact and pauses, end-of-window behavior, timeline scrubbing, presets, and
  the mobile layout. Keep `AGENTS.md` and `README.md` in sync if behavior
  changes.
- When changing the review overlay or page structure, verify annotating an
  element, saving/editing/deleting notes, persistence after reload, pins,
  **Copy notes** / Markdown output, and that normal page controls still work
  after closing the drawer. Confirm both `index.html` and the lab page include
  the review layer.

## Working style

- Inspect the relevant code first and keep changes scoped.
- Prefer small, targeted edits over rewrites.
- Do not add unrequested UI or reintroduce removed ideas (autoplay, embedded
  table of contents, placeholder slots).
- If a request is ambiguous about behavior, clarify before changing physics
  or page structure.
