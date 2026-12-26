//! Standalone course table of contents for Physics through Rust.
//!
//! The course index is a separate page from the lab reports. Add each newly
//! published lab to [`COURSE_LABS`], then run `cargo run`; the page lists only
//! the labs that actually exist and grows without a fixed limit.

use std::fmt::Write;

/// One published lab in the course table of contents.
pub struct CourseLab {
    /// Two-digit lab number, e.g. `"01"`.
    pub number: &'static str,
    /// Short lab title shown on the contents page.
    pub title: &'static str,
    /// Relative link to the standalone lab report.
    pub href: &'static str,
    /// One or two sentences describing what the learner does in the lab.
    pub description: &'static str,
    /// A few short topic tags shown under the description.
    pub topics: &'static [&'static str],
}

/// Published labs, in course order. Append new labs here.
pub const COURSE_LABS: &[CourseLab] = &[CourseLab {
    number: "01",
    title: "Spring cart",
    href: "lab01_spring_cart.html",
    description: "An ideal spring, a frictionless track, and three starting velocities. Move the cart yourself, step through the motion tick by tick, and compare it with the exact solution.",
    topics: &["Exact solution", "Interactive cart", "Energy checks"],
}];

/// Render the standalone course table of contents page.
pub fn render_course_index() -> String {
    let published = COURSE_LABS.len();
    let hero_available = format!("{published:02}");
    let available_text = if published == 1 {
        "1 lab available".to_string()
    } else {
        format!("{published} labs available")
    };

    let mut cards = String::new();
    for lab in COURSE_LABS {
        let mut topics = String::new();
        for topic in lab.topics {
            let _ = write!(topics, "<span>{}</span>", escape_html(topic));
        }
        let _ = write!(
            cards,
            r#"        <li>
          <a class="lab-card is-available" href="{href}">
            <span class="lab-number" aria-hidden="true">{number}</span>
            <span class="lab-main">
              <span class="lab-meta"><span class="lab-status">Available</span><span>Lab {number}</span></span>
              <strong class="lab-title">{title}</strong>
              <span class="lab-description">{description}</span>
              <span class="lab-topics">{topics}</span>
            </span>
            <span class="lab-action">Open lab <span aria-hidden="true">→</span></span>
          </a>
        </li>
"#,
            href = escape_html(lab.href),
            number = escape_html(lab.number),
            title = escape_html(lab.title),
            description = escape_html(lab.description),
            topics = topics,
        );
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light">
<meta name="description" content="Table of contents for Physics through Rust: a growing course of Rust physics labs with interactive browser reports.">
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='14' fill='%2313272d'/%3E%3Cpath d='M10 32h10l5-12 7 24 7-24 7 24 5-12h7' fill='none' stroke='%23f1c58a' stroke-width='4' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E">
<title>Table of contents · Physics through Rust</title>
{style}
{review_style}
</head>
<body>
<header class="hero">
  <div class="wrap">
    <div class="topline">
      <span class="brand"><svg class="brand-icon" viewBox="0 0 38 16" aria-hidden="true"><path d="M1 8h6l2.2-5 3 10 3-10 3 10 3-10 2.2 5H37" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>Physics through Rust</span>
      <span class="page-tag">Course contents</span>
    </div>
    <div class="hero-grid">
      <div>
        <p class="eyebrow">Physics through Rust · Table of contents</p>
        <h1>The course,<span>lab by lab.</span></h1>
        <p class="lede">Each lab pairs a small Rust model with an interactive browser report. Open a lab below; new ones will appear on this page as the course grows.</p>
      </div>
      <div class="hero-facts" role="list" aria-label="Course at a glance">
        <div class="hero-fact" role="listitem"><span class="fact-value">{hero_available} <small>live</small></span><span class="fact-label">labs ready to open</span></div>
        <div class="hero-fact" role="listitem"><span class="fact-value">0 <small>servers</small></span><span class="fact-label">reports open straight from disk</span></div>
      </div>
    </div>
  </div>
</header>

<main class="wrap">
  <section class="contents" aria-labelledby="contents-title">
    <div class="contents-head">
      <div>
        <p class="kicker">Course map</p>
        <h2 id="contents-title">Table of contents</h2>
      </div>
      <p class="contents-count">{available_text}</p>
    </div>
    <ol class="lab-list">
{cards}    </ol>
    <p class="list-note">More labs will appear here as the course grows.</p>
  </section>
</main>

<footer class="footer">
  <div class="wrap footer-inner">
    <span><strong>Physics through Rust</strong> · Course contents</span>
    <span>One standalone report per lab · rebuilt by <code>cargo run</code></span>
  </div>
</footer>
{review_markup}
<script>
{review_script}
</script>
</body>
</html>
"#,
        style = STYLE,
        review_style = crate::review::STYLE,
        review_markup = crate::review::MARKUP,
        review_script = crate::review::SCRIPT,
        hero_available = hero_available,
        available_text = available_text,
        cards = cards,
    )
}

fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

const STYLE: &str = r#"<style>
:root {
  --paper: #f2ede2;
  --card: #fffdf8;
  --ink: #1c2a31;
  --ink-soft: #33464d;
  --muted: #586466;
  --faint: #756f64;
  --rule: #dbd2c2;
  --rule-soft: #ece5d9;
  --accent: #b34b24;
  --deep: #13272d;
  --teal: #176174;
  --cream: #f7f1e4;
  --font-display: "Iowan Old Style", "Palatino Linotype", "Book Antiqua", Palatino, Georgia, serif;
  --font-sans: -apple-system, BlinkMacSystemFont, "Segoe UI", "Helvetica Neue", Arial, sans-serif;
  --font-mono: ui-monospace, "SFMono-Regular", "Cascadia Code", Menlo, Consolas, monospace;
  --shadow-card: 0 14px 36px rgba(58, 44, 24, .07);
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

/* Hero */
.hero {
  position: relative;
  overflow: hidden;
  padding: 22px 0 42px;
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
  color: #f4ead7;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: .16em;
  text-transform: uppercase;
}
.brand-icon { width: 38px; height: 16px; color: #f0ba7a; flex: none; }
.page-tag {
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
.hero-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.55fr) minmax(260px, .62fr);
  gap: 44px;
  align-items: end;
  padding-top: 38px;
}
.eyebrow {
  margin: 0 0 12px;
  color: #f0ba7a;
  font-size: 12.5px;
  font-weight: 700;
  letter-spacing: .16em;
  text-transform: uppercase;
}
h1 {
  margin: 0;
  color: #fffaf0;
  font-family: var(--font-display);
  font-size: clamp(3rem, 6vw, 5.2rem);
  font-weight: 600;
  line-height: .96;
  letter-spacing: -.03em;
  text-wrap: balance;
}
h1 span { display: block; color: #f1c58a; font-style: italic; font-weight: 500; }
.lede {
  max-width: 690px;
  margin: 20px 0 0;
  color: #c8d5d2;
  font-size: clamp(1rem, 1.25vw, 1.16rem);
  line-height: 1.65;
}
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
  padding: 12px 2px;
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
.fact-label { max-width: 130px; color: #aebfbc; font-size: .78rem; line-height: 1.35; text-align: right; }

/* Table of contents */
.contents {
  width: min(1100px, 100%);
  margin: 38px auto 0;
}
.contents-head {
  display: flex;
  align-items: end;
  justify-content: space-between;
  gap: 18px;
  margin-bottom: 17px;
}
.kicker {
  margin: 0 0 6px;
  color: var(--teal);
  font-size: 11.5px;
  font-weight: 800;
  letter-spacing: .15em;
  line-height: 1.4;
  text-transform: uppercase;
}
.contents-head h2 {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(2.2rem, 3.8vw, 3.1rem);
  font-weight: 600;
  line-height: 1.02;
  letter-spacing: -.027em;
}
.contents-count {
  margin: 0 0 4px;
  padding: 6px 12px;
  border: 1px solid var(--rule);
  border-radius: 999px;
  background: #fbf8f0;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: .71rem;
  font-weight: 600;
  line-height: 1.4;
  white-space: nowrap;
}
.contents-count span { color: var(--faint); }
.lab-list { display: grid; gap: 14px; margin: 0; padding: 0; list-style: none; }
.lab-card {
  display: grid;
  grid-template-columns: 68px minmax(0, 1fr) auto;
  gap: 20px;
  align-items: center;
  padding: 22px 24px;
  border: 1px solid var(--rule);
  border-radius: 20px;
  background: var(--card);
  color: var(--ink);
  text-decoration: none;
  box-shadow: var(--shadow-card);
}
a.lab-card {
  transition: transform .16s ease, border-color .16s ease, box-shadow .16s ease;
}
a.lab-card:hover {
  transform: translateY(-2px);
  border-color: rgba(23, 97, 116, .42);
  box-shadow: 0 18px 42px rgba(58, 44, 24, .1);
}
a.lab-card:focus-visible {
  outline: 3px solid rgba(179, 75, 36, .35);
  outline-offset: 3px;
}
.lab-number {
  display: grid;
  place-items: center;
  width: 60px;
  height: 60px;
  border: 1px solid rgba(23, 97, 116, .24);
  border-radius: 50%;
  background: #eef5f5;
  color: var(--teal);
  font-family: var(--font-display);
  font-size: 1.6rem;
  font-weight: 600;
  line-height: 1;
}
.lab-card.is-available .lab-number { background: var(--deep); border-color: var(--deep); color: #fffaf0; }
.lab-main { display: flex; flex-direction: column; min-width: 0; }
.lab-meta {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 4px;
  color: var(--muted);
  font-size: 10px;
  font-weight: 800;
  letter-spacing: .12em;
  line-height: 1.4;
  text-transform: uppercase;
}
.lab-status {
  padding: 3px 8px;
  border-radius: 999px;
  background: #e5f1ec;
  color: #1b6a52;
  font-size: 9px;
  letter-spacing: .1em;
}
.lab-title {
  color: var(--ink);
  font-family: var(--font-display);
  font-size: clamp(1.7rem, 2.7vw, 2.2rem);
  font-weight: 600;
  line-height: 1.1;
  letter-spacing: -.02em;
}
.lab-description {
  max-width: 64ch;
  margin-top: 6px;
  color: var(--ink-soft);
  font-size: .92rem;
  line-height: 1.62;
}
.lab-topics { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 11px; }
.lab-topics span {
  padding: 4px 9px;
  border-radius: 999px;
  background: #f4efe5;
  color: var(--muted);
  font-size: .68rem;
  font-weight: 650;
  line-height: 1.35;
  white-space: nowrap;
}
.lab-action {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 10px 15px;
  border-radius: 999px;
  background: var(--deep);
  color: #fffaf0;
  font-size: .78rem;
  font-weight: 700;
  line-height: 1.2;
  white-space: nowrap;
  transition: background .16s ease, transform .16s ease;
}
.lab-action span { color: #f1c58a; font-size: .9rem; }
a.lab-card:hover .lab-action { background: #1b3941; transform: translateX(2px); }
.list-note {
  margin: 18px 4px 0;
  color: var(--faint);
  font-size: .82rem;
  line-height: 1.5;
}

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
@media (max-width: 940px) {
  .hero-grid { grid-template-columns: minmax(0, 1fr); gap: 30px; align-items: start; padding-top: 32px; }
  .hero-facts { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .hero-fact {
    display: block;
    padding: 13px 18px 14px;
    border-right: 1px solid rgba(247, 241, 228, .14);
    border-bottom: 0;
  }
  .hero-fact:first-child { padding-left: 0; }
  .hero-fact:last-child { padding-right: 0; border-right: 0; }
  .fact-label { max-width: none; margin-top: 2px; text-align: left; }
}
@media (max-width: 720px) {
  .wrap { width: calc(100% - 32px); }
  .hero { padding: 20px 0 30px; }
  .topline { flex-wrap: wrap; gap: 10px; padding-bottom: 20px; }
  .page-tag { font-size: 10px; }
  .hero-grid { padding-top: 26px; gap: 22px; }
  h1 { font-size: clamp(2.5rem, 12.5vw, 3.6rem); }
  .lede { margin-top: 16px; font-size: .97rem; }
  .hero-facts { grid-template-columns: minmax(0, 1fr); border-bottom: 0; }
  .hero-fact {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding: 11px 0;
    border-right: 0;
    border-bottom: 1px solid rgba(247, 241, 228, .14);
  }
  .hero-fact:last-child { border-bottom: 0; padding-bottom: 0; }
  .fact-label { margin-top: 0; text-align: right; }
  .contents { margin-top: 26px; }
  .contents-head { flex-direction: column; align-items: flex-start; gap: 10px; margin-bottom: 14px; }
  .contents-head h2 { font-size: 2.1rem; }
  .contents-count { margin: 0; }
  .lab-card {
    grid-template-columns: 52px minmax(0, 1fr);
    gap: 13px;
    align-items: start;
    padding: 18px 16px;
    border-radius: 17px;
  }
  .lab-number { width: 46px; height: 46px; font-size: 1.3rem; }
  .lab-title { font-size: 1.65rem; }
  .lab-description { font-size: .87rem; }
  .lab-action { grid-column: 2; justify-self: start; margin-top: 4px; }
  .list-note { margin: 15px 2px 0; font-size: .78rem; }
  .footer { margin-top: 34px; padding-bottom: 26px; }
}
@media (prefers-reduced-motion: reduce) {
  a.lab-card, .lab-action { transition: none; }
  a.lab-card:hover { transform: none; }
  a.lab-card:hover .lab-action { transform: none; }
}
</style>"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contents_page_lists_only_published_labs() {
        let html = render_course_index();

        assert_eq!(
            html.matches(r#"class="lab-card is-available""#).count(),
            COURSE_LABS.len()
        );
        for lab in COURSE_LABS {
            assert!(html.contains(lab.title));
            assert!(html.contains(lab.href));
        }
        assert!(!html.contains("To be added"));
        assert!(!html.contains("is-placeholder"));
        assert!(!html.contains("reserved for a future lab"));
        assert!(!html.contains("slots"));
        assert!(html.contains("More labs will appear here as the course grows."));
    }
}
