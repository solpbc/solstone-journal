// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The desktop app around this page draws its window buttons over it
// (contracts/journal-web-host/window.json). It says how much room they take,
// and asks for a view by its number in the side menu. The page tells it what is
// in that menu, and when Escape was of no use here. In a browser, or an app that
// says none of it, nothing here does anything.
(function () {
  'use strict';

  const words = window.solstoneWindowContract;
  const strip = document.getElementById('window-top');
  const sky = document.getElementById('sunarc');
  let messages = 0;
  let sentMenu = null;
  let asked = null;
  const onScreen = () => window.solDashboardHost?.onScreen !== false;
  let wasOnScreen = onScreen();

  function send(type, fields) {
    const host = window.solstoneJournalHost;
    if (!words || window.top !== window || host?.version !== words.version || typeof host.send !== 'function'
        || !Array.isArray(host.types) || !host.types.includes(type)) return;
    try {
      Promise.resolve(host.send({ type, id: `window:${++messages}`, version: words.messageVersion, ...fields }))
        .catch(() => {});
    } catch (_) {}
  }

  // ---- the strip
  // The page scrolls, and nothing of it may show behind the app's buttons. So
  // the sky behind the page is drawn once more over it, as tall as the strip.
  function paintStrip() {
    if (!strip || !sky || !document.documentElement.hasAttribute('data-window-top')) return;
    strip.style.backgroundColor = sky.style.backgroundColor;
    const layers = [];
    for (const layer of sky.children) {
      const copy = layer.cloneNode(false);
      if (layer instanceof HTMLCanvasElement && layer.width > 1) {
        // Only the part that shows. The rest of a full window's canvas is spare.
        const scale = layer.height / Math.max(1, sky.clientHeight);
        copy.height = Math.min(layer.height, Math.ceil(strip.clientHeight * scale));
        copy.style.height = `${copy.height / scale}px`;
        if (copy.height) copy.getContext('2d').drawImage(layer, 0, 0);
      }
      layers.push(copy);
    }
    strip.replaceChildren(...layers);
  }
  sky?.addEventListener('sunarc-painted', paintStrip);

  // ---- the scroll bar
  // The window's own runs to the top edge, where the app's buttons are, and it
  // can't start lower. So it is off, and one that does stands in for it. Each
  // side hears of its own moves late, when a scroll or a drag has gone on. It
  // leaves alone the place it was put in, or the two would hold each other back.
  const root = document.documentElement;
  const bar = document.getElementById('window-scroll');
  let spare = 0;
  let barPut = -1;
  let pagePut = -1;
  let still;
  let measuring = 0;
  const near = (a, b) => Math.abs(a - b) < 1;
  const toScroll = () => (root.hasAttribute('data-window-top') && CSS.supports('scrollbar-width', 'none')
    ? root.scrollHeight - root.clientHeight : 0);
  function fitBar() {
    spare = toScroll();
    bar.hidden = spare < 1;
    if (bar.hidden) return;
    bar.firstElementChild.style.height = `${spare + bar.clientHeight}px`;
    placeBar();
  }
  function placeBar() {
    if (near(window.scrollY, pagePut)) return;
    pagePut = -1;
    bar.scrollTop = window.scrollY;
    barPut = bar.scrollTop;
  }
  function pageMoved() {
    if (toScroll() !== spare) fitBar();
    else if (!bar.hidden) placeBar();
    bar.toggleAttribute('data-moving', true);
    clearTimeout(still);
    still = setTimeout(() => bar.toggleAttribute('data-moving', false), 900);
  }
  // Chromium's floating bar answers only to a wheel turned on the bar itself:
  // not to the page moving, the pointer, a press or a drag. One the page styles
  // is a plain bar and does, so there the stylesheet draws it.
  function drawBar() {
    if (!('userAgentData' in navigator) || root.style.getPropertyValue('--window-bar') !== '0px') return;
    bar.toggleAttribute('data-drawn', true);
    bar.addEventListener('pointerenter', () => bar.toggleAttribute('data-near', true));
    bar.addEventListener('pointerleave', () => bar.toggleAttribute('data-near', false));
  }
  // What hangs below the page, a menu or a view still loading, makes it longer
  // and leaves its size alone. So each change of the view is measured too.
  function viewChanged() {
    measuring ||= requestAnimationFrame(() => {
      measuring = 0;
      if (toScroll() !== spare) fitBar();
    });
  }
  function barMoved() {
    if (bar.hidden || near(bar.scrollTop, barPut)) return;
    barPut = -1;
    pagePut = bar.scrollTop;
    window.scrollTo({ top: pagePut, behavior: 'instant' });
  }

  // ---- the side menu, by number
  const menuLinks = () => Array.from(document.querySelectorAll('#app-rail a[data-app-name]')).slice(0, words.menuMax);
  // A press waits for the page to be there to take it, and only the last one.
  // It can come first and the window after it. Putting the window away ends it.
  function openAsked() {
    if (asked === null || document.documentElement.hasAttribute('data-dashboard-covered') || !onScreen()) return;
    const links = menuLinks();
    if (!links.length) return;
    const link = links[asked - 1];
    asked = null;
    if (link && !openedOverPage()) link.click();
  }
  function menuDrawn() {
    if (!words) return;
    const items = menuLinks().map(link => ({
      id: link.dataset.appName,
      label: link.querySelector('.app-chrome-label').textContent
    }));
    const menu = JSON.stringify(items);
    if (menu !== sentMenu) {
      sentMenu = menu;
      send(words.menu, { items });
    }
    openAsked();
  }

  // ---- Escape
  // It belongs to the page first. Whatever it closes or stops there changes the
  // page while the key is handled, so a press that changed nothing was of no use.
  // The browser closes its own dialogs afterwards, and a field keeps the key.
  let watching = null;
  let changed = false;
  function openedOverPage() {
    if (document.fullscreenElement || document.body.classList.contains('has-managed-dialog')) return true;
    return ['dialog[open]', ':popover-open'].some(open => {
      try { return document.querySelector(open) !== null; } catch (_) { return false; }
    });
  }
  // Hiding what is hidden already changes nothing.
  function note(records) {
    changed ||= records.some(one => one.type !== 'attributes'
      || one.oldValue !== one.target.getAttributeNS(one.attributeNamespace, one.attributeName));
  }
  function pressed(event) {
    window.removeEventListener('keydown', unused);
    watching?.disconnect();
    watching = null;
    if (event.key !== 'Escape' || event.repeat || event.isComposing || openedOverPage()
        || event.target.closest?.('input, textarea, select, [contenteditable]')) return;
    // The browser hands changes over between two listeners, so most come here.
    // Only what the last one changed is still to be taken in `unused`.
    changed = false;
    watching = new MutationObserver(note);
    watching.observe(document, {
      subtree: true, childList: true, attributes: true, attributeOldValue: true, characterData: true
    });
    // Added during the press, so it comes after every other listener.
    window.addEventListener('keydown', unused);
  }
  function unused(event) {
    window.removeEventListener('keydown', unused);
    if (watching) note(watching.takeRecords());
    watching?.disconnect();
    watching = null;
    if (event.key === 'Escape' && !event.defaultPrevented && !changed) send(words.escape);
  }

  if (words && window.top === window && window.solstoneJournalHost) {
    window.addEventListener(words.event, event => {
      const said = event.detail;
      if (said?.version !== words.messageVersion) return;
      // The room itself is set in shell.html, which hears this first.
      if ('strip' in said) {
        paintStrip();
        fitBar();
      }
      if (Number.isInteger(said.open) && said.open >= 1 && said.open <= words.menuMax) {
        asked = said.open;
        openAsked();
      }
    });
    window.addEventListener('sol-dashboard-unlocked', openAsked);
    window.addEventListener('sol-host-state', () => {
      if (wasOnScreen && !onScreen()) asked = null;
      wasOnScreen = onScreen();
      openAsked();
    });
    window.addEventListener('keydown', pressed, true);
    drawBar();
    window.addEventListener('scroll', pageMoved, { passive: true });
    window.addEventListener('resize', fitBar);
    bar.addEventListener('scroll', barMoved, { passive: true });
    // A press on it leaves the typing where it is, as on the window's own.
    bar.addEventListener('mousedown', event => event.preventDefault());
    new ResizeObserver(fitBar).observe(document.body);
    new MutationObserver(viewChanged).observe(document.getElementById('main-content'), {
      subtree: true, childList: true, attributeFilter: ['class', 'style', 'hidden', 'open']
    });
  }

  window.solWindowHost = { menuDrawn };
})();
