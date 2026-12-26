//! Shared review-annotation layer for every generated page.
//!
//! Both the course contents page and each lab report include this overlay.
//! It lets a reviewer click any element on the page, attach a note, keep notes
//! in `localStorage`, and copy or download the notes as Markdown for review.
//! Everything is inline so the built pages stay standalone.

/// CSS for the review-annotation overlay. Include once in `<head>`.
pub const STYLE: &str = r##"<style>
.annotate-ui, .annotate-ui * { box-sizing: border-box; }
.annotate-ui { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "Helvetica Neue", Arial, sans-serif; color: #1c2a31; }
.annotate-ui [hidden] { display: none !important; }
.annotate-catcher {
  position: fixed;
  inset: 0;
  z-index: 2147481000;
  cursor: crosshair;
  touch-action: pan-y;
  background: transparent;
}
.annotate-layer {
  position: fixed;
  inset: 0;
  z-index: 2147481100;
  pointer-events: none;
}
.annotate-highlight {
  position: fixed;
  display: none;
  z-index: 1;
  border: 2px solid #c24a1a;
  border-radius: 6px;
  background: rgba(194, 74, 26, .10);
  box-shadow: 0 0 0 3px rgba(255, 253, 248, .85), 0 8px 24px rgba(19, 39, 45, .12);
  pointer-events: none;
}
.annotate-pins { position: fixed; inset: 0; z-index: 2; pointer-events: none; }
.annotate-pin {
  position: fixed;
  display: grid;
  place-items: center;
  width: 26px;
  height: 26px;
  padding: 0;
  border: 2px solid #fffdf8;
  border-radius: 50%;
  background: #b34b24;
  color: #fffaf0;
  font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace;
  font-size: 11px;
  font-weight: 800;
  line-height: 1;
  box-shadow: 0 5px 14px rgba(80, 35, 15, .28);
  transform: translate(-50%, -50%);
  pointer-events: auto;
  cursor: pointer;
}
.annotate-pin:hover { background: #913916; transform: translate(-50%, -50%) scale(1.08); }
.annotate-toggle {
  position: fixed;
  right: 22px;
  bottom: 22px;
  z-index: 2147481300;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 11px 16px;
  border: 1px solid rgba(255, 255, 255, .18);
  border-radius: 999px;
  background: #13272d;
  color: #fffaf0;
  font-family: inherit;
  font-size: 13px;
  font-weight: 700;
  line-height: 1;
  box-shadow: 0 10px 28px rgba(17, 39, 45, .28);
  cursor: pointer;
  transition: transform .15s ease, background .15s ease;
}
.annotate-toggle:hover { background: #1b3941; transform: translateY(-2px); }
.annotate-toggle:focus-visible, .annotate-pin:focus-visible, .annotate-btn:focus-visible, .annotate-icon-btn:focus-visible, .annotate-mini:focus-visible {
  outline: 3px solid rgba(240, 186, 122, .75);
  outline-offset: 2px;
}
.annotate-toggle svg { width: 16px; height: 16px; flex: none; color: #f1c58a; }
.annotate-count {
  display: inline-grid;
  place-items: center;
  min-width: 22px;
  height: 22px;
  padding: 0 6px;
  border-radius: 999px;
  background: #f1c58a;
  color: #13272d;
  font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace;
  font-size: 11px;
  font-weight: 800;
}
.annotate-panel {
  position: fixed;
  top: 0;
  right: 0;
  z-index: 2147482000;
  display: flex;
  flex-direction: column;
  width: min(400px, 100vw);
  height: 100vh;
  height: 100dvh;
  border-left: 1px solid #dbd2c2;
  background: #fffdf8;
  color: #1c2a31;
  box-shadow: -18px 0 50px rgba(20, 35, 40, .18);
  transform: translateX(100%);
  visibility: hidden;
  transition: transform .22s ease, visibility 0s linear .22s;
}
.annotate-panel.is-open { transform: translateX(0); visibility: visible; transition: transform .22s ease, visibility 0s; }
.annotate-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding: 20px 21px 16px;
  background:
    radial-gradient(260px 160px at 100% 0%, rgba(236, 164, 92, .18), transparent 65%),
    linear-gradient(155deg, #17323a 0%, #12282e 68%, #10242a 100%);
  color: #f7f1e4;
}
.annotate-kicker {
  margin: 0 0 4px;
  color: #efbd82;
  font-size: 10px;
  font-weight: 800;
  letter-spacing: .14em;
  line-height: 1.4;
  text-transform: uppercase;
}
.annotate-head h2 {
  margin: 0;
  color: #fffaf0;
  font-family: "Iowan Old Style", "Palatino Linotype", "Book Antiqua", Palatino, Georgia, serif;
  font-size: 1.62rem;
  font-weight: 600;
  line-height: 1.1;
  letter-spacing: -.015em;
}
.annotate-icon-btn {
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  flex: none;
  padding: 0 0 2px;
  border: 1px solid rgba(247, 241, 228, .28);
  border-radius: 50%;
  background: transparent;
  color: #f7f1e4;
  font-family: inherit;
  font-size: 23px;
  font-weight: 400;
  line-height: 1;
  cursor: pointer;
}
.annotate-icon-btn:hover { background: rgba(255, 255, 255, .1); }
.annotate-body { flex: 1 1 auto; overflow-y: auto; padding: 17px 19px 20px; }
.annotate-help { margin: 0 0 14px; color: #586466; font-size: 12.5px; line-height: 1.55; }
.annotate-composer {
  margin: 0 0 17px;
  padding: 13px 13px 12px;
  border: 1px solid #e5d6c1;
  border-radius: 13px;
  background: #fffaf0;
  box-shadow: inset 3px 0 0 #b34b24;
}
.annotate-target-label {
  display: block;
  color: #756f64;
  font-size: 9px;
  font-weight: 800;
  letter-spacing: .12em;
  line-height: 1.4;
  text-transform: uppercase;
}
#annotate-target-name {
  display: block;
  margin-top: 3px;
  padding: 4px 7px;
  border-radius: 6px;
  background: #f2ede2;
  color: #1c2a31;
  font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace;
  font-size: 11.5px;
  font-weight: 700;
  line-height: 1.4;
  overflow-wrap: anywhere;
}
#annotate-target-text {
  margin: 7px 0 0;
  display: -webkit-box;
  overflow: hidden;
  color: #586466;
  font-size: 11.5px;
  line-height: 1.45;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 3;
}
#annotate-text {
  display: block;
  width: 100%;
  min-height: 92px;
  margin-top: 11px;
  padding: 9px 10px;
  resize: vertical;
  border: 1px solid #d8cfc0;
  border-radius: 9px;
  background: #fffdf8;
  color: #1c2a31;
  font-family: inherit;
  font-size: 13px;
  line-height: 1.5;
}
#annotate-text:focus { outline: none; border-color: #b34b24; box-shadow: 0 0 0 3px rgba(179, 75, 36, .16); }
.annotate-sr-only {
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
.annotate-composer-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; margin-top: 9px; }
.annotate-status { margin-left: auto; color: #1b6a52; font-size: 11px; font-weight: 700; line-height: 1.3; }
.annotate-btn {
  appearance: none;
  -webkit-appearance: none;
  padding: 8px 11px;
  border: 1px solid #d8cfc0;
  border-radius: 9px;
  background: #fffdf8;
  color: #33464d;
  font-family: inherit;
  font-size: 12px;
  font-weight: 700;
  line-height: 1.2;
  white-space: nowrap;
  cursor: pointer;
  transition: background .15s ease, border-color .15s ease, color .15s ease;
}
.annotate-btn:hover { background: #f7f2e8; border-color: #b9ad9a; }
.annotate-btn.is-primary { background: #13272d; border-color: #13272d; color: #fffaf0; }
.annotate-btn.is-primary:hover { background: #1b3941; border-color: #1b3941; }
.annotate-btn.is-danger { color: #a13a1a; }
.annotate-btn.is-danger:hover { background: #fff1eb; border-color: #e2b5a2; }
.annotate-btn.is-armed { background: #a13a1a; border-color: #a13a1a; color: #fffaf0; }
.annotate-btn:disabled { opacity: .45; cursor: not-allowed; }
.annotate-empty {
  padding: 17px 13px;
  border: 1px dashed #d8cfc0;
  border-radius: 12px;
  color: #756f64;
  font-size: 12.5px;
  line-height: 1.5;
  text-align: center;
}
.annotate-list { display: grid; grid-template-columns: minmax(0, 1fr); gap: 9px; margin: 0; padding: 0; list-style: none; }
.annotate-item {
  min-width: 0;
  padding: 10px 11px 11px;
  border: 1px solid #e5ded1;
  border-radius: 12px;
  background: #fbf8f0;
  cursor: pointer;
}
.annotate-item:hover { border-color: #cdbfac; }
.annotate-item.is-selected { border-color: #b34b24; box-shadow: 0 0 0 2px rgba(179, 75, 36, .12); background: #fffaf0; }
.annotate-item-head { display: flex; align-items: flex-start; gap: 8px; }
.annotate-item-num {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  flex: none;
  border-radius: 50%;
  background: #b34b24;
  color: #fffaf0;
  font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace;
  font-size: 10px;
  font-weight: 800;
  line-height: 1;
}
.annotate-item-meta { flex: 1 1 auto; min-width: 0; }
.annotate-item-name {
  display: block;
  overflow: hidden;
  color: #33464d;
  font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace;
  font-size: 11px;
  font-weight: 700;
  line-height: 1.4;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.annotate-item-snippet { display: block; margin-top: 2px; overflow: hidden; color: #756f64; font-size: 11px; line-height: 1.4; text-overflow: ellipsis; white-space: nowrap; }
.annotate-mini {
  flex: none;
  padding: 3px 5px;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: #756f64;
  font-family: inherit;
  font-size: 10.5px;
  font-weight: 700;
  line-height: 1.3;
  cursor: pointer;
}
.annotate-mini:hover { background: #efe8db; color: #a13a1a; }
.annotate-item-text { margin: 8px 0 0; color: #1c2a31; font-size: 13px; line-height: 1.55; white-space: pre-wrap; overflow-wrap: anywhere; }
.annotate-foot {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 7px;
  padding: 12px 19px 15px;
  border-top: 1px solid #ece5d9;
  background: #fbf8f0;
}
.annotate-foot #annotate-clear { margin-left: auto; }
.annotate-modal {
  position: fixed;
  inset: 0;
  z-index: 2147483000;
  display: grid;
  place-items: center;
  padding: 20px;
  background: rgba(19, 39, 45, .58);
}
.annotate-modal-card {
  width: min(640px, 100%);
  max-height: 92vh;
  overflow: auto;
  padding: 19px 20px 20px;
  border: 1px solid #dbd2c2;
  border-radius: 16px;
  background: #fffdf8;
  color: #1c2a31;
  box-shadow: 0 24px 60px rgba(9, 24, 29, .32);
}
.annotate-modal-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.annotate-modal-head h2 {
  margin: 0;
  font-family: "Iowan Old Style", "Palatino Linotype", "Book Antiqua", Palatino, Georgia, serif;
  font-size: 1.45rem;
  font-weight: 600;
  line-height: 1.15;
}
.annotate-modal .annotate-icon-btn { border-color: #dbd2c2; color: #1c2a31; }
.annotate-modal .annotate-icon-btn:hover { background: #f2ede2; }
.annotate-modal p { margin: 8px 0 0; color: #586466; font-size: 12.5px; line-height: 1.55; }
.annotate-fallback-text {
  display: block;
  width: 100%;
  min-height: 230px;
  margin-top: 11px;
  padding: 10px;
  border: 1px solid #d8cfc0;
  border-radius: 9px;
  background: #fbf8f0;
  color: #1c2a31;
  font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace;
  font-size: 11.5px;
  line-height: 1.5;
  resize: vertical;
}
@media (max-width: 540px) {
  .annotate-toggle { right: 14px; bottom: 14px; }
  .annotate-panel { width: 100vw; border-left: 0; }
}
@media print {
  .annotate-ui { display: none !important; }
}
@media (prefers-reduced-motion: reduce) {
  .annotate-toggle, .annotate-btn, .annotate-panel { transition: none; }
  .annotate-toggle:hover { transform: none; }
}
</style>"##;

/// Markup for the review-annotation overlay. Include once before `</body>`.
pub const MARKUP: &str = r##"<div id="annotate-root" class="annotate-ui">
  <div id="annotate-layer" class="annotate-layer">
    <div id="annotate-highlight" class="annotate-highlight" aria-hidden="true"></div>
    <div id="annotate-pins" class="annotate-pins"></div>
  </div>
  <div id="annotate-catcher" class="annotate-catcher" hidden></div>
  <button id="annotate-toggle" class="annotate-toggle" type="button" aria-controls="annotate-panel" aria-expanded="false" aria-label="Open review notes and annotate this page">
    <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M13.8 2.7l3.5 3.5-8.9 8.9-4.5 1 1-4.5 8.9-8.9z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M12.2 4.3l3.5 3.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/></svg>
    <span id="annotate-toggle-label">Annotate</span>
    <span id="annotate-count" class="annotate-count" hidden>0</span>
  </button>
  <aside id="annotate-panel" class="annotate-panel" aria-label="Review notes" aria-hidden="true">
    <header class="annotate-head">
      <div>
        <p class="annotate-kicker">Review mode</p>
        <h2>Annotate this page</h2>
      </div>
      <button id="annotate-close" class="annotate-icon-btn" type="button" aria-label="Close review notes">×</button>
    </header>
    <div class="annotate-body">
      <p class="annotate-help">Click any element on the page to attach a note. Click an annotated element again to edit it. Notes stay in this browser until you clear them.</p>
      <div id="annotate-composer" class="annotate-composer" hidden>
        <span class="annotate-target-label">Selected element</span>
        <code id="annotate-target-name"></code>
        <p id="annotate-target-text"></p>
        <label class="annotate-sr-only" for="annotate-text">Note for review</label>
        <textarea id="annotate-text" rows="4" placeholder="What should change or stay the same?"></textarea>
        <div class="annotate-composer-actions">
          <button id="annotate-save" class="annotate-btn is-primary" type="button">Save note</button>
          <button id="annotate-cancel" class="annotate-btn" type="button">Cancel</button>
          <button id="annotate-delete" class="annotate-btn is-danger" type="button" hidden>Delete</button>
          <span id="annotate-status" class="annotate-status" role="status" aria-live="polite"></span>
        </div>
      </div>
      <div id="annotate-empty" class="annotate-empty">No notes on this page yet. Click any element to begin.</div>
      <ol id="annotate-list" class="annotate-list"></ol>
    </div>
    <footer class="annotate-foot">
      <button id="annotate-copy" class="annotate-btn is-primary" type="button">Copy notes</button>
      <button id="annotate-download" class="annotate-btn" type="button">Download .md</button>
      <button id="annotate-clear" class="annotate-btn is-danger" type="button">Clear all</button>
    </footer>
  </aside>
  <div id="annotate-fallback" class="annotate-modal" hidden>
    <div class="annotate-modal-card" role="dialog" aria-modal="true" aria-labelledby="annotate-fallback-title">
      <div class="annotate-modal-head">
        <h2 id="annotate-fallback-title">Copy review notes</h2>
        <button id="annotate-fallback-close" class="annotate-icon-btn" type="button" aria-label="Close copy dialog">×</button>
      </div>
      <p>Automatic copy was blocked by the browser. Select the text below and copy it manually.</p>
      <textarea id="annotate-fallback-text" class="annotate-fallback-text" readonly rows="12"></textarea>
    </div>
  </div>
</div>"##;

/// Inline script for the review-annotation overlay. Include after [`MARKUP`].
pub const SCRIPT: &str = r##"(function () {
  'use strict';

  const root = document.getElementById('annotate-root');
  if (!root) return;

  const highlight = document.getElementById('annotate-highlight');
  const pins = document.getElementById('annotate-pins');
  const catcher = document.getElementById('annotate-catcher');
  const toggle = document.getElementById('annotate-toggle');
  const toggleLabel = document.getElementById('annotate-toggle-label');
  const countBadge = document.getElementById('annotate-count');
  const panel = document.getElementById('annotate-panel');
  const closeBtn = document.getElementById('annotate-close');
  const composer = document.getElementById('annotate-composer');
  const targetName = document.getElementById('annotate-target-name');
  const targetText = document.getElementById('annotate-target-text');
  const textArea = document.getElementById('annotate-text');
  const saveBtn = document.getElementById('annotate-save');
  const cancelBtn = document.getElementById('annotate-cancel');
  const deleteBtn = document.getElementById('annotate-delete');
  const statusLine = document.getElementById('annotate-status');
  const emptyBox = document.getElementById('annotate-empty');
  const list = document.getElementById('annotate-list');
  const copyBtn = document.getElementById('annotate-copy');
  const downloadBtn = document.getElementById('annotate-download');
  const clearBtn = document.getElementById('annotate-clear');
  const fallback = document.getElementById('annotate-fallback');
  const fallbackText = document.getElementById('annotate-fallback-text');
  const fallbackClose = document.getElementById('annotate-fallback-close');

  const fileKey = location.pathname.split('/').pop() || 'index.html';
  const storageKey = 'physics-through-rust-review-v1:' + fileKey;
  const reduceMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  let notes = loadNotes();
  let nextId = notes.reduce(function (max, note) {
    const id = Number(note.id) || 0;
    return Math.max(max, id);
  }, 0) + 1;
  let panelOpen = false;
  let selectedId = null;
  let selectedElement = null;
  let selectedSelector = null;
  let selectedMeta = null;
  let hoveredElement = null;
  let lastPointer = null;
  let overlayFrame = null;
  let statusTimer = null;
  let clearArmed = false;
  let clearTimer = null;

  function loadNotes() {
    try {
      const raw = window.localStorage.getItem(storageKey);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed.filter(function (note) {
        return note && typeof note.selector === 'string' && typeof note.text === 'string' && note.text.trim() !== '';
      }).map(function (note) {
        return {
          id: Number(note.id) || 0,
          selector: note.selector,
          name: typeof note.name === 'string' ? note.name : note.selector,
          snippet: typeof note.snippet === 'string' ? note.snippet : '',
          text: note.text
        };
      });
    } catch (error) {
      return [];
    }
  }

  function persistNotes() {
    try {
      window.localStorage.setItem(storageKey, JSON.stringify(notes));
    } catch (error) {
      // Notes still work for this session; Copy notes and Download .md remain available.
    }
  }

  function escapeId(id) {
    if (window.CSS && typeof window.CSS.escape === 'function') return window.CSS.escape(id);
    return id.replace(/[^a-zA-Z0-9_-]/g, function (character) {
      return '\\' + character;
    });
  }

  function selectorFor(element) {
    if (element.id) {
      const byId = '#' + escapeId(element.id);
      try {
        if (document.querySelectorAll(byId).length === 1) return byId;
      } catch (error) {
        // Fall through to the path builder below.
      }
    }

    const parts = [];
    let node = element;
    while (node && node.nodeType === 1 && node !== document.body) {
      if (node.id) {
        parts.unshift('#' + escapeId(node.id));
        break;
      }
      let index = 1;
      let sibling = node.previousElementSibling;
      while (sibling) {
        if (sibling.tagName === node.tagName) index += 1;
        sibling = sibling.previousElementSibling;
      }
      parts.unshift(node.tagName.toLowerCase() + ':nth-of-type(' + index + ')');
      node = node.parentElement;
    }
    if (node === document.body || parts.length === 0 || parts[0].charAt(0) !== '#') {
      parts.unshift('body');
    }
    return parts.join(' > ');
  }

  function describeElement(element) {
    const tag = element.tagName.toLowerCase();
    const id = element.id ? '#' + element.id : '';
    let className = '';
    if (!id) {
      const classes = (element.getAttribute('class') || '').split(/\s+/).filter(function (name) {
        return name && name.indexOf('annotate') !== 0 && name.indexOf('is-') !== 0;
      });
      if (classes.length) className = '.' + classes[0];
    }
    const aria = element.getAttribute('aria-label');
    const rawText = aria || element.textContent || element.getAttribute('alt') || '';
    const compact = rawText.replace(/\s+/g, ' ').trim();
    const snippet = compact.length > 88 ? compact.slice(0, 85).replace(/\s+$/, '') + '…' : compact;
    return { name: tag + id + className, snippet: snippet || '(no text)' };
  }

  function pickTargetAt(x, y) {
    if (x === null || y === null || x === undefined || y === undefined) return null;
    catcher.hidden = true;
    const element = document.elementFromPoint(x, y);
    catcher.hidden = false;
    if (!element) return null;
    if (element.closest('#annotate-root')) return null;
    const svg = element.closest('svg');
    if (svg) return svg.closest('#annotate-root') ? null : svg;
    if (element === document.body || element === document.documentElement) return null;
    return element;
  }

  function flashStatus(message) {
    if (!statusLine) return;
    statusLine.textContent = message;
    if (statusTimer !== null) window.clearTimeout(statusTimer);
    statusTimer = window.setTimeout(function () {
      statusLine.textContent = '';
      statusTimer = null;
    }, 1800);
  }

  function resetClearButton() {
    clearArmed = false;
    clearBtn.textContent = 'Clear all';
    clearBtn.classList.remove('is-armed');
    if (clearTimer !== null) window.clearTimeout(clearTimer);
    clearTimer = null;
  }

  function visibleRect(element) {
    if (!element || !element.isConnected) return null;
    const rect = element.getBoundingClientRect();
    if (rect.width === 0 && rect.height === 0) return null;
    if (rect.bottom < 0 || rect.top > window.innerHeight || rect.right < 0 || rect.left > window.innerWidth) return null;
    return rect;
  }

  function refreshHighlight() {
    if (!panelOpen) {
      highlight.style.display = 'none';
      return;
    }
    const element = hoveredElement || selectedElement;
    const rect = visibleRect(element);
    if (!rect) {
      highlight.style.display = 'none';
      return;
    }
    highlight.style.display = 'block';
    highlight.style.left = Math.round(rect.left - 3) + 'px';
    highlight.style.top = Math.round(rect.top - 3) + 'px';
    highlight.style.width = Math.round(rect.width + 6) + 'px';
    highlight.style.height = Math.round(rect.height + 6) + 'px';
  }

  function refreshPins() {
    const buttons = pins.querySelectorAll('.annotate-pin');
    buttons.forEach(function (button) {
      const note = notes.find(function (item) { return String(item.id) === button.getAttribute('data-note-id'); });
      if (!note) {
        button.style.display = 'none';
        return;
      }
      const element = document.querySelector(note.selector);
      const rect = visibleRect(element);
      if (!rect) {
        button.style.display = 'none';
        return;
      }
      button.style.display = 'grid';
      button.style.left = Math.round(rect.right - 5) + 'px';
      button.style.top = Math.round(rect.top + 5) + 'px';
    });
  }

  function scheduleOverlayRefresh() {
    if (overlayFrame !== null) return;
    overlayFrame = window.requestAnimationFrame(function () {
      overlayFrame = null;
      refreshHighlight();
      refreshPins();
    });
  }

  function renderPins() {
    pins.textContent = '';
    notes.forEach(function (note, index) {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'annotate-pin';
      button.textContent = String(index + 1);
      button.setAttribute('data-note-id', String(note.id));
      button.setAttribute('aria-label', 'Review note ' + (index + 1) + ' on ' + note.name);
      button.addEventListener('click', function (event) {
        event.preventDefault();
        event.stopPropagation();
        if (!panelOpen) openPanel();
        selectNote(note.id, false);
      });
      pins.appendChild(button);
    });
    refreshPins();
  }

  function updateToolbar() {
    const count = notes.length;
    countBadge.textContent = String(count);
    countBadge.hidden = count === 0;
    toggle.setAttribute('aria-label', count === 0
      ? 'Open review notes and annotate this page'
      : 'Open review notes, ' + count + (count === 1 ? ' note saved' : ' notes saved'));
    emptyBox.hidden = count !== 0;
    copyBtn.disabled = count === 0;
    downloadBtn.disabled = count === 0;
    clearBtn.disabled = count === 0;
    if (count === 0) resetClearButton();
  }

  function findNote(id) {
    return notes.find(function (note) { return note.id === id; }) || null;
  }

  function highlightSelectedListItem() {
    const items = list.querySelectorAll('.annotate-item');
    items.forEach(function (item) {
      item.classList.toggle('is-selected', selectedId !== null && item.getAttribute('data-note-id') === String(selectedId));
    });
  }

  function renderList() {
    list.textContent = '';
    notes.forEach(function (note, index) {
      const item = document.createElement('li');
      item.className = 'annotate-item';
      item.setAttribute('data-note-id', String(note.id));
      item.tabIndex = 0;
      item.setAttribute('role', 'button');
      item.setAttribute('aria-label', 'Edit note ' + (index + 1) + ' on ' + note.name);

      const head = document.createElement('div');
      head.className = 'annotate-item-head';

      const number = document.createElement('span');
      number.className = 'annotate-item-num';
      number.textContent = String(index + 1);

      const meta = document.createElement('span');
      meta.className = 'annotate-item-meta';
      const name = document.createElement('code');
      name.className = 'annotate-item-name';
      name.textContent = note.name;
      const snippet = document.createElement('span');
      snippet.className = 'annotate-item-snippet';
      snippet.textContent = note.snippet || '(no text)';
      meta.appendChild(name);
      meta.appendChild(snippet);

      const remove = document.createElement('button');
      remove.type = 'button';
      remove.className = 'annotate-mini';
      remove.textContent = 'Delete';
      remove.setAttribute('aria-label', 'Delete note ' + (index + 1));
      remove.addEventListener('click', function (event) {
        event.preventDefault();
        event.stopPropagation();
        deleteNote(note.id);
      });

      head.appendChild(number);
      head.appendChild(meta);
      head.appendChild(remove);

      const text = document.createElement('p');
      text.className = 'annotate-item-text';
      text.textContent = note.text;

      item.appendChild(head);
      item.appendChild(text);
      item.addEventListener('click', function () {
        selectNote(note.id, true);
      });
      item.addEventListener('keydown', function (event) {
        if (event.key === 'Enter' || event.key === ' ') {
          event.preventDefault();
          selectNote(note.id, true);
        }
      });

      list.appendChild(item);
    });
    highlightSelectedListItem();
  }

  function refreshAllNotes() {
    updateToolbar();
    renderList();
    renderPins();
  }

  function clearComposer() {
    selectedId = null;
    selectedElement = null;
    selectedSelector = null;
    selectedMeta = null;
    composer.hidden = true;
    textArea.value = '';
    deleteBtn.hidden = true;
    highlightSelectedListItem();
    refreshHighlight();
  }

  function selectElement(element) {
    const selector = selectorFor(element);
    const meta = describeElement(element);
    const existing = notes.find(function (note) { return note.selector === selector; });
    if (existing) {
      selectedId = existing.id;
      selectedElement = element;
      selectedSelector = existing.selector;
      selectedMeta = { name: existing.name, snippet: existing.snippet };
      targetName.textContent = existing.name;
      targetText.textContent = existing.snippet || '(no text)';
      textArea.value = existing.text;
      deleteBtn.hidden = false;
      composer.hidden = false;
      highlightSelectedListItem();
      refreshHighlight();
      textArea.focus();
      return;
    }

    selectedId = null;
    selectedElement = element;
    selectedSelector = selector;
    selectedMeta = meta;
    targetName.textContent = meta.name;
    targetText.textContent = meta.snippet;
    textArea.value = '';
    deleteBtn.hidden = true;
    composer.hidden = false;
    highlightSelectedListItem();
    refreshHighlight();
    if (composer.scrollIntoView) composer.scrollIntoView({ block: 'nearest' });
    textArea.focus();
  }

  function selectNote(id, scrollToTarget) {
    const note = findNote(id);
    if (!note) return;
    selectedId = note.id;
    selectedSelector = note.selector;
    selectedMeta = { name: note.name, snippet: note.snippet };
    selectedElement = document.querySelector(note.selector);
    targetName.textContent = note.name;
    targetText.textContent = note.snippet || '(no text)';
    textArea.value = note.text;
    deleteBtn.hidden = false;
    composer.hidden = false;
    highlightSelectedListItem();
    if (scrollToTarget && selectedElement && selectedElement.scrollIntoView) {
      selectedElement.scrollIntoView({ block: 'center', behavior: reduceMotion ? 'auto' : 'smooth' });
    }
    refreshHighlight();
    if (composer.scrollIntoView) composer.scrollIntoView({ block: 'nearest' });
    textArea.focus();
  }

  function saveCurrentNote() {
    const text = textArea.value.trim();
    if (!text) {
      textArea.focus();
      return;
    }

    if (selectedId !== null) {
      const note = findNote(selectedId);
      if (!note) {
        clearComposer();
        return;
      }
      note.text = text;
      persistNotes();
      renderList();
      renderPins();
      textArea.value = text;
      flashStatus('Saved');
      return;
    }

    if (!selectedSelector || !selectedMeta) return;
    const note = {
      id: nextId,
      selector: selectedSelector,
      name: selectedMeta.name,
      snippet: selectedMeta.snippet,
      text: text
    };
    nextId += 1;
    notes.push(note);
    selectedId = note.id;
    selectedMeta = { name: note.name, snippet: note.snippet };
    persistNotes();
    refreshAllNotes();
    deleteBtn.hidden = false;
    textArea.value = text;
    flashStatus('Saved');
  }

  function deleteNote(id) {
    notes = notes.filter(function (note) { return note.id !== id; });
    persistNotes();
    if (selectedId === id) clearComposer();
    refreshAllNotes();
    flashStatus('Deleted');
  }

  function resetPanelState() {
    hoveredElement = null;
    lastPointer = null;
    clearComposer();
    highlight.style.display = 'none';
  }

  function openPanel() {
    if (panelOpen) return;
    panelOpen = true;
    panel.classList.add('is-open');
    panel.setAttribute('aria-hidden', 'false');
    toggle.hidden = true;
    toggle.setAttribute('aria-expanded', 'true');
    catcher.hidden = false;
    updateToolbar();
  }

  function closePanel() {
    if (!panelOpen) return;
    panelOpen = false;
    panel.classList.remove('is-open');
    panel.setAttribute('aria-hidden', 'true');
    toggle.hidden = false;
    toggle.setAttribute('aria-expanded', 'false');
    catcher.hidden = true;
    resetPanelState();
  }

  function buildMarkdown() {
    const lines = [];
    lines.push('# Review notes — ' + document.title);
    lines.push('');
    lines.push('- Page: `' + fileKey + '`');
    lines.push('- Notes: ' + notes.length);
    lines.push('');
    if (notes.length === 0) {
      lines.push('No notes on this page yet.');
      return lines.join('\n') + '\n';
    }
    notes.forEach(function (note, index) {
      lines.push('## ' + (index + 1) + '. `' + note.name + '`');
      if (note.snippet && note.snippet !== '(no text)') {
        lines.push('> ' + note.snippet);
      }
      lines.push('');
      lines.push('- Element: `' + note.selector + '`');
      const noteLines = note.text.replace(/\r\n/g, '\n').split('\n');
      lines.push('- Note: ' + noteLines[0]);
      for (let i = 1; i < noteLines.length; i += 1) {
        lines.push('  ' + noteLines[i]);
      }
      lines.push('');
    });
    return lines.join('\n').replace(/\n+$/, '') + '\n';
  }

  function copyToClipboard(text) {
    if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
      return navigator.clipboard.writeText(text).then(function () {
        return true;
      }).catch(function () {
        return legacyCopy(text);
      });
    }
    return Promise.resolve(legacyCopy(text));
  }

  function legacyCopy(text) {
    const helper = document.createElement('textarea');
    helper.value = text;
    helper.setAttribute('readonly', '');
    helper.style.position = 'fixed';
    helper.style.left = '-9999px';
    helper.style.top = '0';
    document.body.appendChild(helper);
    helper.focus();
    helper.select();
    let ok = false;
    try {
      ok = document.execCommand('copy');
    } catch (error) {
      ok = false;
    }
    helper.remove();
    return ok;
  }

  function showFallback(text) {
    fallbackText.value = text;
    fallback.hidden = false;
    fallbackText.focus();
    fallbackText.select();
  }

  catcher.addEventListener('pointerdown', function (event) {
    lastPointer = { x: event.clientX, y: event.clientY };
  });

  catcher.addEventListener('mousemove', function (event) {
    lastPointer = { x: event.clientX, y: event.clientY };
    hoveredElement = pickTargetAt(event.clientX, event.clientY);
    refreshHighlight();
  });

  catcher.addEventListener('mouseleave', function () {
    hoveredElement = null;
    refreshHighlight();
  });

  catcher.addEventListener('click', function (event) {
    const point = lastPointer || { x: event.clientX, y: event.clientY };
    const target = pickTargetAt(point.x, point.y);
    if (target) selectElement(target);
  });

  catcher.addEventListener('wheel', function (event) {
    window.scrollBy(event.deltaX, event.deltaY);
    event.preventDefault();
  }, { passive: false });

  toggle.addEventListener('click', openPanel);
  closeBtn.addEventListener('click', closePanel);

  textArea.addEventListener('keydown', function (event) {
    if ((event.metaKey || event.ctrlKey) && event.key === 'Enter') {
      event.preventDefault();
      saveCurrentNote();
    }
  });

  saveBtn.addEventListener('click', saveCurrentNote);
  cancelBtn.addEventListener('click', function () {
    clearComposer();
  });
  deleteBtn.addEventListener('click', function () {
    if (selectedId !== null) deleteNote(selectedId);
  });

  copyBtn.addEventListener('click', function () {
    const markdown = buildMarkdown();
    copyToClipboard(markdown).then(function (ok) {
      if (ok) {
        copyBtn.textContent = 'Copied ✓';
        flashStatus('Notes copied');
        window.setTimeout(function () {
          copyBtn.textContent = 'Copy notes';
        }, 1700);
      } else {
        showFallback(markdown);
      }
    });
  });

  downloadBtn.addEventListener('click', function () {
    const blob = new Blob([buildMarkdown()], { type: 'text/markdown;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = 'review-notes-' + fileKey.replace(/\.html?$/i, '') + '.md';
    document.body.appendChild(link);
    link.click();
    link.remove();
    window.setTimeout(function () { URL.revokeObjectURL(url); }, 1000);
    flashStatus('Downloaded');
  });

  clearBtn.addEventListener('click', function () {
    if (notes.length === 0) return;
    if (!clearArmed) {
      clearArmed = true;
      clearBtn.textContent = 'Click again to clear';
      clearBtn.classList.add('is-armed');
      clearTimer = window.setTimeout(resetClearButton, 3200);
      return;
    }
    resetClearButton();
    notes = [];
    persistNotes();
    clearComposer();
    refreshAllNotes();
    flashStatus('All notes cleared');
  });

  fallbackClose.addEventListener('click', function () {
    fallback.hidden = true;
  });
  fallback.addEventListener('click', function (event) {
    if (event.target === fallback) fallback.hidden = true;
  });

  document.addEventListener('keydown', function (event) {
    if (event.key !== 'Escape') return;
    if (!fallback.hidden) {
      fallback.hidden = true;
      return;
    }
    if (panelOpen) closePanel();
  });

  window.addEventListener('scroll', scheduleOverlayRefresh, true);
  window.addEventListener('resize', scheduleOverlayRefresh);

  refreshAllNotes();
  closePanel();
  toggle.hidden = false;
  toggle.setAttribute('aria-expanded', 'false');
}());"##;
