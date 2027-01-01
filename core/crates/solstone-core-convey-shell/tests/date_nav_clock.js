// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const nodeAssert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

let executedCases = 0;
let passedCases = 0;
function recordCase(assertion) {
  executedCases += 1;
  const result = assertion();
  passedCases += 1;
  return result;
}
const assert = new Proxy(nodeAssert, {
  apply(target, thisArg, args) {
    return recordCase(() => Reflect.apply(target, thisArg, args));
  },
  get(target, property) {
    const value = Reflect.get(target, property);
    if (typeof value !== 'function') return value;
    return (...args) => recordCase(() => Reflect.apply(value, target, args));
  },
});

class ClassList {
  constructor(element) {
    this.element = element;
    this.values = new Set();
  }

  add(...names) {
    names.forEach((name) => this.values.add(name));
    this.element._syncClassString();
  }

  remove(...names) {
    names.forEach((name) => this.values.delete(name));
    this.element._syncClassString();
  }

  toggle(name, force) {
    const present = force === undefined ? !this.values.has(name) : force;
    if (present) this.values.add(name);
    else this.values.delete(name);
    this.element._syncClassString();
    return present;
  }

  contains(name) {
    return this.values.has(name);
  }

  toString() {
    return Array.from(this.values).join(' ');
  }
}

function parseAttributes(source, element) {
  if (!source) return;
  const attributePattern = /([a-zA-Z0-9_:-]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g;
  let match;
  while ((match = attributePattern.exec(source))) {
    const name = match[1];
    const value = match[2] ?? match[3] ?? match[4] ?? '';
    element.setAttribute(name, value);
  }
}

function parseHtml(html, root, doc) {
  root.replaceChildren();
  const stack = [root];
  const tagPattern = /<\/?[^>]+>/g;
  let match;
  while ((match = tagPattern.exec(html))) {
    const token = match[0];
    if (token.startsWith('</')) {
      const tagName = token.slice(2, -1).trim().toUpperCase();
      const index = stack.map((element) => element.tagName).lastIndexOf(tagName);
      if (index > 0) stack.length = index;
      continue;
    }
    if (token.startsWith('<!')) continue;
    const selfClosing = token.endsWith('/>');
    const parts = /^<\s*([^\s/>]+)([\s\S]*?)\/?>$/.exec(token);
    if (!parts) continue;
    const child = doc.createElement(parts[1]);
    parseAttributes(parts[2], child);
    stack[stack.length - 1].appendChild(child);
    if (!selfClosing && !['BR', 'IMG', 'INPUT', 'META', 'LINK', 'RECT', 'PATH'].includes(child.tagName)) {
      stack.push(child);
    }
  }
}

function createDatasetProxy(element) {
  const store = {};
  return new Proxy(store, {
    set(target, prop, value) {
      target[prop] = String(value);
      const kebab = 'data-' + String(prop).replace(/[A-Z]/g, (m) => '-' + m.toLowerCase());
      element.attributes[kebab] = String(value);
      return true;
    },
    get(target, prop) {
      return target[prop];
    },
    deleteProperty(target, prop) {
      delete target[prop];
      const kebab = 'data-' + String(prop).replace(/[A-Z]/g, (m) => '-' + m.toLowerCase());
      delete element.attributes[kebab];
      return true;
    },
  });
}

class MockElement {
  constructor(tagName, ownerDoc) {
    this.tagName = (tagName || 'DIV').toUpperCase();
    this.ownerDocument = ownerDoc;
    this.nodeType = this.tagName === '#TEXT' ? 3 : 1;
    this.children = [];
    this.parentNode = null;
    this.nextSibling = null;
    this.attributes = {};
    this._textContent = '';
    this._nodeValue = '';
    this._className = '';
    this.classList = new ClassList(this);
    this.dataset = createDatasetProxy(this);
    this.disabled = false;
    this.hidden = false;
    this.tabIndex = 0;
    this.type = 'button';
    this.title = '';
    this.style = {
      _props: {},
      setProperty: (k, v) => {
        this.style._props[k] = String(v);
      },
      getPropertyValue: (k) => this.style._props[k] || '',
    };
    this._listeners = new Map();
  }

  get nodeValue() {
    return this.nodeType === 3 ? this._nodeValue : null;
  }

  set nodeValue(val) {
    this._nodeValue = String(val);
    this._textContent = String(val);
  }

  get childNodes() {
    return this.children;
  }

  get firstChild() {
    return this.children[0] || null;
  }

  get lastChild() {
    return this.children[this.children.length - 1] || null;
  }

  get className() {
    return this._className;
  }

  set className(val) {
    this._className = String(val || '');
    this.classList.values = new Set(this._className.split(/\s+/).filter(Boolean));
  }

  _syncClassString() {
    this._className = Array.from(this.classList.values).join(' ');
  }

  get textContent() {
    if (this.nodeType === 3) return this._nodeValue;
    return this.children.length > 0
      ? this.children.map((c) => c.textContent).join('')
      : this._textContent;
  }

  set textContent(val) {
    if (this.nodeType === 3) {
      this._nodeValue = String(val);
      this._textContent = String(val);
    } else {
      this.replaceChildren();
      this._textContent = String(val);
      if (val) {
        const textNode = this.ownerDocument.createTextNode(val);
        this.appendChild(textNode);
      }
    }
  }

  get innerHTML() {
    return '';
  }

  set innerHTML(html) {
    parseHtml(html, this, this.ownerDocument);
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === 'class') {
      this.className = String(value);
    }
    if (name === 'hidden') {
      this.hidden = true;
    }
    if (name.startsWith('data-')) {
      const camel = name
        .slice(5)
        .replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());
      this.dataset[camel] = String(value);
    }
  }

  getAttribute(name) {
    if (name === 'class') return this._className;
    return this.attributes[name] !== undefined ? this.attributes[name] : null;
  }

  hasAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name);
  }

  removeAttribute(name) {
    delete this.attributes[name];
    if (name === 'class') this.className = '';
    if (name === 'hidden') this.hidden = false;
    if (name.startsWith('data-')) {
      const camel = name
        .slice(5)
        .replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());
      delete this.dataset[camel];
    }
  }

  appendChild(child) {
    if (child.parentNode) {
      child.parentNode.removeChild(child);
    }
    child.parentNode = this;
    const last = this.children[this.children.length - 1];
    if (last) last.nextSibling = child;
    child.nextSibling = null;
    this.children.push(child);
    return child;
  }

  append(...items) {
    for (const item of items) {
      if (typeof item === 'string') {
        const textNode = this.ownerDocument.createTextNode(item);
        this.appendChild(textNode);
      } else if (item) {
        this.appendChild(item);
      }
    }
  }

  insertBefore(newChild, refChild) {
    if (newChild.parentNode) {
      newChild.parentNode.removeChild(newChild);
    }
    newChild.parentNode = this;
    if (!refChild) {
      this.appendChild(newChild);
      return newChild;
    }
    const idx = this.children.indexOf(refChild);
    if (idx === -1) {
      this.appendChild(newChild);
      return newChild;
    }
    const prev = idx > 0 ? this.children[idx - 1] : null;
    if (prev) prev.nextSibling = newChild;
    newChild.nextSibling = refChild;
    this.children.splice(idx, 0, newChild);
    return newChild;
  }

  removeChild(child) {
    const idx = this.children.indexOf(child);
    if (idx === -1) return child;
    const prev = idx > 0 ? this.children[idx - 1] : null;
    if (prev) {
      prev.nextSibling = child.nextSibling;
    }
    child.parentNode = null;
    child.nextSibling = null;
    this.children.splice(idx, 1);
    return child;
  }

  replaceChildren(...newChildren) {
    while (this.children.length > 0) {
      this.removeChild(this.children[0]);
    }
    for (const c of newChildren) {
      if (c) this.appendChild(c);
    }
  }

  querySelector(selector) {
    return this.querySelectorAll(selector)[0] || null;
  }

  querySelectorAll(selector) {
    const results = [];
    const test = (el) => {
      if (el.nodeType === 1 && matchesSelector(el, selector)) {
        results.push(el);
      }
      for (const child of el.children) {
        test(child);
      }
    };
    for (const child of this.children) {
      test(child);
    }
    return results;
  }

  closest(selector) {
    let curr = this;
    while (curr) {
      if (curr.nodeType === 1 && matchesSelector(curr, selector)) return curr;
      curr = curr.parentNode;
    }
    return null;
  }

  contains(node) {
    let curr = node;
    while (curr) {
      if (curr === this) return true;
      curr = curr.parentNode;
    }
    return false;
  }

  matches(selector) {
    return matchesSelector(this, selector);
  }

  addEventListener(type, listener, options) {
    if (!this._listeners.has(type)) this._listeners.set(type, new Set());
    this._listeners.get(type).add(listener);
    if (options && options.signal) {
      options.signal.addEventListener('abort', () => {
        this.removeEventListener(type, listener);
      });
    }
  }

  removeEventListener(type, listener) {
    const set = this._listeners.get(type);
    if (set) set.delete(listener);
  }

  dispatchEvent(event) {
    if (!event.target) {
      event.target = this;
    }
    event.currentTarget = this;
    const set = this._listeners.get(event.type);
    if (set) {
      for (const listener of Array.from(set)) {
        listener(event);
      }
    }
    return true;
  }

  click() {
    const path = [];
    for (let node = this; node; node = node.parentNode) path.push(node);
    const event = {
      type: 'click',
      composedPath: () => path,
      target: this,
      currentTarget: this,
      preventDefault: () => {},
      stopPropagation: () => {},
    };
    this.dispatchEvent(event);
    let p = this.parentNode;
    while (p) {
      p.dispatchEvent(event);
      p = p.parentNode;
    }
    if (this.ownerDocument) {
      this.ownerDocument.dispatchEvent(event);
    }
  }

  focus() {}
  blur() {}
}

function matchesSelector(element, selector) {
  if (!element || element.nodeType !== 1) return false;
  selector = selector.trim();
  if (selector === '*') return true;
  if (selector.includes(',')) {
    return selector.split(',').some((part) => matchesSelector(element, part));
  }
  if (selector.includes(':not(:disabled)')) {
    if (element.disabled) return false;
    selector = selector.replace(':not(:disabled)', '');
  }
  if (selector.includes(':disabled')) {
    if (!element.disabled) return false;
    selector = selector.replace(':disabled', '');
  }
  selector = selector.trim();
  if (!selector) return true;
  const attributes = [...selector.matchAll(/\[([^\]=]+)(?:=["']?([^\]"']+)["']?)?\]/g)];
  let baseSelector = selector.replace(/\[[^\]]+\]/g, '');
  const idMatch = baseSelector.match(/#([\w-]+)/);
  const classMatches = [...baseSelector.matchAll(/\.([\w-]+)/g)];
  const tagMatch = baseSelector.match(/^[a-zA-Z][\w-]*/);
  if (tagMatch && element.tagName !== tagMatch[0].toUpperCase()) return false;
  if (idMatch && element.getAttribute('id') !== idMatch[1]) return false;
  if (classMatches.some((match) => !element.classList.contains(match[1]))) return false;
  return attributes.every((match) => {
    if (!element.hasAttribute(match[1])) return false;
    return match[2] === undefined || element.getAttribute(match[1]) === match[2];
  });
}

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');

const copySrc = fs.readFileSync(path.join(crateDir, 'assets', 'static', 'convey_copy.js'), 'utf8');
const clockSrc = fs.readFileSync(path.join(crateDir, 'assets', 'static', 'journal_clock.js'), 'utf8');
const dateFormatSrc = fs.readFileSync(path.join(crateDir, 'assets', 'static', 'date_format.js'), 'utf8');
const dayGridSrc = fs.readFileSync(path.join(crateDir, 'assets', 'static', 'day-grid.js'), 'utf8');
const dateNavSrc = fs.readFileSync(path.join(crateDir, 'assets', 'static', 'date-nav.js'), 'utf8');

async function run() {
  const fixedInstant = Date.parse('2026-09-30T18:00:00.000Z');

  const docListeners = new Map();
  const documentObj = {
    createElement: (tag) => new MockElement(tag, documentObj),
    createTextNode: (text) => {
      const el = new MockElement('#text', documentObj);
      el.nodeValue = text;
      return el;
    },
    querySelector: (sel) => documentElement.querySelector(sel),
    querySelectorAll: (sel) => documentElement.querySelectorAll(sel),
    getElementById: () => null,
    addEventListener: (type, fn, opts) => {
      if (!docListeners.has(type)) docListeners.set(type, new Set());
      docListeners.get(type).add(fn);
      if (opts?.signal) {
        opts.signal.addEventListener('abort', () => docListeners.get(type)?.delete(fn));
      }
    },
    removeEventListener: (type, fn) => {
      docListeners.get(type)?.delete(fn);
    },
    dispatchEvent: (event) => {
      const set = docListeners.get(event.type);
      if (set) {
        for (const fn of Array.from(set)) {
          fn(event);
        }
      }
    },
  };

  const documentElement = new MockElement('html', documentObj);
  const body = new MockElement('body', documentObj);
  documentElement.appendChild(body);
  documentObj.body = body;

  const navHost = new MockElement('div', documentObj);
  navHost.setAttribute('data-date-nav', '');
  body.appendChild(navHost);

  const headingEl = new MockElement('h1', documentObj);
  headingEl.setAttribute('data-date-nav-heading', '');
  body.appendChild(headingEl);

  const locationObj = {
    pathname: '/app/records/20260901',
    search: '',
    href: '',
  };

  const windowObj = {
    location: locationObj,
    document: documentObj,
    addEventListener: documentObj.addEventListener,
    removeEventListener: documentObj.removeEventListener,
    dispatchEvent: documentObj.dispatchEvent,
    requestAnimationFrame: (cb) => setTimeout(cb, 0),
    cancelAnimationFrame: (id) => clearTimeout(id),
    setTimeout: (cb, ms) => setTimeout(cb, ms),
    clearTimeout: (id) => clearTimeout(id),
    solShellData: {
      apps: [
        {
          id: 'records',
          name: 'records',
          date_nav: { allow_future: true, unit: 'record' },
        },
      ],
    },
    apiJson: async (url) => {
      if (url.includes('api/index')) {
        return {
          coverage: { start: '20260901', end: '20261031' },
          months: { '202609': 1, '202610': 1 },
        };
      }
      if (url.includes('api/stats/202610')) {
        return { '20261001': 1, '20261002': 0 };
      }
      if (url.includes('api/stats/202609')) {
        return { '20260901': 1 };
      }
      return {};
    },
  };

  const context = {
    window: windowObj,
    document: documentObj,
    Intl,
    URLSearchParams,
    Date,
    console,
    AbortController,
    requestAnimationFrame: (cb) => setTimeout(cb, 0),
    cancelAnimationFrame: (id) => clearTimeout(id),
  };

  journalContext(context);
  vm.runInContext(copySrc, context, { filename: 'convey_copy.js' });
  vm.runInContext(clockSrc, context, { filename: 'journal_clock.js' });
  vm.runInContext(dateFormatSrc, context, { filename: 'date_format.js' });
  vm.runInContext(dayGridSrc, context, { filename: 'day-grid.js' });

  // Seed Tokyo before date-nav load
  context.window.JournalClock.setNow(() => fixedInstant);
  context.window.JournalClock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo', week_start: 0 });

  vm.runInContext(dateNavSrc, context, { filename: 'date-nav.js' });

  // Mount real nav via workspace:mounted event
  documentObj.dispatchEvent({
    type: 'workspace:mounted',
    detail: { appName: 'records' },
  });

  // Wait for index promise
  await new Promise((resolve) => setTimeout(resolve, 50));

  // 1. Click [data-date-nav-today]. navigateTo writes window.location.href ending with 20261001
  const todayBtn = documentObj.querySelector('[data-date-nav-today]');
  assert.ok(todayBtn, 'today button exists');
  todayBtn.click();
  assert.ok(
    locationObj.href.endsWith('20261001'),
    `today navigation href must end with 20261001: ${locationObj.href}`
  );

  // 2. Simulate navigation to that day (location.pathname = '/app/records/20261001', dispatch workspace:mounted)
  locationObj.pathname = '/app/records/20261001';
  documentObj.dispatchEvent({
    type: 'workspace:mounted',
    detail: { appName: 'records' },
  });
  await new Promise((resolve) => setTimeout(resolve, 50));

  const triggerBtn = documentObj.querySelector('[data-date-nav-trigger]');
  assert.ok(triggerBtn, 'trigger button exists');
  triggerBtn.click();
  await new Promise((resolve) => setTimeout(resolve, 50));

  // The open calendar stays inside the page, whichever side its control is on
  // and whether or not a rail stands beside the page.
  const page = documentObj.createElement('main');
  page.setAttribute('id', 'main-content');
  body.appendChild(page);
  documentObj.documentElement = documentElement;
  const navRoot = documentObj.querySelector('[data-date-nav-root]');
  const popover = documentObj.querySelector('[data-date-nav-popover]');
  const at = (element, left, width) => { element.getBoundingClientRect = () => ({ left, width, right: left + width }); };
  const placed = (screen, rail, left, width) => {
    documentElement.clientWidth = screen;
    at(page, rail, screen - rail);
    at(navRoot, left, width);
    at(navRoot.querySelector('.date-nav-content__bar'), left, width);
    at(popover, 0, Math.min(336, screen - 32));
    documentObj.dispatchEvent({ type: 'resize' });
    const { width: wide } = popover.getBoundingClientRect();
    const from = popover.style.left ? left + parseFloat(popover.style.left) : left + width - wide;
    return { from, to: from + wide };
  };
  for (const [screen, rail] of [[360, 0], [768, 112], [1138, 220], [1280, 220]]) {
    for (const left of [rail + 4, rail + 60, screen - 260]) {
      const { from, to } = placed(screen, rail, left, 250);
      assert.ok(from >= rail && to <= screen, `calendar at ${from} to ${to} on a page from ${rail} to ${screen}`);
    }
  }
  placed(1280, 220, 1000, 250);
  assert.ok(!popover.style.left, 'a control at the right keeps the calendar under its right edge');
  body.children.splice(body.children.indexOf(page), 1);

  // Read cells in October grid
  const cells = documentObj.querySelectorAll('[data-date-nav-cell="day"]');
  const cell20261001 = cells.find((c) => c.dataset.value === '20261001');
  assert.ok(cell20261001, 'cell 20261001 exists');
  assert.strictEqual(cell20261001.disabled, false);

  const cell20261002 = cells.find((c) => c.dataset.value === '20261002');
  assert.ok(cell20261002, 'cell 20261002 exists');
  assert.strictEqual(cell20261002.disabled, false, 'future cell 20261002 is not disabled under allow_future');

  // The 1st sits under its own weekday, Sunday-first: October 1, 2026 is a Thursday.
  const dayGrid = documentObj.querySelector('[data-date-nav-grid]');
  const [weekdayRow, firstWeek, secondWeek] = dayGrid.children;
  assert.strictEqual(weekdayRow.querySelectorAll('[role="columnheader"]').length, 7, 'day grid has seven weekday headers');
  assert.strictEqual(firstWeek.children.length, 7, 'first week row fills seven columns');
  assert.strictEqual(firstWeek.children.indexOf(cell20261001.parentNode), 4, 'October 1, 2026 sits in the Thursday column');
  assert.strictEqual(secondWeek.children[0].querySelector('[data-date-nav-cell]').dataset.value, '20261004', 'second week starts on Sunday, October 4');

  // Down keeps the column: from the 1st to the 8th.
  documentObj.querySelector('[data-date-nav-root]').dispatchEvent({
    type: 'keydown',
    key: 'ArrowDown',
    target: cell20261001,
    preventDefault: () => {},
    stopPropagation: () => {},
  });
  const cell20261008 = cells.find((c) => c.dataset.value === '20261008');
  assert.strictEqual(cell20261008.tabIndex, 0, 'ArrowDown from October 1 moves to October 8');

  // Escape closes the calendar wherever the focus is: a press on the date
  // button leaves it there, or nowhere. With nothing open the key is not ours.
  const escape = (target) => {
    let used = false;
    documentObj.dispatchEvent({ type: 'keydown', key: 'Escape', target, preventDefault: () => { used = true; } });
    return used;
  };
  for (const [where, target] of [['the date button', triggerBtn], ['the page', body]]) {
    if (triggerBtn.getAttribute('aria-expanded') !== 'true') triggerBtn.click();
    assert.strictEqual(escape(target), true, `Escape from ${where} is used by the open calendar`);
    assert.strictEqual(triggerBtn.getAttribute('aria-expanded'), 'false', `Escape from ${where} closes the calendar`);
    assert.strictEqual(escape(target), false, `Escape from ${where} is left alone once it is closed`);
  }

  const { DateNav, JournalClock, JournalI18n } = windowObj;
  for (const [first, column, start, next] of [
    [1, 3, '20260928', '20261005'], [6, 5, '20260926', '20261003'],
    [5, 6, '20260925', '20261002'], [0, 4, '20260927', '20261004'],
  ]) {
    JournalClock.seed({ tz: 'Asia/Tokyo', week_start: first, label: 'Tokyo' });
    assert.strictEqual(DateNav.weekStart('20261001'), start);
    assert.strictEqual(DateNav.stepDay(start, 1, { step: 'week' }), next);
    assert.strictEqual(DateNav.weekHeadingLabel(start), JournalI18n.render('journal.window.shared.date.nav.week.current'));
    assert.strictEqual(DateNav.weekHeadingLabel(start, next), JournalI18n.render('journal.window.shared.date.nav.week.previous'));
    triggerBtn.click();
    await new Promise(resolve => setImmediate(resolve));
    const [headers, row] = dayGrid.children;
    const cell = row.children[column].querySelector('[data-date-nav-cell]');
    assert.strictEqual(cell.dataset.value, '20261001');
    assert.strictEqual(headers.children[column].getAttribute('aria-label'), JournalI18n.render('journal.window.date.weekdays.thursday'));
    escape(triggerBtn);
  }
  JournalClock.seed({ tz: 'Invalid/Zone', today: '20270104', week_start: 1 });
  assert.strictEqual(DateNav.weekHeadingLabel('20270104'), JournalI18n.render('journal.window.shared.date.nav.week.current'));
  assert.strictEqual(DateNav.weekStart('20270103'), '20261228');
  assert.strictEqual(DateNav.weekStart('20260308'), '20260302');
  assert.strictEqual(DateNav.stepDay('20261026', 1, { step: 'week' }), '20261102');
  JournalClock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo', week_start: 0 });
  assert.strictEqual(DateNav.weekStart('20270103'), '20270103');
  JournalClock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo' });
  assert.strictEqual(DateNav.weekStart('20270103'), '20261228', 'missing week start resets Sunday to Monday');

  const config = windowObj.solShellData.apps[0].date_nav;
  config.step = 'week';
  JournalClock.seed({ tz: 'Asia/Tokyo', week_start: 1, label: 'Tokyo' });
  documentObj.dispatchEvent({ type: 'workspace:mounted', detail: { appName: 'records' } });
  await new Promise(resolve => setImmediate(resolve));
  assert.strictEqual(DateNav.day(), '20260928');
  documentObj.querySelector('[data-date-nav-trigger]').click();
  await new Promise(resolve => setImmediate(resolve));
  assert.deepStrictEqual(documentObj.querySelectorAll('[data-date-nav-cell="week"]').map(c => c.dataset.value),
    ['20260907', '20260914', '20260921', '20260928']);
  documentObj.querySelector('[data-date-nav-today]').click();
  assert.ok(locationObj.href.endsWith('20260928'));
  delete config.step;
  JournalClock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo', week_start: 0 });
  documentObj.dispatchEvent({ type: 'workspace:mounted', detail: { appName: 'records' } });
  await new Promise(resolve => setImmediate(resolve));

  // 3. Heading element contains one [data-zone-note]
  const headingNote = headingEl.querySelector('[data-zone-note]');
  assert.ok(headingNote, 'heading contains one [data-zone-note]');

  // A view that shows the date only in the bar hides its heading, not the note.
  headingEl.replaceChildren();
  headingEl.className = 'visually-hidden';
  documentObj.dispatchEvent({ type: 'workspace:mounted', detail: { appName: 'records' } });
  await new Promise((resolve) => setTimeout(resolve, 50));
  const shownNote = body.querySelector('[data-zone-note]');
  assert.ok(shownNote && !headingEl.contains(shownNote), 'the clock note stands outside a hidden heading');
  shownNote.parentNode.removeChild(shownNote);
  headingEl.className = '';
  documentObj.dispatchEvent({ type: 'workspace:mounted', detail: { appName: 'records' } });
  await new Promise((resolve) => setTimeout(resolve, 50));

  // 4. Seed Denver on same instant, call label update again -> note absent
  context.window.JournalClock.seed({ tz: 'America/Denver', label: 'Denver' });
  documentObj.dispatchEvent({
    type: 'workspace:mounted',
    detail: { appName: 'records' },
  });
  await new Promise((resolve) => setTimeout(resolve, 50));
  const headingNoteAfter = headingEl.querySelector('[data-zone-note]');
  assert.strictEqual(headingNoteAfter, null, 'heading note is absent after switching to Denver');

  // 5. Second app, allow_future: false, coverage end: '20260929', pathname day 20260929
  windowObj.solShellData.apps.push({
    id: 'pastapp',
    name: 'pastapp',
    date_nav: { allow_future: false, unit: 'item' },
  });
  locationObj.pathname = '/app/pastapp/20260929';
  windowObj.apiJson = async (url) => {
    if (url.includes('api/index')) {
      return {
        coverage: { start: '20260901', end: '20260929' },
        months: { '202609': 1 },
      };
    }
    return {};
  };

  documentObj.dispatchEvent({
    type: 'workspace:mounted',
    detail: { appName: 'pastapp' },
  });
  await new Promise((resolve) => setTimeout(resolve, 50));

  const nextBtn = documentObj.querySelector('[data-date-nav-next]');
  assert.ok(nextBtn, 'next button exists');
  assert.strictEqual(nextBtn.disabled, true, 'next button is disabled when at coverage end and allow_future is false');

  // Pathname day 20260928 with same coverage: forward control not disabled
  locationObj.pathname = '/app/pastapp/20260928';
  documentObj.dispatchEvent({
    type: 'workspace:mounted',
    detail: { appName: 'pastapp' },
  });
  await new Promise((resolve) => setTimeout(resolve, 50));

  const nextBtn28 = documentObj.querySelector('[data-date-nav-next]');
  assert.strictEqual(nextBtn28.disabled, false, 'next button is enabled when not at coverage end');

  // A day step taken in place (a view's update calls setDay) onto the last or
  // first day turns off the arrow that was pressed. A browser drops focus from
  // a button it turns off, so the stand-in does too. Focus goes to the date
  // button, never to the page. One run per view whose update steps the day,
  // each with its own date settings. Compare by identity: a failing compare of
  // two stand-in elements would print the whole stand-in tree.
  {
    const focusName = () => {
      const el = documentObj.activeElement;
      return el ? `${el.tagName} ${Object.keys(el.attributes).join(' ')}` : 'none';
    };
    const dropsFocusWhenOff = (button) => {
      let off = button.disabled;
      Object.defineProperty(button, 'disabled', {
        configurable: true,
        get: () => off,
        set: (value) => {
          off = Boolean(value);
          if (off && documentObj.activeElement === button) documentObj.activeElement = body;
        },
      });
      button.focus = () => {
        if (!off) documentObj.activeElement = button;
      };
    };
    const savedApiJson = windowObj.apiJson;
    const coverage = { start: '20260801', end: '20260929' };
    windowObj.apiJson = async (url) => {
      if (url.includes('api/index')) return { coverage, months: { '202608': 1, '202609': 1 } };
      return {};
    };
    const mountControl = async (name, day) => {
      locationObj.pathname = `/app/${name}/${day}`;
      documentObj.dispatchEvent({ type: 'workspace:mounted', detail: { appName: name } });
      await new Promise((resolve) => setTimeout(resolve, 50));
      const control = {
        prev: documentObj.querySelector('[data-date-nav-prev]'),
        next: documentObj.querySelector('[data-date-nav-next]'),
        trigger: documentObj.querySelector('[data-date-nav-trigger]'),
      };
      assert.ok(control.prev && control.next && control.trigger, `${name}: the arrows and the date button exist`);
      Object.values(control).forEach(dropsFocusWhenOff);
      documentObj.activeElement = body;
      return control;
    };
    const views = [
      { name: 'activities', allowFuture: true },
      { name: 'body', allowFuture: false },
      { name: 'map', allowFuture: false },
      { name: 'speakers', allowFuture: false },
      { name: 'transcripts', allowFuture: false },
    ];
    for (const { name, allowFuture } of views) {
      windowObj.solShellData.apps.push({
        id: name,
        name,
        date_nav: { allow_future: allowFuture, unit: 'item' },
      });
      const { prev, next, trigger } = await mountControl(name, '20260928');
      next.focus();
      context.window.DateNav.setDay('20260929');
      if (allowFuture) {
        assert.ok(next.disabled === false, `${name}: future days keep the next arrow on`);
        assert.ok(documentObj.activeElement === next, `${name}: the next arrow keeps focus, not ${focusName()}`);
      } else {
        assert.ok(next.disabled === true, `${name}: a step onto the last day turns the next arrow off`);
        assert.ok(documentObj.activeElement === trigger, `${name}: after a step onto the last day focus is on the date button, not ${focusName()}`);
      }
      context.window.DateNav.setDay('20260802');
      prev.focus();
      context.window.DateNav.setDay('20260801');
      assert.ok(prev.disabled === true, `${name}: a step onto the first day turns the previous arrow off`);
      assert.ok(documentObj.activeElement === trigger, `${name}: after a step onto the first day focus is on the date button, not ${focusName()}`);
      context.window.DateNav.setDay('20260915');
      next.focus();
      context.window.DateNav.setDay('20260916');
      assert.ok(documentObj.activeElement === next, `${name}: an arrow that stays on keeps focus, not ${focusName()}`);
    }

    // A photo-only day can lie beyond recording coverage.
    const reads = [];
    windowObj.solShellData.apps.push({ name: 'memories', date_nav: { allow_future: false, unit: 'item' } });
    const recordingCounts = windowObj.apiJson;
    windowObj.apiJson = async url => { reads.push(url); return recordingCounts(url); };
    const memories = await mountControl('memories', '20260929');
    assert.strictEqual(memories.next.disabled, false);
    memories.trigger.click();
    await new Promise(resolve => setTimeout(resolve, 50));
    const photoDay = documentObj.querySelectorAll('[data-date-nav-cell="day"]').find(c => c.dataset.value === '20260930');
    assert.strictEqual(photoDay.disabled, false);
    assert.ok(reads.includes('/app/transcripts/api/index'));
    assert.ok(reads.includes('/app/transcripts/api/stats/202609'));
    photoDay.click();
    assert.ok(locationObj.href.startsWith('/app/memories/20260930'));
    windowObj.apiJson = recordingCounts;

    // A record dated after today reaches past it, and the arrows and calendar
    // still end today (20260930 here).
    windowObj.apiJson = async (url) => {
      if (url.includes('api/index')) {
        return { coverage: { start: '20260801', end: '20271219' }, months: { 202608: 1, 202609: 2, 202712: 1 } };
      }
      return url.includes('api/stats/202609') ? { 20260929: 1, 20260930: 1 } : {};
    };
    const ahead = await mountControl('transcripts', '20260929');
    assert.strictEqual(ahead.next.disabled, false, 'yesterday can step to today');
    context.window.DateNav.setDay('20260930');
    assert.strictEqual(ahead.next.disabled, true, 'today is the last day');
    ahead.trigger.click();
    await new Promise((resolve) => setTimeout(resolve, 50));
    const todayCell = documentObj.querySelectorAll('[data-date-nav-cell="day"]').find((c) => c.dataset.value === '20260930');
    assert.strictEqual(todayCell.disabled, false);
    assert.strictEqual(documentObj.querySelector('[data-date-nav-panel-next]').disabled, true, 'the calendar ends this month');
    documentObj.querySelector('[data-date-nav-trigger]').click();
    windowObj.apiJson = recordingCounts;

    // The calendar's month arrows: a move onto the first month hands focus to
    // the title between them.
    await mountControl('transcripts', '20260928');
    documentObj.querySelector('[data-date-nav-trigger]').click();
    await new Promise((resolve) => setTimeout(resolve, 50));
    const panelPrev = documentObj.querySelector('[data-date-nav-panel-prev]');
    const title = documentObj.querySelector('[data-date-nav-title]');
    assert.ok(panelPrev && title, 'the calendar has its month arrows and title');
    [panelPrev, title].forEach(dropsFocusWhenOff);
    assert.ok(panelPrev.disabled === false, 'the calendar can move back a month');
    panelPrev.focus();
    panelPrev.click();
    assert.ok(panelPrev.disabled === true, 'a move onto the first month turns the previous month arrow off');
    assert.ok(documentObj.activeElement === title, `after a move onto the first month focus is on the title, not ${focusName()}`);
    documentObj.querySelector('[data-date-nav-trigger]').click();
    windowObj.apiJson = savedApiJson;
    documentObj.activeElement = body;
  }

  // By ear: the calendar opens on the day the page shows, that day says it is
  // selected, and a day that changes in place is announced.
  {
    const { render } = context.window.JournalI18n;
    const { dateLabel } = context.window.DateNav;
    const baseFocus = MockElement.prototype.focus;
    MockElement.prototype.focus = function () { documentObj.activeElement = this; };
    const region = documentObj.createElement('div');
    region.setAttribute('id', 'view-announcer');
    body.appendChild(region);
    documentObj.getElementById = (id) => (id === 'view-announcer' ? region : null);
    const savedApiJson = windowObj.apiJson;
    windowObj.apiJson = async (url) => {
      if (url.includes('api/index')) return { coverage: { start: '20260801', end: '20260929' }, months: { 202608: 1, 202609: 2 } };
      return url.includes('api/stats/202609') ? { 20260915: 1, 20260929: 1 } : {};
    };
    const settle = () => new Promise((resolve) => setTimeout(resolve, 80));
    const one = (selector) => documentObj.querySelector(selector);
    const day = (value) => documentObj.querySelectorAll('[data-date-nav-cell="day"]').find((c) => c.dataset.value === value);
    locationObj.pathname = '/app/memories/20260915';
    locationObj.href = '';
    documentObj.dispatchEvent({ type: 'workspace:mounted', detail: { appName: 'memories' } });
    await settle();
    const trigger = one('[data-date-nav-trigger]');
    const popover = one('[data-date-nav-popover]');
    const title = one('[data-date-nav-title]');
    trigger.focus();
    trigger.click();
    await settle();

    const shown = day('20260915');
    assert.ok(documentObj.activeElement === shown, 'a month not yet read: the chosen day takes focus once it is drawn');
    assert.strictEqual(shown.parentNode.getAttribute('role'), 'gridcell');
    assert.strictEqual(shown.parentNode.getAttribute('aria-selected'), 'true');
    assert.strictEqual(shown.getAttribute('role'), null, 'the button keeps its own role');
    assert.strictEqual(documentObj.querySelectorAll('[aria-selected="true"]').length, 1, 'no other cell says anything about selection');
    const holds = render('journal.window.view.memories.date.holds');
    const named = (spoken) => render('journal.window.shared.date.nav.cell.date.and.count', [['day_label', spoken], ['quantity_label', holds]]);
    assert.strictEqual(shown.getAttribute('aria-label'),
      named(render('journal.window.shared.date.nav.cell.selected', [['day_label', dateLabel('20260915')]])));
    assert.strictEqual(day('20260929').getAttribute('aria-label'), named(dateLabel('20260929')), 'every day says its whole date');
    assert.strictEqual(popover.getAttribute('aria-label'), title.textContent, 'the calendar is named by its month');

    // The day already on the page: nothing to load, so the calendar closes.
    shown.click();
    assert.strictEqual(locationObj.href, '', 'picking the day on the page loads nothing');
    assert.strictEqual(trigger.getAttribute('aria-expanded'), 'false');
    assert.ok(documentObj.activeElement === trigger, 'focus is back on the date button');

    // With a detail open on that day, the pick still goes to the day alone.
    locationObj.hash = '#work/detail';
    trigger.click();
    await settle();
    day('20260915').click();
    assert.strictEqual(locationObj.href, '/app/memories/20260915', 'an open detail is cleared as before');
    delete locationObj.hash;
    locationObj.href = '';
    trigger.click();

    // Another day, taken in place by the view.
    trigger.click();
    await settle();
    day('20260929').focus();
    region.textContent = '';
    context.window.DateNav.setDay('20260929');
    await settle();
    assert.strictEqual(trigger.getAttribute('aria-expanded'), 'false');
    assert.ok(documentObj.activeElement === trigger, 'focus does not fall off the closed calendar');
    assert.strictEqual(region.textContent, dateLabel('20260929'), 'the new day is announced');
    region.textContent = '';
    context.window.DateNav.setDay('20260929');
    await settle();
    assert.strictEqual(region.textContent, '', 'the same day again says nothing');

    // Picking a month redraws the cells and keeps the calendar open on it.
    trigger.click();
    await settle();
    one('[data-date-nav-title]').click();
    documentObj.querySelectorAll('[data-date-nav-cell="month"]').find((c) => c.dataset.value === '202608').click();
    await settle();
    assert.strictEqual(trigger.getAttribute('aria-expanded'), 'true', 'a month pick does not close the calendar');
    assert.ok(day('20260801'), 'the month picked is shown');
    // Browsing to a month chooses nothing: only the page's month says selected.
    one('[data-date-nav-title]').click();
    const month = (value) => documentObj.querySelectorAll('[data-date-nav-cell="month"]').find((c) => c.dataset.value === value);
    assert.strictEqual(month('202608').parentNode.getAttribute('aria-selected'), null);
    assert.strictEqual(month('202609').parentNode.getAttribute('aria-selected'), 'true');
    trigger.click();

    // The month arrows keep focus, so the month they reach is said.
    trigger.click();
    await settle();
    const back = one('[data-date-nav-panel-prev]');
    back.focus();
    back.click();
    await settle();
    assert.ok(documentObj.activeElement === back, 'focus stays on the month arrow');
    assert.strictEqual(region.textContent, title.textContent, 'the month it reached is said');
    assert.strictEqual(popover.getAttribute('aria-label'), title.textContent);
    trigger.click();

    MockElement.prototype.focus = baseFocus;
    documentObj.getElementById = () => null;
    body.removeChild(region);
    windowObj.apiJson = savedApiJson;
    documentObj.activeElement = body;
  }

  // The scoped control with a date field: arrow, day, arrow, up to today.
  {
    const host = new MockElement('div', documentObj);
    body.appendChild(host);
    const picked = [];
    const nav = context.window.DateNav.mountScoped({
      host, initialDay: '20260930', fieldLabel: 'which day', onSelect: (day) => picked.push(day),
    });
    const [prev, next, field, face, words] = ['prev', 'next', 'field', 'face', 'label']
      .map((name) => host.querySelector(`[data-date-nav-${name}]`));
    const today = context.window.JournalClock.today();
    const dashed = (day) => `${day.slice(0, 4)}-${day.slice(4, 6)}-${day.slice(6)}`;
    const choose = (value) => {
      field.value = value;
      field.dispatchEvent({ type: 'change' });
    };
    assert.strictEqual(field.getAttribute('aria-label'), 'which day');
    assert.strictEqual(field.max, dashed(today), 'the field stops at today');
    choose('2026-08-04');
    assert.strictEqual(field.value, '2026-08-04');
    assert.strictEqual(words.textContent, context.window.DateNav.controlLabel('20260804'), 'the day in words follows');
    prev.click();
    next.click();
    assert.deepStrictEqual(picked, ['20260804', '20260803', '20260804']);
    // Every digit of a typed year makes a date; the ones on the way don't count.
    ['0002-08-04', '0202-08-04', '', '2099-01-01'].forEach(choose);
    assert.strictEqual(picked.length, 3, 'a half-typed year, an empty field and a day to come pick nothing');
    field.dispatchEvent({ type: 'keydown', key: '2' });
    assert.ok(face.classList.contains('date-nav-content__trigger--typing'), 'typing shows the field');
    field.dispatchEvent({ type: 'blur' });
    assert.ok(!face.classList.contains('date-nav-content__trigger--typing'));
    assert.strictEqual(field.value, '2026-08-04', 'leaving puts the day back');
    let focused = null;
    [prev, next, field].forEach((node) => { node.focus = () => { focused = node; }; });
    documentObj.activeElement = next;
    nav.setDay(today);
    assert.ok(next.disabled === true, 'nothing after today');
    assert.ok(focused === field, 'the arrow that turned off hands its focus to the day');
    documentObj.activeElement = body;
    nav.unmount();
    body.removeChild(host);
  }

  // 6. DayGrid.mount
  context.window.JournalClock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo', week_start: 0 });
  const gridHost = new MockElement('div', documentObj);
  body.appendChild(gridHost);

  context.window.DayGrid.mount(gridHost, {
    data: {
      coverage: { start: '20260901', end: '20261031' },
      days: { '20261001': 5 },
    },
    appPath: '/app/records',
  });

  const todayGridCell = gridHost.querySelector('.daygrid-cell--today');
  assert.ok(todayGridCell, 'daygrid today cell exists');
  assert.strictEqual(
    todayGridCell.getAttribute('data-daygrid-date'),
    '20261001',
    'daygrid today cell is 20261001'
  );

  {
    // Arrow keys stay in the column at its first and last day.
    JournalClock.seed({ tz: 'Asia/Tokyo', week_start: 1 });
    const coverage = { start: '20261227', end: '20270105' };
    const days = { 20261227: 1, 20261228: 1, 20261229: 1, 20270102: 1, 20270103: 1, 20270104: 1 };
    for (const [today, key, other] of [['20261228', 'ArrowUp', 'ArrowDown'], ['20270103', 'ArrowDown', 'ArrowUp']]) {
      windowObj.DayGrid.mount(gridHost, { data: { coverage, days }, today, mode: 'select' });
      const grid = gridHost.querySelector('.daygrid');
      const cell = grid.querySelector('.daygrid-cell--today');
      const press = key => grid.dispatchEvent({ type: 'keydown', key, target: cell, preventDefault() {} });
      assert.strictEqual(grid.querySelectorAll('.daygrid-weekday-label')[1].textContent, JournalI18n.render('journal.window.date.weekdays.short.tue'));
      press(key);
      assert.strictEqual(cell.tabIndex, 0);
      press(other);
      assert.strictEqual(cell.tabIndex, -1);
    }
    windowObj.DayGrid.mount(gridHost, { data: { coverage, days }, today: '20270102', mode: 'select', granularity: 'week' });
    assert.deepStrictEqual(gridHost.querySelectorAll('[data-daygrid-date]').map(c => c.dataset.daygridDate).sort(), ['20261228', '20270104']);
    assert.strictEqual(gridHost.querySelector('.daygrid-cell--today').dataset.daygridDate, '20261228');
    JournalClock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo', week_start: 0 });
  }

  // Drawn again, a calendar shows the days that were chosen before.
  const chosenDays = { data: { coverage: { start: '20260901', end: '20261031' }, days: { 20260915: 3 } }, mode: 'select', range: { from: '20260914', to: '20260916' } };
  const classOf = (day) => gridHost.querySelector(`[data-daygrid-date="${day}"]`).className;
  context.window.DayGrid.mount(gridHost, chosenDays);
  assert.match(classOf('20260914'), /range-endpoint/);
  assert.match(classOf('20260915'), /range-inner/);
  assert.match(classOf('20260917'), /range-outside/);
  context.window.DayGrid.mount(gridHost, { ...chosenDays, range: null });
  assert.doesNotMatch(classOf('20260915'), /range-/);

  {
    // A press on a day captures the pointer, so a browser sends the rest of it, the click
    // included, to the grid. It also sends the grid the click of a press that started on
    // one of its other parts and ended on a day.
    const chosen = [];
    context.window.DayGrid.mount(gridHost, { ...chosenDays, range: null, onRange: ({ from, to }) => chosen.push(`${from}-${to}`) });
    const grid = gridHost.querySelector('.daygrid');
    const cellFor = (day) => gridHost.querySelector(`[data-daygrid-date="${day}"]`);
    const press = (down, up) => {
      let captured = null;
      grid.setPointerCapture = () => { captured = grid; };
      documentObj.elementFromPoint = () => up;
      const send = (type, target) => grid.dispatchEvent({ type, target, button: 0, detail: 1, preventDefault() {} });
      send('pointerdown', down);
      send('pointerup', captured || up);
      send('click', captured || (down === up ? up : grid));
    };
    const [first, middle, last] = ['20260914', '20260915', '20260916'].map(cellFor);
    const earlier = gridHost.querySelector('.daygrid-scroll-earlier');
    press(earlier, middle);
    assert.doesNotMatch(classOf('20260915'), /range-/, 'a press that starts off the days starts no choice');
    press(middle, middle);
    assert.match(classOf('20260915'), /range-endpoint/, 'a click starts a choice');
    press(earlier, last);
    assert.deepStrictEqual(chosen, [], 'nor does it finish one');
    press(middle, middle);
    assert.deepStrictEqual(chosen, ['20260915-20260915'], 'a second click finishes it');
    press(first, last);
    assert.strictEqual(chosen[1], '20260914-20260916', 'a drag chooses its days');
    assert.match(classOf('20260915'), /range-inner/, 'and its click starts nothing');
    delete documentObj.elementFromPoint;
  }

  // On a return to Year, WebKit can give the grid its scrolling style a frame late.
  const schedule = context.requestAnimationFrame;
  for (const interrupt of ['none', 'wheel', 'scroll', 'remount', 'styled']) {
    const frames = [];
    context.requestAnimationFrame = (fn) => frames.push(fn);
    let overflowX = interrupt === 'styled' ? 'auto' : 'visible';
    windowObj.getComputedStyle = () => ({ overflowX });
    context.window.DayGrid.mount(gridHost, {
      data: { coverage: { start: '20260901', end: '20261031' }, days: { 20260915: 3, 20261001: 5 } },
      appPath: '/app/map',
      viewed: '20260915',
    });
    const strip = gridHost.querySelector('.daygrid-scroller');
    const saved = gridHost.querySelector('[data-daygrid-date="20260915"]');
    Object.assign(strip, { clientWidth: 300, scrollWidth: 900 });
    Object.assign(saved, { offsetLeft: 440, clientWidth: 20 });
    let left = 0;
    Object.defineProperty(strip, 'scrollLeft', {
      get: () => left,
      set: (value) => { if (overflowX === 'auto') left = value; },
    });
    frames.shift()();
    assert.strictEqual(left, interrupt === 'styled' ? 300 : 0);
    overflowX = 'auto';
    if (interrupt === 'wheel') strip.dispatchEvent({ type: 'wheel' });
    if (interrupt === 'scroll') strip.scrollLeft = 90;
    if (interrupt === 'remount') context.window.DayGrid.mount(gridHost, { mode: 'select' });
    frames.splice(0).forEach((fn) => fn());
    const expected = { none: 300, styled: 300, wheel: 0, scroll: 90, remount: 0 };
    assert.strictEqual(left, expected[interrupt], `saved column after layout: ${interrupt}`);
  }
  context.requestAnimationFrame = schedule;
  delete windowObj.getComputedStyle;

  // Narrowing keeps the day the grid opened on. Against the newest end it sits
  // off-centre, so the scroll the grid makes itself mustn't move the anchor to
  // whatever is mid-view. A scroll the owner makes does move it.
  {
    const frames = [];
    context.requestAnimationFrame = (fn) => frames.push(fn);
    context.window.DayGrid.mount(gridHost, {
      data: { coverage: { start: '20260101', end: '20261231' }, days: { 20260601: 1 } },
      appPath: '/app/records',
      today: '20261231',
    });
    const root = gridHost.querySelector('.daygrid');
    const strip = gridHost.querySelector('.daygrid-scroller');
    const body = gridHost.querySelector('.daygrid-body');
    let left = 0;
    let width = 900;
    // 53 week columns, 20px apart, in a body 1060px wide. scrollWidth overstates
    // it, as a reserved scrollbar gutter does, so a set position can land short.
    const column = (day) => Math.floor((Date.parse(`${day.slice(0, 4)}-${day.slice(4, 6)}-${day.slice(6)}T00:00Z`) - Date.parse('2025-12-28T00:00Z')) / 604800000);
    Object.defineProperty(strip, 'clientWidth', { get: () => width });
    Object.defineProperty(strip, 'scrollWidth', { get: () => 1075 });
    Object.defineProperty(body, 'offsetWidth', { get: () => 1060 });
    Object.defineProperty(strip, 'scrollLeft', { get: () => left, set: (value) => { left = Math.max(0, Math.min(value, 1060 - width)); } });
    strip.scrollTop = 0;
    strip.clientHeight = 100;
    strip.scrollHeight = 300;
    strip.getBoundingClientRect = () => ({ left: 0, width });
    gridHost.querySelectorAll('[data-daygrid-date]').forEach((cell) => {
      const x = column(cell.getAttribute('data-daygrid-date')) * 20;
      Object.assign(cell, { offsetLeft: x, clientWidth: 16 });
      cell.getBoundingClientRect = () => ({ left: x - left, width: 16 });
    });
    const inView = (day) => column(day) * 20 >= left && column(day) * 20 + 16 <= left + width;
    const viewed = () => context.window.DayGrid.viewed(gridHost);
    const scrolled = () => strip.dispatchEvent({ type: 'scroll' });
    const resizeTo = (next) => {
      width = next;
      left = Math.min(left, Math.max(0, 1060 - width));
      documentObj.dispatchEvent({ type: 'resize' });
      scrolled();
    };
    const byHand = (to) => {
      left = to;
      scrolled();
      return column(viewed());
    };

    frames.shift()();
    scrolled();
    assert.strictEqual(viewed(), '20261231', 'our own scroll keeps the day');
    resizeTo(300);
    assert.ok(inView('20261231'), `narrowed: the day is in view at ${left}`);
    resizeTo(900);
    resizeTo(300);
    assert.ok(inView('20261231'), `narrowed again after widening: the day is in view at ${left}`);
    resizeTo(1100);
    resizeTo(1052);
    assert.ok(inView('20261231'), `a few pixels short of fitting, the day is still shown: ${left}`);
    resizeTo(300);

    assert.strictEqual(byHand(200), 17, 'a hand scroll moves the anchor to mid-view');
    assert.strictEqual(byHand(760), 45, 'and so does coming back to where the grid had put it');
    assert.strictEqual(byHand(0), 7, 'and so does reaching the oldest end');
    const browsed = viewed();
    resizeTo(400);
    assert.ok(inView(browsed), 'widening or narrowing keeps the day browsed to');

    assert.strictEqual(root.classList.contains('daygrid--more-above'), false);
    strip.scrollTop = 40;
    scrolled();
    assert.ok(root.classList.contains('daygrid--more-above'), 'the edge cues follow a scroll that keeps the column');
  }
  context.requestAnimationFrame = schedule;

  // One very busy day: a rank scale still tells ordinary days apart, gives
  // equal counts one shade, and uses the legend's own steps.
  const heatOf = (scale) => {
    context.window.DayGrid.mount(gridHost, {
      data: {
        coverage: { start: '20260901', end: '20260930' },
        days: { 20260901: 40, 20260902: 60, 20260903: 60, 20260904: 90, 20260905: 95, 20260906: 100, 20260907: 110, 20260908: 1800 },
      },
      appPath: '/app/records',
      scale,
    });
    return ['01', '02', '03', '04', '08'].map((day) => {
      const cell = gridHost.querySelectorAll('.daygrid-cell--data').find((c) => c.getAttribute('data-daygrid-date') === `202609${day}`);
      return Number(cell.style.getPropertyValue('--daygrid-heat'));
    });
  };
  const ranked = heatOf('rank');
  assert.strictEqual(ranked[1], ranked[2], 'equal counts share a shade');
  assert.ok(ranked[0] < ranked[1] && ranked[1] <= ranked[3] && ranked[3] < ranked[4], `ranked shades step up: ${ranked}`);
  const counted = heatOf(undefined);
  assert.ok(counted[3] - counted[0] < 0.15, 'the count scale is unchanged for every other grid');

  // 7. Date nav keep-search, generation-tracked refresh, and defaultPrevented keydown guard
  windowObj.solShellData.apps.push({
    id: 'searchapp',
    name: 'searchapp',
    date_nav: { allow_future: true, unit: 'item' },
  });
  locationObj.pathname = '/app/searchapp/20261001';
  locationObj.search = '?facet=work';
  locationObj.href = '/app/searchapp/20261001?facet=work';

  navHost.setAttribute('data-date-nav-keep-search', '');

  const requestedUrls = [];
  windowObj.apiJson = async (url) => {
    requestedUrls.push(url);
    if (url.includes('api/index')) {
      return {
        coverage: { start: '20261001', end: '20261031' },
        months: { '202610': 3 },
      };
    }
    if (url.includes('api/stats')) {
      return { '20261001': 3 };
    }
    return {};
  };

  documentObj.dispatchEvent({
    type: 'workspace:mounted',
    detail: { appName: 'searchapp' },
  });
  await new Promise((resolve) => setTimeout(resolve, 50));

  assert.strictEqual(typeof navHost.refresh, 'function', 'host.refresh is attached when data-date-nav-keep-search is present');
  assert.ok(requestedUrls.some((u) => u.includes('api/index?facet=work')), 'index fetch includes location.search');

  // navigateTo preserves location.search
  const todayBtnSearch = documentObj.querySelector('[data-date-nav-today]');
  todayBtnSearch.click();
  assert.ok(locationObj.href.endsWith('20261001?facet=work'), `href preserves search: ${locationObj.href}`);

  // A picked date drops where the owner was in the day, when the view names it.
  // The arrows keep it.
  navHost.setAttribute('data-date-nav-window', 'view from');
  locationObj.search = '?view=list&from=540&source=room';
  todayBtnSearch.click();
  assert.ok(locationObj.href.endsWith('20261001?source=room'), locationObj.href);
  documentObj.dispatchEvent({ type: 'keydown', key: 'ArrowRight', target: navHost, preventDefault: () => {} });
  assert.ok(locationObj.href.endsWith('20261002?view=list&from=540&source=room'), locationObj.href);
  navHost.removeAttribute('data-date-nav-window');
  locationObj.search = '?facet=work';
  todayBtnSearch.click();

  // Test defaultPrevented guard on keydown
  const prevHref = locationObj.href;
  documentObj.dispatchEvent({
    type: 'keydown',
    key: 'ArrowLeft',
    defaultPrevented: true,
    target: navHost,
    preventDefault: () => {},
  });
  assert.strictEqual(locationObj.href, prevHref, 'keydown with defaultPrevented does not navigate');

  // Test refresh() increments generation and refetches both index and shown month with search while panel closed
  requestedUrls.length = 0;
  await navHost.refresh();
  assert.ok(requestedUrls.some((u) => u.includes('api/index?facet=work')), 'refresh triggers index refetch with search');
  assert.ok(requestedUrls.some((u) => u.includes('api/stats/202610?facet=work')), 'refresh triggers stats refetch for shown month with search while panel closed');

  // Refresh while in-flight issues a second fetch; second response renders, earlier discarded
  let resolveFirstIndex, resolveSecondIndex;
  const firstIndexPromise = new Promise((res) => { resolveFirstIndex = res; });
  const secondIndexPromise = new Promise((res) => { resolveSecondIndex = res; });
  let indexCalls = 0;
  windowObj.apiJson = async (url) => {
    if (url.includes('api/index')) {
      indexCalls += 1;
      if (indexCalls === 1) {
        await firstIndexPromise;
        return {
          coverage: { start: '20261001', end: '20261031' },
          months: { '202610': 1 },
        };
      } else {
        await secondIndexPromise;
        return {
          coverage: { start: '20261001', end: '20261031' },
          months: { '202610': 99 },
        };
      }
    }
    if (url.includes('api/stats')) {
      return { '20261001': indexCalls === 1 ? 1 : 99 };
    }
    return {};
  };

  const refresh1 = navHost.refresh();
  const refresh2 = navHost.refresh();
  resolveSecondIndex();
  await refresh2;
  resolveFirstIndex();
  await refresh1;

  const triggerForCheck = documentObj.querySelector('[data-date-nav-trigger]');
  triggerForCheck.click();
  await new Promise((resolve) => setTimeout(resolve, 50));
  const cellOct1 = documentObj.querySelector('[data-date-nav-cell="day"][data-value="20261001"]');
  assert.ok(cellOct1, 'October 1 cell exists');
  assert.ok(cellOct1.getAttribute('aria-label').includes('99'), 'second response rendered, earlier response discarded');
  triggerForCheck.click(); // close panel

  // Stale fetch that fails after current generation succeeded shows no warning
  let rejectStaleIndex;
  const staleIndexPromise = new Promise((_, rej) => { rejectStaleIndex = rej; });
  indexCalls = 0;
  windowObj.apiJson = async (url) => {
    if (url.includes('api/index')) {
      indexCalls += 1;
      if (indexCalls === 1) {
        await staleIndexPromise;
      }
      return {
        coverage: { start: '20261001', end: '20261031' },
        months: { '202610': 3 },
      };
    }
    return { '20261001': 3 };
  };
  const refreshStale = navHost.refresh();
  const refreshCurrent = navHost.refresh();
  await refreshCurrent;
  try {
    rejectStaleIndex(new Error('stale network error'));
    await refreshStale;
  } catch (_) {}
  const warningNode = documentObj.querySelector('[data-date-nav-warning]');
  assert.strictEqual(warningNode.hidden, true, 'stale fetch failure shows no warning');

  // Host without the attribute still drops location.search on day change
  navHost.removeAttribute('data-date-nav-keep-search');
  todayBtnSearch.click();
  assert.ok(locationObj.href.endsWith('20261001'), 'without keep-search attribute, day change drops search');
  assert.strictEqual(locationObj.href.includes('?'), false, 'no query string in href');

  // Unprevented ArrowRight steps the day (the fixture's coverage starts on this day)
  const hrefBeforeStep = locationObj.href;
  documentObj.dispatchEvent({
    type: 'keydown',
    key: 'ArrowRight',
    defaultPrevented: false,
    target: navHost,
    preventDefault: () => {},
  });
  assert.notStrictEqual(locationObj.href, hrefBeforeStep, 'unprevented ArrowRight steps the day');

  // An index that reports freshness: bounded re-reads, change envelopes, reconnects.
  const timers = [];
  windowObj.setTimeout = (fn, ms) => {
    const timer = { fn, ms, live: true };
    timers.push(timer);
    return timer;
  };
  windowObj.clearTimeout = (timer) => {
    if (timer) timer.live = false;
  };
  const liveTimers = () => timers.filter((timer) => timer.live);
  const fireTimers = async () => {
    liveTimers().forEach((timer) => {
      timer.live = false;
      timer.fn();
    });
    await new Promise((resolve) => setTimeout(resolve, 10));
  };
  const appListeners = { change: new Set(), connection: new Set() };
  windowObj.appEvents = {
    listen: (tract, fn) => {
      appListeners[tract].add(fn);
      return () => appListeners[tract].delete(fn);
    },
    onConnectionState: (fn) => {
      appListeners.connection.add(fn);
      fn({ connected: true, state: 'connected' });
      return () => appListeners.connection.delete(fn);
    },
  };
  const sendChange = (msg) => appListeners.change.forEach((fn) => fn(msg));
  let indexReads = 0;
  let nextIndex = null;
  windowObj.apiJson = async (url) => {
    if (url.includes('api/index')) {
      indexReads += 1;
      return nextIndex;
    }
    return { '20261001': 1 };
  };
  const mountFreshness = async (index) => {
    nextIndex = index;
    indexReads = 0;
    documentObj.dispatchEvent({ type: 'workspace:mounted', detail: { appName: 'records' } });
    await new Promise((resolve) => setTimeout(resolve, 20));
  };
  const coverage = { start: '20261001', end: '20261031' };
  const noteNode = () => documentObj.querySelector('[data-date-nav-freshness]');

  // No freshness field: one read, and nothing reacts to a change or a reconnect.
  await mountFreshness({ coverage, months: { '202610': 1 } });
  assert.strictEqual(indexReads, 1, 'an index without freshness is read once');
  assert.strictEqual(liveTimers().length, 0, 'an index without freshness schedules nothing');
  sendChange({ tract: 'change', event: 'changed', kind: 'day', key: '20261001' });
  appListeners.connection.forEach((fn) => fn({ connected: true }));
  assert.strictEqual(liveTimers().length, 0, 'a view whose index has no freshness ignores change and reconnect');
  assert.strictEqual(noteNode().hidden, true, 'an index without freshness shows no note');

  // Behind: labelled, re-read on a timer until complete, then quiet.
  await mountFreshness({
    coverage,
    months: { '202610': 1 },
    freshness: { complete: false, behind: 3, failed: 0, oldest: '2026-11-05T09:00:00Z' },
  });
  assert.strictEqual(noteNode().hidden, false, 'a behind index shows a note');
  assert.strictEqual(liveTimers().length, 1, 'a behind index schedules one re-read');
  nextIndex = { coverage, months: { '202610': 7 }, freshness: { complete: true } };
  await fireTimers();
  assert.strictEqual(indexReads, 2, 'the timer re-reads the index');
  assert.strictEqual(noteNode().hidden, true, 'a complete answer clears the note');
  assert.strictEqual(liveTimers().length, 0, 'a complete answer stops the re-reads');

  // Behind forever: the re-reads end.
  nextIndex = { coverage, months: { '202610': 1 }, freshness: { complete: false, behind: 1, failed: 0, oldest: 'x' } };
  await mountFreshness(nextIndex);
  let rounds = 0;
  while (liveTimers().length > 0 && rounds < 50) {
    rounds += 1;
    await fireTimers();
  }
  assert.ok(rounds > 0 && rounds < 50, 'a stuck index stops being re-read');
  assert.strictEqual(noteNode().hidden, false, 'a stuck index keeps its note');

  // Failed days only: labelled, with no timer, because the server's own retry announces itself.
  await mountFreshness({ coverage, months: {}, freshness: { complete: false, behind: 0, failed: 2, oldest: 'x' } });
  assert.strictEqual(noteNode().hidden, false, 'failed days show a note');
  assert.strictEqual(liveTimers().length, 0, 'failed days alone schedule no re-read');

  // Not complete with nothing counted (the journal couldn't be read): labelled and retried.
  await mountFreshness({ coverage: null, months: {}, freshness: { complete: false, behind: 0, failed: 0, oldest: 'x' } });
  assert.strictEqual(noteNode().hidden, false, 'an unreadable journal shows a note');
  assert.strictEqual(liveTimers().length, 1, 'an unreadable journal schedules a re-read');
  nextIndex = { coverage, months: { '202610': 1 }, freshness: { complete: true } };
  await fireTimers();
  assert.strictEqual(noteNode().hidden, true, 'a readable journal clears the note');
  assert.strictEqual(liveTimers().length, 0, 'a readable journal stops the re-reads');

  // A burst of envelopes settles into one read; other kinds and keys don't count.
  await mountFreshness({ coverage, months: { '202610': 1 }, freshness: { complete: true } });
  sendChange({ tract: 'change', event: 'changed', kind: 'entity', key: 'x' });
  sendChange({ tract: 'change', event: 'changed', kind: 'system', key: 'other' });
  assert.strictEqual(liveTimers().length, 0, 'an unknown kind or system key is ignored');
  sendChange({ tract: 'change', event: 'changed', kind: 'day', key: '20261001' });
  sendChange({ tract: 'change', event: 'changed', kind: 'day', key: '20261002' });
  sendChange({ tract: 'change', event: 'changed', kind: 'system', key: 'calendar' });
  assert.strictEqual(liveTimers().length, 1, 'a burst of envelopes holds one pending read');
  await fireTimers();
  assert.strictEqual(indexReads, 2, 'a burst of envelopes costs one read');
  appListeners.connection.forEach((fn) => fn({ connected: true }));
  await fireTimers();
  assert.strictEqual(indexReads, 3, 'a reconnect re-reads an index with freshness');
  appListeners.connection.forEach((fn) => fn({ connected: false }));
  assert.strictEqual(liveTimers().length, 0, 'a disconnect schedules nothing');

  // Leaving the view stops everything.
  sendChange({ tract: 'change', event: 'changed', kind: 'day', key: '20261001' });
  assert.strictEqual(liveTimers().length, 1, 'a change is pending before unmount');
  documentObj.dispatchEvent({ type: 'workspace:mounted', detail: { appName: null } });
  assert.strictEqual(liveTimers().length, 0, 'unmount cancels pending reads');
  assert.strictEqual(appListeners.change.size, 0, 'unmount removes the change listener');
  assert.strictEqual(appListeners.connection.size, 0, 'unmount removes the connection listener');
}

run()
  .then(() => {
    console.log(`NAV CASES: ${passedCases} passed`);
  })
  .catch((err) => {
    console.error(err);
    process.exit(1);
  });
