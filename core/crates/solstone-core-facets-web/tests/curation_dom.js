// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { loadMoves } = require('../../solstone-core-convey-shell/tests/moves_dom.js');

const manifestDir = process.argv[2];
assert.ok(manifestDir, 'manifest directory argument is required');
const statePath = process.argv[3];
const summaryPath = process.argv[4];
assert.ok(statePath, 'state path argument is required');
assert.ok(summaryPath, 'summary path argument is required');

const dateFormatSource = fs.readFileSync(
  path.resolve(manifestDir, '../solstone-core-convey-shell/assets/static/date_format.js'),
  'utf8'
);
const drawerSource = fs.readFileSync(
  path.resolve(manifestDir, '../solstone-core-convey-shell/assets/static/drawer.js'),
  'utf8'
);
const curationEvidenceSource = fs.readFileSync(
  path.join(manifestDir, 'assets/curation/curation_evidence.js'),
  'utf8'
);

const agentSuggestionsSource = fs.readFileSync(path.join(manifestDir, 'assets/curation/agent_suggestions.js'), 'utf8');
const shellSources = ['api.js', 'store.js', 'continuity.js', 'views.js', 'places.js', 'writes.js', 'router.js', 'glance.js'].map((name) => new vm.Script(
  fs.readFileSync(path.resolve(manifestDir, '../solstone-core-convey-shell/assets/static', name), 'utf8'),
  { filename: name }
));

const workspaceHtml = fs.readFileSync(path.join(manifestDir, 'assets/curation/workspace.html'), 'utf8');
const workspaceScript = workspaceHtml.slice(
  workspaceHtml.lastIndexOf('<script>') + '<script>'.length,
  workspaceHtml.lastIndexOf('</script>')
);
const corpus = JSON.parse(fs.readFileSync(
  path.resolve(manifestDir, '../../fixtures/convey_facets_corpus.json'),
  'utf8'
));
const populatedState = corpus.phases.populated.find(
  (record) => record.path === '/app/curation/api/state' && record.status === 200
).json;

function escapeForTest(value) {
  return String(value ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function dataKey(attribute) {
  return attribute.slice(5).replace(/-([a-z])/g, (_, character) => character.toUpperCase());
}

function decodeEntities(value) {
  return value.replace(/&(amp|lt|gt|quot|#39);/g, (_, entity) => ({ amp: '&', lt: '<', gt: '>', quot: '"', '#39': "'" })[entity]);
}

function parseAttributes(source, element) {
  const pattern = /([^\s=]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g;
  let match;
  while ((match = pattern.exec(source))) {
    element.setAttribute(match[1], decodeEntities(match[2] ?? match[3] ?? match[4] ?? ''));
  }
}

function parseHtml(html, root) {
  const stack = [root];
  const tags = /<\/?[^>]+>/g;
  const voidTags = new Set(['BR', 'HR', 'IMG', 'INPUT', 'SOURCE']);
  let previous = 0;
  let match;
  const text = (element, value) => {
    const trimmed = value.replace(/\s+/g, ' ').trim();
    const decoded = decodeEntities(trimmed);
    if (trimmed) element.ownText = (element.ownText ? element.ownText + ' ' : '') + decoded;
  };
  while ((match = tags.exec(html))) {
    text(stack[stack.length - 1], html.slice(previous, match.index));
    previous = tags.lastIndex;
    const token = match[0];
    if (token.startsWith('<!')) continue;
    if (token.startsWith('</')) {
      const index = stack.map((element) => element.tagName).lastIndexOf(token.slice(2, -1).trim().toUpperCase());
      if (index > 0) stack.length = index;
      continue;
    }
    const parts = /^<\s*([^\s/>]+)([\s\S]*?)\/?>$/.exec(token);
    if (!parts) continue;
    const child = new Element(parts[1]);
    parseAttributes(parts[2], child);
    stack[stack.length - 1].appendChild(child);
    if (!token.endsWith('/>') && !voidTags.has(child.tagName)) stack.push(child);
  }
  text(stack[stack.length - 1], html.slice(previous));
}

function selectorMatches(element, selector) {
  if (selector.includes(':')) {
    if (selector.includes(':checked') && !element.checked) return false;
    if (selector.includes(':not([disabled])') && element.disabled) return false;
    return selectorMatches(element, selector.replace(':checked', '').replace(':not([disabled])', ''));
  }
  const attributes = [...selector.matchAll(/\[([^\]=^]+)(\^?)(?:=["']?([^\]"']+)["']?)?\]/g)];
  const simple = selector.replace(/\[[^\]]+\]/g, '');
  const tag = simple.match(/^[a-zA-Z][\w-]*/);
  const classes = [...simple.matchAll(/\.([\w-]+)/g)];
  const id = simple.match(/#([\w-]+)/);
  if (id && element.getAttribute('id') !== id[1]) return false;
  if (tag && element.tagName !== tag[0].toUpperCase()) return false;
  if (classes.some((match) => !element.className.split(/\s+/).includes(match[1]))) return false;
  return attributes.every((match) => element.hasAttribute(match[1])
    && (match[3] === undefined || (match[2] ? element.getAttribute(match[1]).startsWith(match[3]) : element.getAttribute(match[1]) === match[3])));
}

function queryAll(root, selector) {
  if (selector.includes(',')) return selector.split(',').flatMap((part) => queryAll(root, part));
  let candidates = [root];
  for (const piece of selector.trim().split(/\s+/).filter((part) => part !== '>')) {
    const next = [];
    // A loop, not a closure: a closure over `next` keeps the matches, and
    // through `parentNode` their tree, while the engine compiles it.
    for (const candidate of candidates) {
      const pending = [candidate];
      while (pending.length) {
        const node = pending.pop();
        if (node !== candidate && selectorMatches(node, piece)) next.push(node);
        const kids = node.children;
        for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
      }
    }
    candidates = next;
  }
  return candidates;
}

// The element the keyboard is on. As in a browser, one that leaves the page
// loses it, also when it is only moved.
const keyboard = { on: null };

class Element {
  constructor(tagName) {
    this.tagName = tagName.toUpperCase();
    this.attributes = {};
    this.children = [];
    this.parentElement = null;
    this.dataset = {};
    this.style = {};
    this.ownText = '';
  }
  // A line for each thing with words on it, or the height it was told to keep.
  get offsetHeight() {
    const lines = (one) => (one.hidden ? 0 : Number(Boolean(one.ownText)) + one.children.reduce((sum, child) => sum + lines(child), 0));
    return Math.max(lines(this) * 20, parseInt(this.style.minHeight, 10) || 0);
  }
  get disabled() { return this.hasAttribute('disabled'); }
  set disabled(value) { if (value) this.setAttribute('disabled', ''); else this.removeAttribute('disabled'); }
  get open() { return this.hasAttribute('open'); }
  set open(value) { if (value) this.setAttribute('open', ''); else this.removeAttribute('open'); }
  // Typed text and picks are the element's own, and no markup of it has them.
  get value() { return this.typed ?? (this.tagName === 'TEXTAREA' ? this.ownText : this.getAttribute('value') || ''); }
  set value(value) { this.typed = String(value); }
  get defaultValue() { return this.tagName === 'TEXTAREA' ? this.ownText : this.getAttribute('value') || ''; }
  get checked() { return this.picked ?? this.hasAttribute('checked'); }
  set checked(value) { this.picked = Boolean(value); }
  setSelectionRange(start, end, direction = 'none') {
    this.selectionStart = start;
    this.selectionEnd = end;
    this.selectionDirection = direction;
  }
  get isConnected() { return this.closest('body') !== null; }
  contains(node) {
    let current = node;
    while (current && current !== this) current = current.parentElement;
    return current === this;
  }
  get classList() { return { contains: (name) => this.className.split(/\s+/).includes(name) }; }
  get firstElementChild() { return this.children[0] || null; }
  get href() { return new URL(this.getAttribute('href'), 'http://journal.test/app/curation/').href; }
  getAttributeNames() { return Object.keys(this.attributes); }
  get outerHTML() {
    const attributes = this.getAttributeNames().map((name) => ` ${name}="${escapeForTest(this.getAttribute(name))}"`).join('');
    const tag = this.tagName.toLowerCase();
    return `<${tag}${attributes}>${escapeForTest(this.ownText)}${this.children.map((child) => child.outerHTML).join('')}</${tag}>`;
  }
  set outerHTML(html) {
    const holder = new Element('div');
    holder.innerHTML = html;
    if (holder.children.length) this.replaceWith(holder.children[0]);
    else this.remove();
  }
  insertAdjacentHTML(place, html) {
    const holder = new Element('div');
    holder.innerHTML = html;
    if (place === 'beforeend') holder.children.slice().forEach((child) => this.appendChild(child));
    else holder.children.slice().forEach((child) => this.insertAdjacentElement(place, child));
  }
  clear() {
    if (this.children.some((child) => child.contains(keyboard.on))) keyboard.on = null;
    this.children.forEach((child) => { child.parentElement = null; });
    this.children = [];
  }
  get className() { return this.getAttribute('class') || ''; }
  set className(value) { this.setAttribute('class', value); }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(value) { if (value) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  get textContent() { return [this.ownText, ...this.children.map((child) => child.textContent)].filter(Boolean).join(' '); }
  set textContent(value) { this.clear(); this.ownText = String(value); }
  set innerHTML(html) { this.clear(); this.ownText = ''; parseHtml(String(html), this); }
  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name.startsWith('data-')) this.dataset[dataKey(name)] = String(value);
  }
  getAttribute(name) {
    if (name.startsWith('data-') && this.dataset[dataKey(name)] !== undefined) return this.dataset[dataKey(name)];
    return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null;
  }
  hasAttribute(name) { return this.getAttribute(name) !== null; }
  removeAttribute(name) {
    delete this.attributes[name];
    if (name.startsWith('data-')) delete this.dataset[dataKey(name)];
  }
  appendChild(child) { child.remove(); child.parentElement = this; this.children.push(child); return child; }
  remove() {
    if (this.contains(keyboard.on)) keyboard.on = null;
    if (!this.parentElement) return;
    this.parentElement.children = this.parentElement.children.filter((child) => child !== this);
    this.parentElement = null;
  }
  get nextElementSibling() { return this.sibling(1); }
  get previousElementSibling() { return this.sibling(-1); }
  sibling(step) {
    const siblings = this.parentElement?.children || [];
    return siblings[siblings.indexOf(this) + step] || null;
  }
  insertAdjacentElement(place, element) {
    assert.ok(['beforebegin', 'afterend'].includes(place), place);
    element.remove();
    const siblings = this.parentElement.children;
    siblings.splice(siblings.indexOf(this) + (place === 'afterend' ? 1 : 0), 0, element);
    element.parentElement = this.parentElement;
    return element;
  }
  replaceWith(element) { this.insertAdjacentElement('afterend', element); this.remove(); }
  prepend(...added) { added.forEach((child) => { child.remove(); child.parentElement = this; }); this.children.unshift(...added); }
  scrollIntoView() { this.scrolledTo = true; }
  matches(selector) { return selector.split(',').some((part) => selectorMatches(this, part.trim())); }
  closest(selector) {
    let current = this;
    while (current && !current.matches(selector)) current = current.parentElement;
    return current;
  }
  querySelector(selector) { return queryAll(this, selector)[0] || null; }
  querySelectorAll(selector) { return queryAll(this, selector); }
  addEventListener(type, listener) {
    this.listeners ??= {};
    (this.listeners[type] ??= []).push(listener);
  }
}

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}
async function settle(rounds = 60) {
  for (let i = 0; i < rounds; i += 1) await flush();
}

const clone = (value) => JSON.parse(JSON.stringify(value));
const jsonReply = (status, body, headers = {}) => new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json', ...headers } });
// By the phone's own proxy, so it never reached the journal.
const TURNED_AWAY = [403, {}, { 'X-SPL-Loopback-Refused': '1' }];
// The status arrives and the body behind it doesn't.
const cutReply = () => new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status: 200 });
const noAnswer = () => { throw new TypeError('Failed to fetch'); };
// As the journal does, suggestions that name one facet share a group.
const nameGroup = (name) => name.toLowerCase().replace(/[\x00-\x2f\x3a-\x60\x7b-\x7f]+/g, '-').replace(/^-+|-+$/g, '');

// A journal over one state payload: it keeps what is asked of it and serves
// the lists the page reads. `mode` is what becomes of the next changes.
function journalOf(payload, cards) {
  const kept = {
    state: clone(payload),
    facets: (payload.facet_items || []).map((item) => ({ name_key: item.key, name: item.name, status: 'open', item: { ...item, name_group: nameGroup(item.name) } })),
    ambiguities: (payload.ambiguity_groups || []).flatMap((group) => group.members)
      .map((member) => ({ ambiguity_id: member.ambiguity_id, status: 'open', resolved_entity_id: null })),
    history: {},
    restored: [],
    cards: clone(cards || []),
  };
  const state = kept.state;
  const drop = (list, total, matches) => {
    const left = (state[list] || []).filter((item) => !matches(item));
    if (state.totals?.[total] !== undefined) state.totals[total] -= state[list].length - left.length;
    state[list] = left;
  };
  const facetRow = (key) => kept.facets.find((row) => row.name_key === key);
  const facet = (key, status) => { facetRow(key).status = status; };
  const clarify = (ids, change) => {
    kept.ambiguities.filter((row) => ids.includes(row.ambiguity_id)).forEach((row) => Object.assign(row, change));
    state.ambiguity_groups.forEach((group) => {
      const before = group.members.length;
      group.members = group.members.filter((member) => !ids.includes(member.ambiguity_id));
      if (group.members.length !== before) group.revision += '+';
    });
    drop('ambiguity_groups', 'ambiguity', (group) => !group.members.length);
  };
  const card = (id, status) => Object.assign(kept.cards.find((one) => one.id === id), { status, can_undo: status === 'accepted' });
  const commits = [
    [/facet\/accept$/, ({ name_key: key }) => {
      facet(key, 'accepted');
      state.facet_titles[key.replace(/_/g, '-')] = facetRow(key).name.replace(/[_-]+/g, ' ').trim();
    }],
    [/facet\/dismiss$/, ({ name_key: key }) => facet(key, 'dismissed')],
    [/facet\/restore$/, ({ name_key: key }) => facet(key, 'open')],
    [/group-resolve$/, ({ member_ids: ids, entity_id: entity }) => clarify(ids, { status: 'resolved', resolved_entity_id: entity })],
    [/ambiguities\/([^/]+)\/dismiss$/, (body, id) => clarify([id], { status: 'dismissed' })],
    [/review\/restore$/, (body) => {
      drop('set_aside_items', 'set_aside', (item) => JSON.stringify(item.restore) === JSON.stringify(body));
      if (body.target === 'ambiguity') kept.restored.push({ ambiguity_id: body.ambiguity_id });
    }],
    [/speaker\/preview$/, () => ({ preview: { emails_added_count: 1 } })],
    [/speaker\/accept$/, ({ key, source_id: source, target_id: target }) => {
      (kept.history[target] ||= []).unshift({ kind: 'merge', merge_state: 'open', operation: { source_id: source } });
      drop('speaker_items', 'speaker', (item) => item.key === key);
      return { merge_id: 'm1', candidate: { target_label: 'Jordan Vance' } };
    }],
    [/speaker\/dismiss$/, ({ key }) => drop('speaker_items', 'speaker', (item) => item.key === key)],
    [/speaker-candidate-pair\/(accept|dismiss)$/, ({ key }) => drop('speaker_candidate_pair_items', 'pair', (item) => item.key === key)],
    [/suggestions\/([^/]+)\/accept$/, (body, id) => ({ suggestion: card(id, 'accepted') })],
    [/suggestions\/([^/]+)\/dismiss$/, (body, id) => ({ suggestion: card(id, 'dismissed') })],
    [/suggestions\/([^/]+)\/undo$/, (body, id) => ({ suggestion: card(id, 'undone') })],
  ];
  const LISTS = { ambiguity: 'ambiguity_groups', set_aside: 'set_aside_items', pair: 'speaker_candidate_pair_items' };
  const journal = {
    kept, sent: [], reads: [], commits: 0, mode: null, late: [], lost: [],
    refusal: [400, { error: 'the journal says why', reason_code: 'invalid_request_value' }],
    holds: null,
    read(url) {
      const { pathname, searchParams: query } = new URL(url, 'http://journal.test');
      if (pathname.endsWith('/facet/candidates')) return { items: clone(kept.facets) };
      if (pathname.endsWith('/api/ambiguities')) return { items: clone(kept.ambiguities) };
      if (pathname.endsWith('/history')) return { items: clone(kept.history[pathname.split('/').at(-2)] || []) };
      if (pathname.endsWith('/api/review')) {
        const targets = state.set_aside_items.map((item) => item.restore);
        return {
          ambiguity_cards: kept.restored.map((member) => ({ members: [member] })),
          set_aside_ambiguities: targets.filter((target) => target.target === 'ambiguity'),
          set_aside_merge_candidates: targets.filter((target) => target.target === 'merge_candidate'),
        };
      }
      if (pathname === '/app/agents/api/suggestions') {
        const wanted = query.get('status').split(',');
        const items = kept.cards.filter((one) => wanted.includes(one.status)
          && [null, one.agent.source].includes(query.get('agent')));
        const limit = Number(query.get('limit'));
        return { items: clone(items.slice(0, limit)), agents: [], next_cursor: items.length > limit ? 'more' : null };
      }
      assert.strictEqual(pathname, '/app/curation/api/state');
      const limit = Number(query.get('limit'));
      const offset = Number(query.get('offset') || 0);
      const list = LISTS[query.get('group')];
      if (list) return clone({ items: state[list].slice(offset, offset + limit), total: state[list].length });
      const titles = Object.keys(state.facet_titles || {});
      return clone({
        ...state,
        // As the journal does, one whose facet stands is left out.
        facet_items: kept.facets.filter((row) => row.status === 'open' && !titles.includes(row.name_key.replace(/_/g, '-'))).map((row) => row.item),
        ...Object.fromEntries(Object.values(LISTS).map((name) => [name, (state[name] || []).slice(0, limit)])),
      });
    },
    // The journal's own no: a name answered since stays as it was answered.
    answerNow(url, body) {
      const [, one] = /ambiguities\/([^/]+)\/dismiss$/.exec(url) || [];
      const ids = one ? [decodeURIComponent(one)] : url.endsWith('/group-resolve') ? body.member_ids : [];
      if (!ids.every((id) => kept.ambiguities.find((row) => row.ambiguity_id === id).status === 'open')) {
        return [400, { error: 'that name is answered', reason_code: 'invalid_request_value' }];
      }
      return [200, journal.commit(url, body)];
    },
    commit(url, body) {
      const [pattern, change] = commits.find(([one]) => one.test(url)) || [];
      assert.ok(pattern, url);
      if (!url.endsWith('/preview')) journal.commits += 1;
      return change(body, decodeURIComponent(pattern.exec(url)[1] || '')) || { status: 'done' };
    },
    async fetch(input, init) {
      const url = String(input);
      if ((init?.method || 'GET') === 'GET') {
        journal.reads.push(url);
        const held = journal.holds?.(url);
        if (held) return held;
        return jsonReply(200, journal.read(url));
      }
      const body = JSON.parse(init.body);
      // As the journal does, a facet is made only of a suggestion that's open.
      if (url.endsWith('/facet/accept') && facetRow(body.name_key).status === 'dismissed') {
        journal.sent.push({ url, body });
        return jsonReply(400, { status: 'error', kind: 'facet_candidate', key: body.name_key, error: 'candidate is dismissed' });
      }
      if (url.endsWith('/preview') && journal.mode !== 'refuse') return jsonReply(200, journal.commit(url, body));
      journal.sent.push({ url, body });
      const mode = Array.isArray(journal.mode) ? journal.mode.shift() : journal.mode;
      if (mode === 'refuse') return jsonReply(...journal.refusal);
      if (mode === 'revoked') return jsonReply(403, { error: 'access ended', reason_code: 'pl_revoked' });
      if (mode === 'none') return noAnswer();
      if (mode === 'late') return new Promise((resolve) => { journal.late.push(() => resolve(jsonReply(...journal.answerNow(url, body)))); });
      if (mode === 'late-refuse') return new Promise((resolve) => { journal.late.push(() => resolve(jsonReply(...journal.refusal))); });
      if (mode === 'busy') return jsonReply(409, { error: 'the first copy is still in it', reason_code: 'entity_busy' });
      const [status, reply] = journal.answerNow(url, body);
      if (status !== 200) return jsonReply(status, reply);
      if (mode === 'held') return new Promise((resolve) => { journal.late.push(() => resolve(jsonReply(200, reply))); });
      if (mode === 'twice') return jsonReply(404, { error: 'the second copy finds it gone', reason_code: 'not_found' });
      if (mode === 'commit-500') return jsonReply(500, { error: 'it failed after' });
      if (mode === 'commit-400') return jsonReply(400, { status: 'error', error: 'candidate is not open' });
      if (mode === 'commit-cut') return cutReply();
      if (mode === 'commit-no-answer') return noAnswer();
      return jsonReply(200, reply);
    },
  };
  return journal;
}

// As the shell does it: the fragment's code runs once and registers, and the view
// is mounted through the real view contract.
async function renderWorkspace(payload, { cards = null, holds = null, search = '' } = {}) {
  const journal = journalOf(payload, cards);
  journal.holds = holds;
  const root = new Element('section');
  root.setAttribute('data-curation-root', '');
  const body = new Element('body');
  body.appendChild(root);
  keyboard.on = null;
  Element.prototype.focus = function focus() { keyboard.on = this; };
  const question = { asked: 0, yes: null };
  const returns = [];
  const connections = [];
  const kept = new Map();
  const events = {};
  const fire = (type) => { const event = { type }; (events[type] || []).slice().forEach((fn) => fn(event)); };
  const pageEvents = {};
  const entries = [{ state: null, href: `http://journal.test/app/curation/${search}` }];
  let at = 0;
  const loaded = [];
  const told = [];
  // The shell's own short waits pass at once; its long ones when a case says.
  const timers = new Map();
  let timer = 0;
  const wait = (fn, ms) => {
    timer += 1;
    timers.set(timer, { fn, ms, id: ms <= 5000 ? setImmediate(fn) : null });
    return timer;
  };
  const document = {
    body,
    hidden: false,
    addEventListener(type, fn) { (pageEvents[type] ||= []).push(fn); },
    removeEventListener(type, fn) { pageEvents[type] = (pageEvents[type] || []).filter((one) => one !== fn); },
    get activeElement() { return keyboard.on || body; },
    createElement: (tag) => new Element(tag),
    querySelector: (selector) => (selector === '[data-curation-root]' ? root : null),
    querySelectorAll: (selector) => body.querySelectorAll(selector),
    getElementById: (id) => (id === 'main-content' ? root : null),
  };
  const context = vm.createContext({
    document,
    console,
    fetch: (url, init) => journal.fetch(url, init),
    location: Object.assign(new URL(`http://journal.test/app/curation/${search}`), { assign: (url) => loaded.push(url), replace: (url) => loaded.push(url) }),
    history: {
      get state() { return entries[at].state; },
      pushState(state, _, url) { entries.splice(at + 1); entries.push({}); at += 1; this.replaceState(state, _, url); },
      replaceState(state, _, url) {
        if (url) context.location.href = new URL(url, context.location.href).href;
        entries[at] = { state: clone(state), href: context.location.href };
      },
      go(by) {
        at += by;
        context.location.href = entries[at].href;
        setImmediate(() => fire('popstate'));
      },
    },
    __SOL_ENTRY_TABLE__: { views: { curation: { contract: true, scripts: [], styles: [] } } },
    solShellData: { apps: [{ name: 'curation', label: 'suggestions', workspace_url: '/app/curation/workspace' }] },
    navigator: { userAgent: 'test', onLine: true },
    crypto: require('crypto').webcrypto,
    sessionStorage: { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, value), removeItem: (key) => kept.delete(key) },
    setTimeout: wait,
    clearTimeout(id) { clearImmediate(timers.get(id)?.id); timers.delete(id); },
    URL, URLSearchParams, AbortController, AbortSignal, DOMException, Headers, Response, ReadableStream, TextDecoder, performance,
    addEventListener(type, fn) { (events[type] ||= []).push(fn); },
    removeEventListener(type, fn) { events[type] = (events[type] || []).filter((one) => one !== fn); },
    AppServices: { escapeHtml: escapeForTest, notifications: { show(notice) { told.push(notice); } } },
    SurfaceState: {
      loading: () => '<p>loading</p>',
      error: () => '<p class="surface-error"></p><button class="surface-state-retry"></button>',
      serverMessageFrom: (err) => err?.serverMessage || '',
    },
    SolQuestion: { async ask() { question.asked += 1; return question.yes; } },
    appEvents: { linkLost: () => false, onLink: () => () => {}, onConnectionState: (fn) => { connections.push(fn); return () => {}; }, verify: async () => true, listen: () => () => {} },
    logError(error) { if (process.env.LOUD) console.error(error); },
  });
  context.window = context;
  context.top = context;
  loadWindowCatalog(context);
  vm.runInContext(dateFormatSource, context);
  vm.runInContext(drawerSource, context);
  let passed = 0;
  context.elapsed = () => passed;
  vm.runInContext('((real) => { Date.now = () => real() + elapsed(); })(Date.now)', context);
  shellSources.slice(0, 3).forEach((script) => script.runInContext(context));
  loadMoves(context);
  shellSources.slice(3).forEach((script) => script.runInContext(context));
  const { onReturn } = context.solContinuity;
  context.solContinuity = { ...context.solContinuity, onReturn: (fn, options) => { returns.push(fn); return onReturn(fn, options); } };
  vm.runInContext(curationEvidenceSource, context);
  if (cards) vm.runInContext(agentSuggestionsSource, context);
  vm.runInContext(workspaceScript, context);
  assert.strictEqual(journal.reads.length, 0, 'its code only registers');
  // The router asks the day as it starts; the dates drawn here are the browser's own.
  context.JournalClock = { today: () => '20260101' };
  context.solRouter.start('curation');
  delete context.JournalClock;
  await context.SolViews.mount('curation');
  await settle();
  root.page = context;
  root.loaded = loaded;
  root.told = told;
  // A click goes to the view's root, then the page, where the router was first,
  // and then to what loads a new page.
  root.click = async (target, more = {}) => {
    const event = { type: 'click', target, button: 0, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; }, ...more };
    if (root.contains(target)) root.listeners.click.forEach((listener) => listener(event));
    [pageEvents, events].forEach((heard) => (heard.click || []).slice().forEach((listener) => listener(event)));
    await settle();
  };
  root.menu = async (href) => {
    const link = new Element('a');
    link.setAttribute('href', href);
    body.appendChild(link);
    await root.click(link);
    link.remove();
  };
  root.journal = journal;
  root.question = question;
  // As the shell mounts a view again whose first load failed.
  context.mountWorkspaceFragment = () => root.arrive();
  root.connects = async () => {
    [false, true].forEach((connected) => connections.forEach((fn) => fn({ connected })));
    await settle();
  };
  root.comeBack = async () => { returns.forEach((fn) => fn()); await settle(); };
  // As dashboard-lock.js and moves.js do it.
  root.lock = async () => {
    context.solDashboardLock = { covered: true };
    ['sol-dashboard-locked', 'sol-dashboard-lock-engaged', 'sol-dashboard-pin-needed'].forEach(fire);
    context.SolWrites.lock();
    await settle();
  };
  // Answers with what was asked for since.
  root.unlock = async () => {
    const from = journal.reads.length;
    context.solDashboardLock.covered = false;
    fire('sol-dashboard-unlocked');
    await settle();
    await settle();
    return journal.reads.slice(from);
  };
  root.limitsPass = async () => {
    for (let i = 0; i < 6; i += 1) {
      passed += 100000;
      const due = Array.from(timers).filter(([, one]) => one.ms > 5000);
      due.forEach(([id, one]) => { timers.delete(id); one.fn(); });
      await settle();
    }
  };
  root.unsettled = (state) => context.SolWrites.unsettledText(state);
  // As the shell does it: another view takes the page, and a later visit starts on this one's markup as it shipped.
  root.leave = async () => {
    context.SolViews.register('elsewhere', { mount: (ctx) => ctx.ready('content') });
    await context.SolViews.mount('elsewhere');
    await settle();
  };
  root.arrive = async () => {
    root.innerHTML = '';
    root.listeners = {};
    await context.SolViews.mount('curation');
    await settle();
  };
  // The shell keeps what the view gives as it is left, as plain data, and gives it
  // to the view when the owner is back at it (places.js).
  root.save = () => context.SolViews.current().ctx.kept.save();
  root.away = async (meanwhile = () => {}) => {
    const { state } = clone(root.save());
    await root.leave();
    meanwhile(journal.kept);
    context.solPlaces = { ...context.solPlaces, arriving: () => clone(state) };
    await root.arrive();
  };
  root.goBack = async () => { context.history.go(-1); await settle(); };
  return root;
}

async function press(root, button) {
  assert.ok(button, 'the button to press is on the page');
  if (button.disabled) return;
  button.focus();
  await root.click(button);
}
const act = (scope, name) => scope.querySelector(`[data-action="${name}"]`);
const change = (root, target) => root.listeners.change.forEach((listener) => listener({ type: 'change', target }));

// The served state still carries entity merge suggestions; the page sets them
// aside for the entities app. The rest of the state is what a populated journal
// returns, with the groups the page pages through filled in.
function stateWithEveryGroup() {
  return {
    ...populatedState,
    ambiguity_groups: [{
      candidate_ids: ['jordan-vance'],
      revision: 'r1',
      candidates: [{ id: 'jordan-vance', name: 'Jordan Vance' }],
      members: [{
        ambiguity_id: 'amb-1',
        normalized_query: 'jordan',
        query: 'Jordan',
        occurrence_count: 2,
        scope: { kind: 'journal' },
        origins: [],
      }],
    }],
    set_aside_items: [
      {
        kind: 'entity_merge_set_aside',
        key: 'work|golf|hotel',
        restore_id: 'work|golf|hotel',
        restore: { target: 'merge_candidate', facet: 'work', source_slug: 'golf', target_slug: 'hotel' },
        source: 'Golf',
        source_slug: 'golf',
        target: 'merge_candidate',
        target_name: 'Hotel',
        target_slug: 'hotel',
        reason: 'stale',
      },
      {
        kind: 'entity_ambiguity_set_aside',
        key: 'amb-2',
        restore_id: 'amb-2',
        restore: { target: 'ambiguity', ambiguity_id: 'amb-2' },
        target: 'ambiguity',
        query: 'Sam',
        reason: 'typo',
      },
    ],
    totals: { entity: 75, ambiguity: 1, set_aside: 2, pair: 1 },
  };
}

let cases = 0;
function test(name, fn) {
  cases += 1;
  try {
    fn();
  } catch (err) {
    console.error(`FAILED: ${name}`);
    throw err;
  }
}

const asyncCases = [];
function asyncTest(name, fn) {
  asyncCases.push(async () => {
    cases += 1;
    try {
      await fn();
    } catch (err) {
      console.error(`FAILED: ${name}`);
      throw err;
    }
  });
}

function createCurationEnvironment() {
  const windowObj = { createViewReady: () => () => {},
    crypto: require('crypto').webcrypto,
    AppServices: { escapeHtml: escapeForTest },
    location: { search: '' },
    addEventListener() {},
  };
  const context = vm.createContext({
    window: windowObj,
    console,
    Math,
    Number,
    String,
    Object,
    Array,
    Boolean,
  });

  loadWindowCatalog(context);
  vm.runInContext(dateFormatSource, context);
  vm.runInContext(curationEvidenceSource, context);

  return { context, window: windowObj };
}

test('curation evidence linked sample renders seeded stream label with raw name in title attribute', () => {
  const env = createCurationEnvironment();
  env.window.JournalFormat.installStreamLabels({
    status: 'complete',
    labels: { ja1r: 'LABEL-ONE' },
  });

  const props = env.window.CurationEvidence.buildEvidenceDrawerProps({
    kind: 'activity',
    key: 'act-1',
    evidence: {
      count: 1,
      samples: [
        { day: '20260403', segment: '120000_300', stream: 'ja1r' },
      ],
    },
  });

  assert.ok(props, 'props object returned');
  const spanMatch = props.bodyHtml.match(/<span[^>]*class="ev-meta"[^>]*title="([^"]*)"[^>]*>([^<]*)<\/span>/);
  assert.ok(spanMatch, 'ev-meta span found in bodyHtml');
  assert.strictEqual(spanMatch[1], 'ja1r', 'title is raw stream name');
  assert.strictEqual(spanMatch[2], 'LABEL-ONE', 'span text is seeded label');
});

test('curation evidence plain sample renders seeded stream label with raw name in title attribute', () => {
  const env = createCurationEnvironment();
  env.window.JournalFormat.installStreamLabels({
    status: 'complete',
    labels: { ja1r: 'LABEL-ONE' },
  });

  const props = env.window.CurationEvidence.buildEvidenceDrawerProps({
    kind: 'entity',
    key: 'ent-1',
    evidence: {
      count: 1,
      samples: [
        { day: '20260403', stream: 'ja1r' }, // missing segment -> plainRow
      ],
    },
  });

  assert.ok(props, 'props object returned');
  const spanMatch = props.bodyHtml.match(/<span[^>]*title="([^"]*)"[^>]*>([^<]*)<\/span>/);
  assert.ok(spanMatch, 'span with title found in bodyHtml');
  assert.strictEqual(spanMatch[1], 'ja1r', 'title is raw stream name');
  assert.strictEqual(spanMatch[2], 'LABEL-ONE', 'span text is seeded label');
});

test('the fold on a facet suggestion says how much there is, not only how much it lists', () => {
  const env = createCurationEnvironment();
  const props = env.window.CurationEvidence.buildEvidenceDrawerProps({
    kind: 'facet_candidate',
    key: 'garden',
    evidence: { count: 44, samples: [{ day: '20260403', segment: '120000_300' }, { day: '20260404', segment: '120000_300' }] },
  });
  assert.match(props.label, /44/);
  assert.match(props.bodyHtml, /\b2\b[^<]*44/, 'and says so where it lists fewer');
});

test('a moment behind a facet suggestion says what it was, then when, and leads to its recording', () => {
  const env = createCurationEnvironment();
  const format = env.window.JournalFormat;
  format.installStreamLabels({ status: 'complete', labels: { desk: 'LABEL-ONE' } });
  const at = { day: '20260403', segment: '120000_300' };
  const rows = env.window.CurationEvidence.buildEvidenceDrawerProps({
    kind: 'facet_candidate',
    key: 'garden',
    evidence: { count: 4, samples: [
      { ...at, stream: 'desk', title: 'Planting <the> beds' }, { ...at, stream: '_default' }, { ...at, stream: 'gone' }, { day: at.day },
    ] },
  }).bodyHtml.match(/<li.*?<\/li>/g);
  // The year on a past date includes an apostrophe in the formatted label.
  const day = escapeForTest(format.day(at.day));
  const when = `${day} · ${format.segmentTimeOfDay(at.segment)}`;
  const words = (html) => (html.match(/>[^<]+</g) || []).map((text) => text.slice(1, -1));
  assert.deepStrictEqual(rows.map(words), [['Planting &lt;the&gt; beds', when, 'LABEL-ONE'], [when], [when], [day]]);
  assert.deepStrictEqual(rows.map((row) => row.match(/href="([^"]*)"/)?.[1]), [...['desk', '_default', 'gone'].map((stream) => `/app/memories/20260403?stream=${stream}#120000_300`), undefined]);
});

const PAIR_SAMPLES = ['100000_300', '110000_300', '120000_300'].map((segment, index) => ({
  day: '20260510',
  stream: 'ja1r',
  segment_key: segment,
  source: 'audio',
  cluster_label: 4,
  audio_url: `/app/speakers/api/serve_audio/20260510/ja1r/${segment}/audio.flac`,
  words: `line <${index}> of what was said`,
  words_start_s: 70,
}));

asyncTest('a long list of names is asked ten at a time, and "none of these" answers only the ten shown', async () => {
  const state = stateWithEveryGroup();
  const [group] = state.ambiguity_groups;
  const [member] = group.members;
  group.members = Array.from({ length: 12 }, (_, i) => ({ ...member, ambiguity_id: `amb-n${i}`, normalized_query: `name ${i}`, query: `Name ${i}` }));
  const root = await renderWorkspace(state);
  const boxes = () => itemOf(root, 'ambiguity_group').querySelectorAll('[data-action="ambiguity-family-select"]').length;
  assert.strictEqual(boxes(), 10);
  assert.ok(itemOf(root, 'ambiguity_group').textContent.includes('2 more'), 'it says how many are left');
  const ticking = await renderWorkspace(structuredClone(state));
  const card = itemOf(ticking, 'ambiguity_group');
  card.querySelectorAll('[data-action="ambiguity-family-select"]').slice(0, 3).forEach((box) => tick(ticking, box));
  await press(ticking, act(card, 'ambiguity-group-resolve'));
  assert.ok(ticking.textContent.includes('9 left'), 'what is left counts the names still waiting');
  await press(root, act(itemOf(root, 'ambiguity_group'), 'ambiguity-dismiss'));
  assert.strictEqual(boxes(), 2, 'the rest are asked next');
  assert.ok(!itemOf(root, 'ambiguity_group').textContent.includes('more name'));
});

asyncTest('a pair shows what each voice said beside its choices, and folds the rest away', async () => {
  const pair = populatedState.speaker_candidate_pair_items[0];
  const root = await renderWorkspace({
    ...populatedState,
    speaker_candidate_pair_items: [{
      ...pair,
      evidence: { ...pair.evidence, source_samples: PAIR_SAMPLES, target_samples: PAIR_SAMPLES.slice(0, 1) },
    }],
  });
  const card = root.querySelector('[data-kind="speaker_candidate_pair"]');
  const fold = card.querySelector('details');
  assert.strictEqual(card.querySelectorAll('details').length, 1, 'one fold');
  const folded = (text) => fold.textContent.includes(text);
  assert.ok(card.textContent.includes('line <0> of what was said'), 'the words are on the card');
  assert.ok(!folded('line <0> of') && !folded('line <1> of') && folded('line <2> of'));
  assert.ok(folded('ja1r') && folded('100000_300'), 'the raw names stay, in the fold');
  assert.strictEqual(fold.querySelector('[data-action="speaker-pair-dismiss"]'), null, 'the choices are not folded away');

  const listen = card.querySelector('[data-action="pair-sample-listen"]');
  await press(root, listen);
  const audio = card.querySelector('audio');
  audio.listeners.loadedmetadata.forEach((listener) => listener());
  assert.strictEqual(audio.currentTime, 70, 'listening starts at the words on the card');
});

// ---- what becomes of a choice

const itemOf = (root, kind) => root.querySelector(`[data-kind="${kind}"]`);
const errorIn = (scope) => scope.querySelectorAll('.curation-item-error').filter((note) => !note.hidden);

// Every choice on the page: the button that makes it, what has to be pressed
// before, whether the page shows it made, and its own words for the refusal.
// One that's `untold` is known only from its reply.
const CHOICES = {
  'a facet created': {
    button: (root) => act(itemOf(root, 'facet_candidate'), 'facet-accept'),
    made: (root) => root.querySelector('[data-name-key="atlas"]') === null,
  },
  'a facet dismissed': {
    button: (root) => act(itemOf(root, 'facet_candidate'), 'facet-dismiss'),
    made: (root) => root.querySelector('[data-facet-receipt]') !== null && root.querySelector('[data-name-key="atlas"]') === null,
  },
  'a dismissal undone': {
    first: (root) => press(root, act(itemOf(root, 'facet_candidate'), 'facet-dismiss')),
    button: (root) => act(root, 'facet-restore'),
    made: (root) => root.querySelector('[data-facet-receipt]') === null && root.querySelector('[data-name-key="atlas"]') !== null,
  },
  'a name chosen': {
    button: (root) => act(itemOf(root, 'ambiguity_group'), 'ambiguity-group-resolve'),
    made: (root) => itemOf(root, 'ambiguity_group') === null && root.querySelectorAll('[data-answered-card]').length === 1,
    reason: "journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh",
  },
  'none of these': {
    button: (root) => act(itemOf(root, 'ambiguity_group'), 'ambiguity-dismiss'),
    made: (root) => itemOf(root, 'ambiguity_group') === null,
    reason: "journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh",
  },
  'a name put back to review': {
    button: (root) => act(itemOf(root, 'entity_ambiguity_set_aside'), 'review-restore'),
    made: (root) => itemOf(root, 'entity_ambiguity_set_aside') === null,
  },
  'a merge put back to review': {
    button: (root) => act(itemOf(root, 'entity_merge_set_aside'), 'review-restore'),
    made: (root) => itemOf(root, 'entity_merge_set_aside') === null,
  },
  'speaker names merged': {
    first: (root) => press(root, act(itemOf(root, 'speaker_name_variant'), 'speaker-preview')),
    button: (root) => act(itemOf(root, 'speaker_name_variant'), 'speaker-accept'),
    made: (root) => itemOf(root, 'speaker_name_variant') === null && root.querySelector('[data-answered-card] [role="status"]').textContent.includes('Jordan Vance'),
  },
  'speaker names kept separate': {
    button: (root) => act(itemOf(root, 'speaker_name_variant'), 'speaker-dismiss'),
    made: (root) => itemOf(root, 'speaker_name_variant') === null,
  },
  'voices combined': {
    untold: true,
    first: (root) => press(root, act(itemOf(root, 'speaker_candidate_pair'), 'speaker-pair-accept')),
    button: (root) => act(itemOf(root, 'speaker_candidate_pair'), 'speaker-pair-confirm'),
    made: (root) => itemOf(root, 'speaker_candidate_pair') === null && root.querySelectorAll('[data-answered-card]').length === 1,
  },
  'voices kept separate': {
    untold: true,
    button: (root) => act(itemOf(root, 'speaker_candidate_pair'), 'speaker-pair-dismiss'),
    made: (root) => itemOf(root, 'speaker_candidate_pair') === null,
  },
};

async function readyFor(choice) {
  const root = await renderWorkspace(stateWithEveryGroup());
  await choice.first?.(root);
  Object.assign(root.journal, { sent: [], commits: 0 });
  return root;
}
const live = (scope) => scope.querySelectorAll('[data-action]').every((control) => !control.disabled);

for (const [name, choice] of Object.entries(CHOICES).filter(([, { untold }]) => !untold)) {
  asyncTest(`${name}: made with its reply lost, the page shows it made, from one request`, async () => {
    for (const mode of [null, 'commit-500', 'commit-cut', 'commit-no-answer']) {
      const root = await readyFor(choice);
      root.journal.mode = [mode];
      await press(root, choice.button(root));
      assert.ok(choice.made(root), String(mode));
      assert.deepStrictEqual([root.journal.sent.length, root.journal.commits, root.question.asked], [1, 1, 0], String(mode));
      assert.strictEqual(errorIn(root).length, 0, String(mode));
    }
  });
}

asyncTest('a choice that did not go through says so right under its own buttons, in every kind of suggestion', async () => {
  for (const [name, choice] of Object.entries(CHOICES)) {
    for (const mode of ['none', 'refuse', 'revoked']) {
      const about = `${name}, ${mode}`;
      const root = await readyFor(choice);
      root.journal.mode = mode;
      const button = choice.button(root);
      const scope = button.closest('[data-curation-item], [data-review-history], [data-facet-receipt]');
      await press(root, button);
      const said = {
        none: root.unsettled('unconfirmed'),
        refuse: choice.reason ? root.page.JournalI18n.render(choice.reason) : 'the journal says why',
        revoked: 'access ended',
      }[mode];
      const says = () => {
        const errors = errorIn(scope);
        assert.deepStrictEqual(errors.map((note) => [note.textContent, note.getAttribute('role'), note.scrolledTo]), [[said, 'alert', true]], about);
        assert.ok((button.closest('.curation-actions') || button).nextElementSibling === errors[0], about);
        assert.ok(live(scope), `${about}: nothing is left off`);
        assert.ok(!choice.made(root), about);
      };
      says();
      assert.deepStrictEqual([root.journal.sent.length, root.journal.commits], [1, 0], about);
      // Pressed again: one nobody can speak for is asked about first.
      await press(root, button);
      says();
      assert.deepStrictEqual([root.question.asked, root.journal.sent.length], mode === 'none' ? [1, 1] : [0, 2], about);
      root.question.yes = true;
      root.journal.mode = null;
      await press(root, button);
      assert.ok(choice.made(root), `${about}, then made`);
      assert.strictEqual(root.journal.commits, 1, about);
    }
  }
});

asyncTest('two presses on a choice whose answer is out send one, and so does the other choice beside it', async () => {
  for (const [name, choice] of Object.entries(CHOICES)) {
    const root = await readyFor(choice);
    root.journal.mode = 'late';
    const button = choice.button(root);
    const scope = button.closest('[data-curation-item], [data-review-history], [data-facet-receipt]');
    await press(root, button);
    for (const other of scope.querySelectorAll('[data-action]')) await press(root, other);
    assert.strictEqual(root.journal.sent.length, 1, name);
    // Its answer comes long after the page said it couldn't tell.
    await root.limitsPass();
    assert.deepStrictEqual(errorIn(scope).map((note) => note.textContent), [root.unsettled('unconfirmed')], name);
    root.journal.mode = null;
    root.journal.late.forEach((answer) => answer());
    await settle();
    assert.ok(choice.made(root), name);
    assert.strictEqual(errorIn(root).length, 0, name);
  }
});

asyncTest("a choice that is made isn't said to have failed when only the page can't be read again", async () => {
  for (const name of ['a dismissal undone', 'a name chosen', 'none of these', 'a name put back to review']) {
    const choice = CHOICES[name];
    const root = await readyFor(choice);
    let down = true;
    root.journal.holds = (url) => (down && url.startsWith('/app/curation/api/state') ? jsonReply(500, { error: 'it failed' }) : null);
    const button = choice.button(root);
    const scope = button.closest('[data-curation-item], [data-review-history], [data-facet-receipt]');
    await press(root, button);
    const unread = root.page.JournalI18n.render('journal.window.facets.curation.visible.text.could.not.load.suggestions');
    assert.deepStrictEqual(errorIn(scope).map((note) => note.textContent), [unread], name);
    // The page is drawn once it can be read, by the return or by the same press.
    down = false;
    if (name === 'none of these') await root.comeBack();
    else await press(root, button);
    assert.ok(choice.made(root), name);
    assert.strictEqual(root.question.asked, 0, name);
  }
});

asyncTest("the journal's no is shown when the read after it doesn't show the choice, and nothing is asked then", async () => {
  // Answered some other way since the page was drawn: neither is made here.
  for (const name of ['voices combined', 'speaker names merged']) {
    const choice = CHOICES[name];
    const root = await readyFor(choice);
    const { state } = root.journal.kept;
    if (name === 'voices combined') state.speaker_candidate_pair_items = [];
    // Merged elsewhere, without the name this one keeps.
    else root.journal.kept.history.spk_jordan_vance = [{ kind: 'merge', merge_state: 'open', operation: { source_id: 'spk_jordan_v' } }];
    root.journal.mode = 'refuse';
    root.journal.refusal = [400, { status: 'error', error: 'the journal says why' }];
    const button = choice.button(root);
    await press(root, button);
    assert.deepStrictEqual(errorIn(button.closest('[data-curation-item]')).map((note) => note.textContent), ['the journal says why'], name);
    assert.strictEqual(root.querySelectorAll('[data-answered-card]').length, 0, name);
  }
  // Said no because it was made: by this press's own change, or before it.
  for (const name of ['a facet created', 'a name chosen', 'speaker names merged']) {
    const root = await readyFor(CHOICES[name]);
    root.journal.mode = ['commit-400'];
    await press(root, CHOICES[name].button(root));
    assert.ok(CHOICES[name].made(root), name);
  }
});

asyncTest('voices that left the list are not said to be combined or kept apart, and a second try tells', async () => {
  for (const name of ['voices combined', 'voices kept separate']) {
    for (const mode of ['commit-500', 'commit-cut', 'commit-no-answer']) {
      const root = await readyFor(CHOICES[name]);
      root.journal.mode = [mode];
      const button = CHOICES[name].button(root);
      await press(root, button);
      assert.deepStrictEqual(errorIn(root).map((note) => note.textContent), [root.unsettled('unconfirmed')], `${name}, ${mode}`);
      assert.ok(live(button.closest('[data-curation-item]')));
      root.question.yes = true;
      await press(root, button);
      assert.ok(CHOICES[name].made(root), `${name}, ${mode}`);
      assert.strictEqual(root.journal.sent.length, 2);
    }
  }
});

asyncTest('a suggestion that left the list some other way is not taken for the choice just made', async () => {
  const merge = (state) => ({ kind: 'merge', merge_state: state, operation: { source_id: 'spk_jordan_v' } });
  const cases = [
    // Merged elsewhere, while the owner keeps the two apart.
    ['speaker names kept separate', (kept) => { kept.history.spk_jordan_vance = [merge('open')]; kept.state.speaker_items = []; }],
    // A merge that was undone, and one that stands without the name.
    ['speaker names merged', (kept) => { kept.history.spk_jordan_vance = [merge('undone')]; kept.state.speaker_items = []; }],
    ['speaker names merged', (kept) => { kept.history.spk_jordan_vance = [merge('open')]; }],
    // Settled elsewhere, not put back.
    ['a name put back to review', (kept) => { kept.state.set_aside_items = kept.state.set_aside_items.filter((item) => item.restore.target !== 'ambiguity'); }],
  ];
  for (const [index, [name, elsewhere]] of cases.entries()) {
    const root = await readyFor(CHOICES[name]);
    elsewhere(root.journal.kept);
    root.journal.mode = ['none'];
    await press(root, CHOICES[name].button(root));
    assert.deepStrictEqual(errorIn(root).map((note) => note.textContent), [root.unsettled('unconfirmed')], `${name} ${index}`);
  }
});

asyncTest('a choice that never left says so and leaves everything on, also on an agent suggestion', async () => {
  const cards = [ACCOUNT, { ...ACCOUNT, id: 's3', status: 'accepted', can_undo: true }];
  const tries = {
    ...CHOICES,
    'a suggestion accepted': { button: (root) => act(cardOf(root, 's1'), 'agent-accept') },
    'a suggestion dismissed': { button: (root) => act(cardOf(root, 's1'), 'agent-dismiss') },
    'a suggestion undone': { button: (root) => act(cardOf(root, 's3'), 'agent-undo') },
  };
  for (const [name, choice] of Object.entries(tries)) {
    const root = await renderWorkspace(stateWithEveryGroup(), { cards });
    await choice.first?.(root);
    root.page.SolWrites.settle = async () => ({ state: 'not_sent' });
    await press(root, choice.button(root));
    assert.deepStrictEqual(errorIn(root).map((note) => note.textContent), [root.unsettled('not_sent')], name);
    assert.ok(live(root), name);
    assert.ok(root.querySelector('.sg-updating') === null, name);
  }
});

// Two stored suggestions behind one row.
const TWINS = {
  ...populatedState,
  facet_items: ['low_light', 'Low light'].map((name) => ({ ...populatedState.facet_items[0], key: name.replace(' ', '_') + (name === 'low_light' ? '' : '_2'), name }))
    .concat({ ...populatedState.facet_items[0], key: 'low-light', name: 'LOW light' }),
};

asyncTest('a row that stands for several suggestions answers each in turn, stops at the first not saved, and asks about what is left', async () => {
  for (const [action, paths] of [['facet-dismiss', ['dismiss', 'dismiss', 'dismiss']], ['facet-accept', ['accept', 'dismiss', 'dismiss']]]) {
    const root = await renderWorkspace(TWINS);
    const item = itemOf(root, 'facet_candidate');
    const asked = item.querySelector('.curation-body').textContent;
    root.journal.mode = [null, 'none'];
    await press(root, act(item, action));
    assert.deepStrictEqual(root.journal.sent.map(({ url, body }) => [url.split('/').pop(), body.name_key]),
      [[paths[0], 'low_light'], ['dismiss', 'Low_light_2']], action);
    assert.deepStrictEqual(errorIn(item).map((note) => note.textContent), [root.unsettled('unconfirmed')]);
    assert.notStrictEqual(item.querySelector('.curation-body').textContent, asked, 'it asks about what is left');
    root.question.yes = true;
    root.journal.mode = null;
    root.journal.sent = [];
    await press(root, act(item, action));
    assert.deepStrictEqual(root.journal.sent.map(({ url, body }) => [url.split('/').pop(), body.name_key]),
      [['dismiss', 'Low_light_2'], ['dismiss', 'low-light']], `${action}: only what was left`);
    const receipt = root.querySelector('[data-facet-receipt]');
    assert.strictEqual(receipt !== null, action === 'facet-dismiss');
    if (!receipt) continue;
    // The undo is for all of them, and is as careful.
    root.journal.mode = [null, 'refuse'];
    root.journal.sent = [];
    await press(root, act(receipt, 'facet-restore'));
    assert.strictEqual(root.journal.sent.length, 2);
    assert.deepStrictEqual(errorIn(receipt).map((note) => note.textContent), ['the journal says why']);
    root.journal.mode = null;
    root.journal.sent = [];
    await press(root, act(receipt, 'facet-restore'));
    assert.deepStrictEqual(root.journal.sent.map(({ body }) => body.name_key), ['Low_light_2', 'low-light']);
    assert.ok(root.querySelector('[data-facet-receipt]') === null);
  }
});

asyncTest('the view opens without waiting for what the agents suggested, which is on its way too', async () => {
  const root = await renderWorkspace(stateWithEveryGroup(), { cards: [] });
  for (const agents of [() => new Promise(() => {}), () => Promise.reject(new Error('it failed'))]) {
    const asked = [];
    let opens = false;
    root.page.SolViews.needs('curation', { pathname: '/app/curation/', search: '' }, (url) => {
      asked.push(url);
      return url.startsWith('/app/curation/api/state') ? Promise.resolve({}) : agents();
    }).then(() => { opens = true; });
    await settle();
    assert.deepStrictEqual([opens, asked.length], [true, 3]);
  }
});

asyncTest('a dismissal whose suggestion has since left the list can still be undone', async () => {
  for (const mode of [null, 'commit-no-answer']) {
    const root = await openFor(CHOICES['a dismissal undone']);
    root.journal.holds = (url) => (url.endsWith('/facet/candidates')
      ? jsonReply(200, { items: root.journal.kept.facets.filter((row) => row.status !== 'open') }) : null);
    Object.assign(root.journal, { mode, sent: [] });
    await press(root, act(root, 'facet-restore'));
    assert.deepStrictEqual([root.journal.sent.length, notes(root).length, root.querySelector('[data-facet-receipt]')], [1, 0, null], mode);
  }
});

asyncTest('a row whose first suggestion turns out to be dismissed makes no facet and dismisses no more, but asks about the rest', async () => {
  const root = await renderWorkspace(TWINS);
  const item = itemOf(root, 'facet_candidate');
  root.journal.mode = 'none';
  await press(root, act(item, 'facet-dismiss'));
  root.journal.commit(root.journal.sent[0].url, root.journal.sent[0].body);
  Object.assign(root.journal, { mode: null, sent: [] });
  await press(root, act(item, 'facet-accept'));
  assert.deepStrictEqual([root.journal.sent.length, item.dataset.nameKey, act(item, 'facet-accept').getAttribute('aria-busy')], [0, 'Low_light_2', null]);
  await press(root, act(item, 'facet-accept'));
  assert.deepStrictEqual(root.journal.sent.map(({ url, body }) => [url.split('/').pop(), body.name_key]), [['accept', 'Low_light_2'], ['dismiss', 'low-light']]);
});

asyncTest('a row that stands for several suggestions stops at a lock, also when it is over before the next one goes', async () => {
  for (const mode of ['late', 'commit-400']) {
    const root = await renderWorkspace(TWINS);
    const looks = [];
    let hold = mode !== 'late';
    root.journal.holds = (url) => (hold && url.endsWith('/facet/candidates')
      ? new Promise((resolve) => { looks.push(() => resolve(jsonReply(200, root.journal.read(url)))); }) : null);
    root.journal.mode = [mode];
    await press(root, act(itemOf(root, 'facet_candidate'), 'facet-dismiss'));
    await root.lock();
    root.journal.late.forEach((answer) => answer());
    await settle();
    await root.unlock();
    hold = false;
    looks.forEach((answer) => answer());
    await settle();
    await settle();
    assert.deepStrictEqual(root.journal.sent.map(({ body }) => body.name_key), ['low_light'], mode);
  }
});

// ---- drawing again

const ACCOUNT = {
  id: 's1', kind: 'what_happened', status: 'pending', agent: { source: 'abcd1234', label: 'helper' }, basis: 'owner_said',
  reason: 'it said so', created_at: '2026-05-10T10:00:00Z', editable: true, now: 'as it was', impact: {},
  change_parts: { text: "the agent's words" }, place: { kind: 'activity', title: 'Lunch', day: '20260510' },
};
const A_NAME = {
  ...ACCOUNT, kind: 'name', change_parts: { from: 'Ana', to: 'Anna', mode: 'replace' }, place: { kind: 'entity', entity_id: 'ana', title: 'Ana' },
};
const SAME_PERSON = {
  ...ACCOUNT, id: 's2', kind: 'same_person', editable: false, value: { keep_id: 'p1' },
  change_parts: { keep_id: 'p1', people: [{ id: 'p1', name: 'Ana' }, { id: 'p2', name: 'Anna' }] }, place: {},
};
asyncTest('a suggestion about an entity says what it is as the journal\'s other pages do', async () => {
  const card = { ...A_NAME, place: { kind: 'entity', entity_id: 'acme', name: 'Acme', type: 'Company' } };
  const root = await renderWorkspace(stateWithEveryGroup(), { cards: [card] });
  const place = cardOf(root, 's1').querySelector('.sg-place').textContent;
  assert.ok(place.includes('Acme') && place.includes(root.page.JournalFormat.entityType('Company')), place);
  assert.ok(!place.includes('Company'), place);
});
const TWO_FAMILIES = {
  candidate_ids: ['alex-smith'], revision: 'r2', candidates: [{ id: 'alex-smith', name: 'Alex Smith' }],
  members: ['alex', 'al', 'lex'].map((query) => ({
    ambiguity_id: `amb-${query}`, normalized_query: query, query, occurrence_count: 1, scope: { kind: 'journal' }, origins: [],
  })),
};
const cardOf = (root, id) => root.querySelector(`[data-suggestion-id="${id}"]`);

asyncTest("a redraw keeps what is typed, picked, open and playing, the keyboard, and an undo", async () => {
  const state = stateWithEveryGroup();
  state.ambiguity_groups.push(TWO_FAMILIES);
  const [pair] = state.speaker_candidate_pair_items;
  state.speaker_candidate_pair_items = [{ ...pair, evidence: { ...pair.evidence, source_samples: PAIR_SAMPLES } }];
  const root = await renderWorkspace(state, { cards: [ACCOUNT, SAME_PERSON] });
  await press(root, act(itemOf(root, 'facet_candidate'), 'facet-dismiss'));
  await press(root, act(itemOf(root, 'speaker_name_variant'), 'speaker-preview'));
  await press(root, act(itemOf(root, 'speaker_candidate_pair'), 'speaker-pair-accept'));
  await press(root, act(itemOf(root, 'speaker_candidate_pair'), 'pair-sample-listen'));
  const playing = root.querySelector('audio');
  const group = root.querySelectorAll('[data-kind="ambiguity_group"]')[1];
  const box = group.querySelectorAll('input')[1];
  box.checked = true;
  change(root, box);
  const pick = cardOf(root, 's2').querySelectorAll('input')[1];
  pick.checked = true;
  change(root, pick);
  await press(root, act(cardOf(root, 's1'), 'agent-edit'));
  const typed = root.querySelector('[data-agent-edit-value]');
  typed.value = "the owner's words";
  typed.setSelectionRange(4, 9);
  // Another answer has the page read again, and the owner types on meanwhile.
  root.journal.mode = 'late';
  await press(root, act(itemOf(root, 'entity_ambiguity_set_aside'), 'review-restore'));
  typed.focus();
  root.journal.late.forEach((answer) => answer());
  await settle();
  assert.ok(itemOf(root, 'entity_ambiguity_set_aside') === null, 'it was drawn again');
  assert.ok(typed.isConnected && root.page.document.activeElement === typed);
  assert.deepStrictEqual([typed.value, typed.selectionStart, typed.selectionEnd], ["the owner's words", 4, 9]);
  assert.ok(playing.isConnected, 'the recording is the same one');
  assert.ok(!root.querySelector('[data-pair-confirm]').hidden);
  assert.ok(!itemOf(root, 'speaker_name_variant').querySelector('.curation-preview').hidden);
  const ticks = root.querySelectorAll('[data-kind="ambiguity_group"]')[1].querySelectorAll('input').map((one) => one.checked);
  assert.deepStrictEqual(ticks, [false, true, false]);
  assert.deepStrictEqual(cardOf(root, 's2').querySelectorAll('input').map((one) => [one.value, one.checked]).filter(([, on]) => on), [['p2', true]]);
  assert.ok(act(root.querySelector('[data-facet-receipt]'), 'facet-restore'));
});

const tick = (root, box, on = true) => {
  box.checked = on;
  change(root, box);
};
const clarify = (candidates, members) => ({
  ...populatedState,
  ambiguity_groups: [{
    candidate_ids: candidates.map((one) => one.id),
    revision: 'r1',
    candidates,
    members: members.map(([ambiguity_id, query]) => ({
      ambiguity_id, normalized_query: query, query, occurrence_count: 1, scope: { kind: 'facet', facet: 'work' },
      origins: [{ day: '20260510', facet: 'work' }],
    })),
  }],
});
const [ALEX, OTHER] = [{ id: 'alex-smith', name: 'Alex Smith', type: 'Person' }, { id: 'alex-jones', name: 'Alex Jones', type: 'Person' }];
// The answers on a card that no fold hides.
const inSight = (card, name) => card.querySelectorAll(`[data-action="${name}"]`).filter((button) => button.closest('.curation-origin-details') === null);

asyncTest('names with different eligible matches are answered separately with the original revision', async () => {
  const state = clarify([ALEX, { ...OTHER, excluded_members: ['a1'] }], [['a1', 'alex'], ['a2', 'al']]);
  const root = await renderWorkspace(state);
  const card = itemOf(root, 'ambiguity_group');
  assert.strictEqual(inSight(card, 'ambiguity-group-resolve').length, 1);
  assert.strictEqual(card.querySelectorAll('a[data-look="person"]').length, 1);
  await press(root, act(card, 'ambiguity-group-resolve'));
  assert.deepStrictEqual(root.journal.sent[0].body, { entity_id: ALEX.id, member_ids: ['a1'], revision: 'r1' });
  assert.strictEqual(inSight(itemOf(root, 'ambiguity_group'), 'ambiguity-group-resolve').length, 2);
});

asyncTest('when all matches are gone, only the ticked names are dismissed', async () => {
  const state = clarify([ALEX, OTHER], [['a1', 'alex'], ['a2', 'al']]);
  state.ambiguity_groups[0].candidates = [];
  const root = await renderWorkspace(state);
  const card = itemOf(root, 'ambiguity_group');
  assert.strictEqual(inSight(card, 'ambiguity-group-resolve').length, 0);
  const dismiss = act(card, 'ambiguity-dismiss');
  assert.ok(dismiss.disabled);
  tick(root, card.querySelector('input[data-action="ambiguity-family-select"]'));
  assert.ok(!dismiss.disabled);
  await press(root, dismiss);
  assert.deepStrictEqual(root.journal.sent.map(({ url }) => url), ['/app/entities/api/ambiguities/a1/dismiss']);
});

asyncTest('a card about names asks what its matches call for, says "person" only of one, and folds only where the names came up', async () => {
  for (const [candidates, members, id, args, answers] of [
    [[ALEX], [['a1', 'alex']], 'same.person', { ambiguous_name: 'alex', candidate_name: 'Alex Smith' }, 1],
    [[{ ...ALEX, type: 'Company' }], [['a1', 'alex']], 'same', { ambiguous_name: 'alex', candidate_name: 'Alex Smith' }, 1],
    [[{ id: 'alex-smith', name: 'Alex Smith' }], [['a1', 'alex']], 'same', { ambiguous_name: 'alex', candidate_name: 'Alex Smith' }, 1],
    [[ALEX, OTHER], [['a1', 'alex']], 'question', { ambiguous_name: 'alex' }, 2],
    [[ALEX], [['a1', 'alex'], ['a2', 'al']], 'which.names', { candidate_name: 'Alex Smith' }, 1],
    [[ALEX, OTHER], [['a1', 'alex'], ['a2', 'al']], 'which.ticked', {}, 2],
  ]) {
    const root = await renderWorkspace(clarify(candidates, members));
    const card = itemOf(root, 'ambiguity_group');
    const asked = root.page.JournalI18n.render(`journal.window.facets.curation.ambiguity.${id}`, Object.entries(args));
    assert.strictEqual(card.querySelector('.curation-body').textContent, asked);
    assert.deepStrictEqual([inSight(card, 'ambiguity-group-resolve').length, inSight(card, 'ambiguity-dismiss').length], [answers, 1], id);
    assert.strictEqual(card.querySelectorAll('input').length, members.length > 1 ? members.length : 0, id);
    const folds = card.querySelectorAll('details');
    assert.deepStrictEqual([folds.length, folds[0].open, folds[0].querySelectorAll('a').length], [1, false, members.length], id);
  }
});

asyncTest('a yes answers every question a name stands for at once, and a no each in turn, the rest again after one that failed', async () => {
  const asked = clarify([ALEX, OTHER], [['a1', 'alex'], ['a2', 'alex'], ['a3', 'alex']]);
  asked.ambiguity_groups[0].candidates = [ALEX];
  let root = await renderWorkspace(asked);
  await press(root, act(itemOf(root, 'ambiguity_group'), 'ambiguity-group-resolve'));
  assert.deepStrictEqual(root.journal.sent.map(({ body }) => body), [{ entity_id: 'alex-smith', member_ids: ['a1', 'a2', 'a3'], revision: 'r1' }]);
  assert.ok(itemOf(root, 'ambiguity_group') === null);

  root = await renderWorkspace(asked);
  const sentTo = () => root.journal.sent.splice(0).map(({ url }) => url.split('/').at(-2));
  const card = itemOf(root, 'ambiguity_group');
  root.journal.mode = [null, 'none'];
  await press(root, act(card, 'ambiguity-dismiss'));
  assert.deepStrictEqual([sentTo(), errorIn(card).map((note) => note.textContent)], [['a1', 'a2'], [root.unsettled('unconfirmed')]]);
  root.question.yes = true;
  root.journal.mode = null;
  await press(root, act(card, 'ambiguity-dismiss'));
  assert.deepStrictEqual(sentTo(), ['a2', 'a3']);
  assert.ok(itemOf(root, 'ambiguity_group') === null);
  assert.deepStrictEqual(root.journal.kept.ambiguities.map((row) => row.status), ['dismissed', 'dismissed', 'dismissed']);
});

asyncTest('of several names only the ticked ones are answered, and the others stay to be asked about', async () => {
  const root = await renderWorkspace(clarify([ALEX], [['a1', 'alex'], ['a2', 'al'], ['a3', 'lex']]));
  const statuses = () => root.journal.kept.ambiguities.map((row) => row.status);
  let card = itemOf(root, 'ambiguity_group');
  const off = () => ['ambiguity-group-resolve', 'ambiguity-dismiss'].map((name) => act(card, name).disabled);
  assert.deepStrictEqual(off(), [true, false], 'nothing to save yet');
  tick(root, card.querySelectorAll('input')[1]);
  assert.deepStrictEqual(off(), [false, true], 'one of them is, so "none of these" is off');
  await press(root, act(card, 'ambiguity-group-resolve'));
  assert.deepStrictEqual(root.journal.sent[0].body.member_ids, ['a2']);
  assert.deepStrictEqual(statuses(), ['open', 'resolved', 'open']);
  card = itemOf(root, 'ambiguity_group');
  assert.strictEqual(card.querySelectorAll('input').length, 2, 'the rest are still asked about');

  // None of the rest: each is told to the journal, and one that is leaves.
  root.journal.mode = [null, 'refuse'];
  await press(root, act(card, 'ambiguity-dismiss'));
  assert.deepStrictEqual([statuses(), card.querySelectorAll('input').length, errorIn(card).length], [['dismissed', 'resolved', 'open'], 1, 1]);
  root.journal.mode = null;
  await press(root, act(card, 'ambiguity-dismiss'));
  assert.deepStrictEqual(statuses(), ['dismissed', 'resolved', 'dismissed']);
  assert.ok(itemOf(root, 'ambiguity_group') === null);
});

asyncTest('several names with several matches: every answer is about the ticked names', async () => {
  const root = await renderWorkspace(clarify([ALEX, OTHER], [['a1', 'alex'], ['a2', 'al']]));
  const card = itemOf(root, 'ambiguity_group');
  const buttons = card.querySelectorAll('button');
  assert.ok(buttons.length === 3 && buttons.every((button) => button.disabled));
  tick(root, card.querySelectorAll('input')[0]);
  assert.ok(buttons.every((button) => !button.disabled));
  await press(root, act(card, 'ambiguity-dismiss'));
  assert.deepStrictEqual(root.journal.kept.ambiguities.map((row) => row.status), ['dismissed', 'open']);
  await press(root, act(itemOf(root, 'ambiguity_group'), 'ambiguity-group-resolve'));
  assert.deepStrictEqual(root.journal.kept.ambiguities.map((row) => row.status), ['dismissed', 'resolved'], 'one name is left, so it is asked plainly');
});

asyncTest('ticks come along when their group is drawn anew', async () => {
  const root = await renderWorkspace({ ...populatedState, ambiguity_groups: [TWO_FAMILIES] });
  const group = itemOf(root, 'ambiguity_group');
  tick(root, group.querySelectorAll('input')[2]);
  // Another of its names, answered elsewhere, changes the group.
  root.journal.commit('/app/entities/api/ambiguities/amb-alex/dismiss', {});
  await root.comeBack();
  const now = itemOf(root, 'ambiguity_group');
  assert.ok(!group.isConnected && now !== null);
  assert.deepStrictEqual(now.querySelectorAll('input').map((one) => one.checked), [false, true]);
  assert.strictEqual(act(now, 'ambiguity-group-resolve').disabled, false);
});

asyncTest('of two reads that overlap, an older one never draws over a newer, and none brings back an answered suggestion', async () => {
  const root = await renderWorkspace(stateWithEveryGroup());
  const held = [];
  root.journal.holds = (url) => {
    if (!url.startsWith('/app/curation/api/state') || held.length > 1) return null;
    const body = root.journal.read(url);
    return new Promise((resolve) => { held.push(() => resolve(jsonReply(200, body))); });
  };
  await press(root, act(itemOf(root, 'entity_ambiguity_set_aside'), 'review-restore'));
  await press(root, act(itemOf(root, 'entity_merge_set_aside'), 'review-restore'));
  assert.strictEqual(held.length, 2);
  // Answered while both are out, so neither read knows.
  await press(root, act(itemOf(root, 'speaker_name_variant'), 'speaker-dismiss'));
  held[1]();
  await settle();
  held[0]();
  await settle();
  for (const kind of ['entity_ambiguity_set_aside', 'entity_merge_set_aside', 'speaker_name_variant']) assert.ok(itemOf(root, kind) === null, kind);

  // A page that couldn't be loaded is loaded again once, however often it is asked.
  const waiting = [];
  let down = true;
  const late = await renderWorkspace(stateWithEveryGroup(), {
    holds(url) {
      if (!url.startsWith('/app/curation/api/state')) return null;
      if (down) return jsonReply(500, { error: 'no' });
      const body = late.journal.read(url);
      return new Promise((resolve) => { waiting.push(() => resolve(jsonReply(200, body))); });
    },
  });
  down = false;
  await late.comeBack();
  await late.comeBack();
  await late.connects();
  assert.strictEqual(waiting.length, 1);
  waiting[0]();
  await settle();
  assert.ok(itemOf(late, 'speaker_name_variant') !== null);
});

asyncTest('"show more" passes over nothing after an answer nobody can vouch for, repeats nothing, and stays through a redraw', async () => {
  const [pair] = populatedState.speaker_candidate_pair_items;
  const many = Array.from({ length: 45 }, (_, index) => ({ ...pair, key: `pair-${index}` }));
  const root = await renderWorkspace({
    ...populatedState, set_aside_items: stateWithEveryGroup().set_aside_items, speaker_candidate_pair_items: many, totals: { pair: 45, set_aside: 2 },
  });
  const keys = () => root.querySelectorAll('[data-kind="speaker_candidate_pair"]').map((item) => item.dataset.key);
  assert.strictEqual(keys().length, 20);
  // Saved, though no read can say so either.
  root.journal.mode = ['commit-no-answer'];
  root.journal.holds = (url) => (url.includes('group=pair') ? Promise.reject(new TypeError('Failed to fetch')) : null);
  await press(root, act(itemOf(root, 'speaker_candidate_pair'), 'speaker-pair-dismiss'));
  await root.limitsPass();
  assert.strictEqual(errorIn(root).length, 1);
  root.journal.holds = null;
  await press(root, act(root, 'curation-load-more'));
  assert.deepStrictEqual(keys(), many.slice(0, 40).map((one) => one.key));
  await press(root, act(itemOf(root, 'entity_ambiguity_set_aside'), 'review-restore'));
  assert.deepStrictEqual(keys(), many.slice(1, 41).map((one) => one.key), 'as many as were brought');
  // One suggested meanwhile comes first, and moves the rest along.
  root.journal.kept.state.speaker_candidate_pair_items.unshift({ ...pair, key: 'pair-new' });
  await press(root, act(root, 'curation-load-more'));
  assert.deepStrictEqual(keys(), many.slice(1).map((one) => one.key));
  assert.ok(act(root, 'curation-load-more') === null);
});

asyncTest('a first load that got no answer is made again when the page is used again', async () => {
  let down = true;
  const root = await renderWorkspace(populatedState, { holds: () => (down ? jsonReply(500, { error: 'no' }) : null) });
  assert.ok(root.querySelector('.surface-error') !== null);
  down = false;
  await root.comeBack();
  assert.strictEqual(root.querySelectorAll('[data-kind="facet_candidate"]').length, 2);
  // And then once on each return, as it may have changed elsewhere.
  const reads = root.journal.reads.length;
  root.journal.kept.state.speaker_items = [];
  await root.comeBack();
  assert.strictEqual(root.journal.reads.length, reads + 1);
  assert.ok(itemOf(root, 'speaker_name_variant') === null);
});

asyncTest('a first load that failed is made again when the live stream connects', async () => {
  let down = true;
  const root = await renderWorkspace(populatedState, { holds: () => (down ? jsonReply(500, { error: 'no' }) : null) });
  assert.ok(root.querySelector('.surface-error') !== null);
  down = false;
  await root.connects();
  assert.strictEqual(root.querySelectorAll('[data-kind="facet_candidate"]').length, 2);
  const reads = root.journal.reads.length;
  await root.connects();
  assert.strictEqual(root.journal.reads.length, reads, 'one that is drawn is not read again for it');
});

// ---- what agents suggested

const AGENT_CHOICES = {
  accept: { button: (root) => act(cardOf(root, 's1'), 'agent-accept'), status: 'accepted', unsure: 'journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2', failed: 'journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing' },
  dismiss: { button: (root) => act(cardOf(root, 's1'), 'agent-dismiss'), status: 'dismissed', unsure: 'journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so', failed: 'journal.window.facets.curation.window.explanation.that.didn.t.go.through.try' },
  undo: {
    first: (root) => press(root, act(cardOf(root, 's1'), 'agent-accept')),
    button: (root) => act(cardOf(root, 's1'), 'agent-undo'), status: 'undone', unsure: 'journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so', failed: 'journal.window.facets.curation.window.explanation.that.didn.t.go.through.try',
  },
};

asyncTest("a choice on an agent's suggestion: made with its reply lost, it is shown made; not made, the card is back and says so", async () => {
  for (const [name, choice] of Object.entries(AGENT_CHOICES)) {
    const opened = async () => {
      const root = await renderWorkspace(populatedState, { cards: [ACCOUNT] });
      await choice.first?.(root);
      Object.assign(root.journal, { sent: [], commits: 0 });
      return root;
    };
    let receipt = null;
    for (const mode of [null, 'commit-500', 'commit-cut', 'commit-no-answer']) {
      const root = await opened();
      root.journal.mode = [mode];
      await press(root, choice.button(root));
      assert.strictEqual(root.journal.kept.cards[0].status, choice.status);
      const text = root.querySelector('.sg-receipt p').textContent;
      receipt ??= text;
      assert.strictEqual(text, receipt, `${name}, ${mode}`);
      assert.deepStrictEqual([root.journal.sent.length, root.journal.commits, errorIn(root).length], [1, 1, 0], `${name}, ${mode}`);
    }
    for (const [mode, said, sent] of [['none', choice.unsure, 1], ['refuse', choice.failed, 2]]) {
      const root = await opened();
      root.journal.mode = mode;
      root.journal.refusal = [404, { error: 'suggestion_not_found', reason_code: 'suggestion_not_found' }];
      for (let i = 0; i < 2; i += 1) {
        await press(root, choice.button(root));
        assert.deepStrictEqual(errorIn(cardOf(root, 's1')).map((note) => note.textContent), [root.page.JournalI18n.render(said)], `${name}, ${mode}`);
        assert.strictEqual(choice.button(root).disabled, false);
      }
      assert.strictEqual(root.journal.sent.length, sent, `${name}, ${mode}`);
    }
  }
});

asyncTest("a refused or unanswered accept brings back the owner's words and pick, not the agent's", async () => {
  for (const mode of ['none', 'refuse']) {
    const root = await renderWorkspace(populatedState, { cards: [ACCOUNT, SAME_PERSON] });
    root.journal.refusal = [409, { error: 'entity_busy', reason_code: 'entity_busy' }];
    await press(root, act(cardOf(root, 's1'), 'agent-edit'));
    const form = root.querySelector('[data-agent-edit-form]');
    form.querySelector('[data-agent-edit-value]').value = "the owner's words";
    const submit = async () => {
      root.listeners.submit.forEach((listener) => listener({ type: 'submit', target: root.querySelector('[data-agent-edit-form]'), preventDefault() {} }));
      await settle();
    };
    root.journal.mode = mode;
    await submit();
    assert.strictEqual(root.querySelector('[data-agent-edit-value]').value, "the owner's words", mode);
    const pick = cardOf(root, 's2').querySelectorAll('input')[1];
    pick.checked = true;
    change(root, pick);
    await press(root, act(cardOf(root, 's2'), 'agent-accept'));
    assert.deepStrictEqual(cardOf(root, 's2').querySelectorAll('input').filter((one) => one.checked && one.value === 'p2').length, 1, mode);
    root.question.yes = true;
    root.journal.mode = null;
    root.journal.sent = [];
    await submit();
    await press(root, act(cardOf(root, 's2'), 'agent-accept'));
    assert.deepStrictEqual(root.journal.sent.map(({ body }) => body.value), [{ text: "the owner's words" }, { keep_id: 'p2' }], mode);
  }
});

asyncTest("an agent's suggestion answered elsewhere is drawn as the journal has it", async () => {
  const root = await renderWorkspace(populatedState, { cards: [ACCOUNT] });
  root.journal.kept.cards[0].status = 'dismissed';
  root.journal.mode = 'refuse';
  root.journal.refusal = [409, { error: 'not_pending', reason_code: 'not_pending' }];
  await press(root, act(cardOf(root, 's1'), 'agent-accept'));
  assert.ok(root.querySelector('.sg-card') === null);
  assert.strictEqual(root.querySelectorAll('.sg-earlier li').length, 1);
});

asyncTest("a read of the agents' suggestions that got no answer keeps the ones on the page; the first says so and is made again", async () => {
  const agents = (url) => url.startsWith('/app/agents/api/suggestions');
  const root = await renderWorkspace(stateWithEveryGroup(), { cards: [ACCOUNT] });
  root.journal.holds = (url) => (agents(url) ? Promise.reject(new TypeError('Failed to fetch')) : null);
  await press(root, act(itemOf(root, 'entity_ambiguity_set_aside'), 'review-restore'));
  assert.ok(cardOf(root, 's1') !== null);
  let down = true;
  const first = await renderWorkspace(stateWithEveryGroup(), { cards: [ACCOUNT], holds: (url) => (down && agents(url) ? Promise.reject(new TypeError('Failed to fetch')) : null) });
  assert.ok(act(first, 'agent-reload') !== null && cardOf(first, 's1') === null);
  down = false;
  await first.comeBack();
  assert.ok(cardOf(first, 's1') !== null);
});

// ---- one agent's suggestions, or everyone's

const FROM_ONE = '?agent=abcd1234';
const OF_ANOTHER = { ...ACCOUNT, id: 's3', agent: { source: 'efgh5678', label: 'another' } };
const ofAgents = (options) => renderWorkspace(populatedState, { cards: [ACCOUNT, OF_ANOTHER], ...options });
// What the page shows: its address, whose cards, whether it says it's one
// agent's, and how many it says wait.
const shownAgents = (root) => {
  const group = root.querySelector('[data-review-group="agents"]');
  return {
    search: root.page.location.search,
    cards: group.querySelectorAll('[data-agent-suggestion]').map((node) => node.dataset.suggestionId),
    filtered: group.querySelector('[data-agent-show-all]') !== null,
    count: group.querySelector('[data-group-count]').textContent.replace(/\D/g, ''),
  };
};
const ONE = { search: FROM_ONE, cards: ['s1'], filtered: true, count: '1' };
const EVERYONE = { search: '', cards: ['s1', 's3'], filtered: false, count: '2' };
const showAll = (root) => press(root, root.querySelector('[data-agent-show-all]'));

test('the fragment declares the view contract and its first reads', () => {
  assert.ok(workspaceHtml.includes('<!-- view-contract -->'));
  assert.ok(/<!-- first-read: \/app\/curation\/ -> \/app\/curation\/api\/state\?/.test(workspaceHtml));
});

asyncTest("every agent's suggestions, and a back to one agent's, are shown without leaving the page", async () => {
  const root = await ofAgents({ search: FROM_ONE });
  assert.deepStrictEqual(shownAgents(root), ONE);
  await showAll(root);
  assert.deepStrictEqual(shownAgents(root), EVERYONE);
  assert.strictEqual(root.page.document.activeElement.tagName, 'SUMMARY', 'the link is gone, and the keyboard stays with its group');
  await root.goBack();
  assert.deepStrictEqual(shownAgents(root), ONE);
  await root.menu('/app/curation/');
  assert.deepStrictEqual(shownAgents(root), EVERYONE, 'as a link from outside the view does');
  assert.deepStrictEqual(root.loaded, [], 'no page is loaded');
});

asyncTest('a press that opens a new tab, and a link that leaves the view, are left alone', async () => {
  const root = await ofAgents({ search: FROM_ONE });
  await root.click(root.querySelector('[data-agent-show-all]'), { metaKey: true });
  assert.deepStrictEqual(shownAgents(root), ONE);
  await root.menu('/app/memories/');
  assert.deepStrictEqual([root.loaded.map((url) => new URL(url).pathname), shownAgents(root)], [['/app/memories/'], ONE]);
});

for (const [how, go, before, after] of [
  ['show all', showAll, ONE, EVERYONE],
  ['a back', (root) => root.goBack(), EVERYONE, ONE],
]) {
  asyncTest(`${how} that can't be read leaves the list, its line, its count and its address as they were`, async () => {
    const root = await ofAgents({ search: FROM_ONE });
    if (before === EVERYONE) await showAll(root);
    root.journal.holds = (url) => (url.startsWith('/app/agents/') ? Promise.reject(new TypeError('Failed to fetch')) : null);
    await go(root);
    assert.deepStrictEqual(shownAgents(root), before);
    root.journal.holds = null;
    await root.comeBack();
    assert.deepStrictEqual(shownAgents(root), before, 'a read of the page keeps to the list that is shown');
    if (before === ONE) await showAll(root);
    else await root.menu(`/app/curation/${FROM_ONE}`);
    assert.deepStrictEqual(shownAgents(root), after);
  });
}

asyncTest("a read of one agent's list that comes after show all isn't shown as everyone's", async () => {
  const root = await ofAgents({ search: FROM_ONE });
  const waiting = [];
  root.journal.holds = (url) => (url.includes('agent=abcd1234') ? new Promise((resolve) => {
    waiting.push(() => resolve(jsonReply(200, root.journal.read(url))));
  }) : null);
  await root.comeBack();
  assert.strictEqual(waiting.length, 2);
  await showAll(root);
  assert.deepStrictEqual(shownAgents(root), EVERYONE);
  waiting.forEach((go) => go());
  await settle();
  assert.deepStrictEqual(shownAgents(root), EVERYONE);
});

asyncTest('show all draws only the agents group again, and a back leaves out what was said of another agent', async () => {
  const root = await renderWorkspace(stateWithEveryGroup(), { cards: [ACCOUNT, OF_ANOTHER], search: FROM_ONE });
  const other = itemOf(root, 'facet_candidate');
  await showAll(root);
  assert.ok(itemOf(root, 'facet_candidate') === other, 'only the agents group is drawn again');
  await press(root, act(cardOf(root, 's3'), 'agent-dismiss'));
  await root.goBack();
  assert.deepStrictEqual(shownAgents(root), ONE, "another agent's receipt isn't among this one's");
});

asyncTest('a view that was left draws and hears nothing, and a later visit starts afresh', async () => {
  const root = await renderWorkspace(stateWithEveryGroup(), { cards: [ACCOUNT, SAME_PERSON] });
  const pick = cardOf(root, 's2').querySelectorAll('input')[1];
  pick.checked = true;
  change(root, pick);
  root.journal.mode = 'held';
  await press(root, act(itemOf(root, 'facet_candidate'), 'facet-dismiss'));
  await root.leave();
  const left = root.outerHTML;
  const reads = root.journal.reads.length;
  root.journal.late.forEach((answer) => answer());
  await root.comeBack();
  await root.lock();
  await root.unlock();
  assert.ok(root.outerHTML === left, 'nothing is drawn');
  assert.strictEqual(root.journal.reads.length, reads, 'and nothing read');
  root.journal.mode = null;
  await root.arrive();
  assert.strictEqual(root.querySelectorAll('[data-kind="facet_candidate"]').length, 1, 'what was answered on the way out is answered');
  assert.deepStrictEqual(cardOf(root, 's2').querySelectorAll('input').map((one) => one.checked), [true, false]);
  await press(root, act(itemOf(root, 'facet_candidate'), 'facet-dismiss'));
  assert.ok(itemOf(root, 'facet_candidate') === null, 'one press is one answer');
  assert.strictEqual(root.journal.sent.length, 2);
});

asyncTest('a change the journal makes only after the owner is back is shown at the next return, and made once', async () => {
  const root = await renderWorkspace(stateWithEveryGroup());
  const waiting = () => root.querySelectorAll('[data-kind="facet_candidate"]').length;
  const before = waiting();
  root.journal.mode = 'late';
  await press(root, act(itemOf(root, 'facet_candidate'), 'facet-dismiss'));
  await root.leave();
  await root.arrive();
  assert.strictEqual(waiting(), before, 'the journal still has it open');
  root.journal.late.forEach((answer) => answer());
  await settle();
  await root.comeBack();
  assert.strictEqual(waiting(), before - 1);
  assert.deepStrictEqual([root.journal.commits, root.journal.sent.length], [1, 1]);
});

asyncTest('an answer for several that the owner leaves partway says the rest were not sent', async () => {
  const state = stateWithEveryGroup();
  const [group] = state.ambiguity_groups;
  group.members.push({ ...group.members[0], ambiguity_id: 'amb-3' });
  const root = await renderWorkspace(state);
  root.journal.mode = 'held';
  await press(root, act(itemOf(root, 'ambiguity_group'), 'ambiguity-dismiss'));
  assert.strictEqual(root.journal.sent.length, 1);
  await root.leave();
  assert.deepStrictEqual(root.told.map((notice) => notice.title), [root.unsettled('not_sent')]);
  assert.ok(root.told[0].message.includes('Jordan'), root.told[0].message);
  root.journal.late.forEach((answer) => answer());
  await settle();
  assert.strictEqual(root.journal.sent.length, 1);
});

asyncTest("one agent's address, opened before the page could draw, never shows everyone's cards", async () => {
  let failing = (url) => url.startsWith('/app/curation/api/state');
  const root = await ofAgents({ holds: (url) => (failing(url) ? Promise.reject(new TypeError('Failed to fetch')) : null) });
  assert.ok(root.querySelector('.surface-error') !== null);
  failing = (url) => url.includes('agent=abcd1234');
  await root.menu(`/app/curation/${FROM_ONE}`);
  const { cards } = shownAgents(root);
  assert.deepStrictEqual(cards, []);
});

asyncTest('a facet made as the owner leaves is not said to be unsaved for a second spelling of its name', async () => {
  const twin = { ...populatedState.facet_items[0] };
  const spelled = twin.name.toUpperCase() === twin.name ? twin.name.toLowerCase() : twin.name.toUpperCase();
  const root = await renderWorkspace({ ...populatedState, facet_items: [twin, { ...twin, key: `${twin.key}-twin`, name: spelled }] });
  assert.strictEqual(root.querySelectorAll('[data-kind="facet_candidate"]').length, 1, 'one row for both');
  root.journal.mode = 'held';
  await press(root, act(itemOf(root, 'facet_candidate'), 'facet-accept'));
  assert.strictEqual(root.journal.sent.length, 1);
  await root.leave();
  root.journal.late.forEach((answer) => answer());
  await settle();
  assert.deepStrictEqual(root.told, []);
});

// ---- back at the view, and a look without leaving it

const placed = (root, id) => root.querySelectorAll('[data-place]').find((row) => row.dataset.place === id) || null;
const rowsOf = (root, key) => groupOf(root, key).querySelector('.curation-group-items').children.map((row) => row.dataset.place).filter(Boolean);
const GONE = 'journal.window.facets.curation.gone';
const saysGone = (root, row) => row?.matches('[data-answered-card]') && row.textContent.includes(root.page.JournalI18n.render(GONE));
const facetsNamed = (names) => names.map((name, i) => ({
  ...populatedState.facet_items[0], key: name, name, evidence: { count: 90 - i, samples: [{ day: '20260309', segment: '133000_300', title: 'Board meeting', stream: 'desk' }] },
}));
const SEVEN = ['alpha', 'bravo', 'charlie', 'delta', 'echo', 'foxtrot', 'golf'];
// Only these are still waiting, in this order.
const reordered = (kept, names) => {
  const items = facetsNamed(names);
  kept.facets.forEach((row) => {
    const item = items.find((one) => one.key === row.item.key);
    Object.assign(row, item ? { item } : { status: 'dismissed' });
  });
};
const onCard = async (root, id) => { await root.click(placed(root, id).querySelector('.curation-body')); };

asyncTest('back at the view: its groups, folds, ticks and what was brought are as they were, and nothing is sent', async () => {
  const state = stateWithEveryGroup();
  const [group] = state.ambiguity_groups;
  group.members.push({ ...group.members[0], ambiguity_id: 'amb-3', normalized_query: 'jordy', query: 'Jordy' });
  const [pair] = populatedState.speaker_candidate_pair_items;
  const root = await renderWorkspace({
    ...state, facet_items: facetsNamed(SEVEN), speaker_candidate_pair_items: Array.from({ length: 45 }, (_, i) => ({ ...pair, key: `pair-${i}` })), totals: { ...state.totals, pair: 45 },
  });
  for (const key of ['facet', 'ambiguity']) { groupOf(root, key).open = true; groupOf(root, key).listeners.toggle.forEach((fn) => fn()); }
  placed(root, 'facet delta').querySelector('details').open = true;
  const box = itemOf(root, 'ambiguity_group').querySelectorAll('input')[1];
  box.checked = true;
  change(root, box);
  await press(root, act(groupOf(root, 'pair'), 'curation-load-more'));
  const was = root.outerHTML;
  assert.strictEqual(root.save().unfinished, true);
  assert.deepStrictEqual(clone(root.save()), clone(root.save()));
  assert.strictEqual(root.outerHTML, was, 'asking what to keep changes nothing');
  await root.away();
  assert.deepStrictEqual(['agents', 'facet', 'ambiguity', 'pair'].map((key) => Boolean(groupOf(root, key)?.open)), [false, true, true, false]);
  assert.deepStrictEqual(SEVEN.map((name) => Boolean(placed(root, `facet ${name}`).querySelector('details').open)), SEVEN.map((name) => name === 'delta'));
  assert.deepStrictEqual(itemOf(root, 'ambiguity_group').querySelectorAll('input').map((one) => one.checked), [false, true]);
  assert.strictEqual(act(itemOf(root, 'ambiguity_group'), 'ambiguity-group-resolve').disabled, false);
  assert.strictEqual(root.querySelectorAll('[data-kind="speaker_candidate_pair"]').length, 40);
  assert.strictEqual(root.journal.sent.length, 0);
});

asyncTest('a visit that never got to draw the page keeps the ticks, the folds and the card from before it', async () => {
  const state = stateWithEveryGroup();
  const [group] = state.ambiguity_groups;
  group.members.push({ ...group.members[0], ambiguity_id: 'amb-3', normalized_query: 'jordy', query: 'Jordy' });
  let down = false;
  const root = await renderWorkspace({ ...state, facet_items: facetsNamed(SEVEN) }, {
    holds: (url) => (down && url.startsWith('/app/curation/api/state') ? jsonReply(500, { error: 'no' }) : null),
  });
  placed(root, 'facet delta').querySelector('details').open = true;
  const box = itemOf(root, 'ambiguity_group').querySelectorAll('input')[1];
  box.checked = true;
  change(root, box);
  await onCard(root, 'facet delta');
  const kept = ({ state: { open, folds, ticked, at }, unfinished }) => clone({ open, folds, ticked, at, unfinished });
  const before = kept(root.save());
  assert.ok(before.unfinished && before.at.id === 'facet delta');
  down = true;
  for (const trip of ['first', 'second']) {
    await root.away();
    assert.strictEqual(itemOf(root, 'ambiguity_group'), null, trip);
    assert.deepStrictEqual(kept(root.save()), before, trip);
  }
  down = false;
  await root.away((journal) => { reordered(journal, ['golf', 'alpha', 'bravo', 'charlie', 'echo', 'foxtrot']); });
  assert.deepStrictEqual(itemOf(root, 'ambiguity_group').querySelectorAll('input').map((one) => one.checked), [false, true]);
  assert.ok(saysGone(root, placed(root, 'facet delta')), 'and the card is still looked for');
  assert.strictEqual(root.journal.sent.length, 0);
});

asyncTest('the card the owner was at says where it stands, unless the page says no count', async () => {
  const root = await renderWorkspace({ ...populatedState, facet_items: facetsNamed(SEVEN) });
  assert.strictEqual(root.save().position, null, 'no card yet');
  await onCard(root, 'facet delta');
  assert.deepStrictEqual(clone(root.save().position), { at: 4, of: 7 });
  const many = await renderWorkspace({ ...populatedState, facet_items: facetsNamed(Array.from({ length: 30 }, (_, i) => `f${i}`)) });
  await onCard(many, 'facet f3');
  assert.strictEqual(many.save().position, null);
});

asyncTest('a card that was answered elsewhere says it is gone, in its place, and sends nothing', async () => {
  const root = await renderWorkspace({ ...populatedState, facet_items: facetsNamed(SEVEN) });
  await onCard(root, 'facet delta');
  await root.away((kept) => { reordered(kept, ['golf', 'alpha', 'bravo', 'charlie', 'echo', 'foxtrot']); });
  assert.deepStrictEqual(rowsOf(root, 'facet'), ['facet golf', 'facet alpha', 'facet bravo', 'facet charlie', 'facet delta', 'facet echo', 'facet foxtrot']);
  const row = placed(root, 'facet delta');
  assert.ok(saysGone(root, row));
  assert.strictEqual(row.querySelectorAll('button, input').length, 0, 'it can not be answered again');
  assert.strictEqual(root.journal.sent.length, 0);
  // It stays through a redraw, and is not said again on the next visit.
  await root.comeBack();
  assert.ok(saysGone(root, placed(root, 'facet delta')));
  await onCard(root, 'facet echo');
  await root.away();
  assert.strictEqual(placed(root, 'facet delta'), null);
});

asyncTest('the only card of a group, gone meanwhile, is still said to be', async () => {
  const root = await renderWorkspace(stateWithEveryGroup());
  await onCard(root, 'names jordan-vance');
  await root.away((kept) => { kept.state.ambiguity_groups = []; kept.state.totals.ambiguity = 0; });
  assert.deepStrictEqual(rowsOf(root, 'ambiguity'), ['names jordan-vance']);
  assert.ok(saysGone(root, placed(root, 'names jordan-vance')));
});

asyncTest('a card that moved past what was shown is brought, and one that may only be further on is not called gone', async () => {
  const [pair] = populatedState.speaker_candidate_pair_items;
  const pairs = (count, from = 0) => Array.from({ length: count }, (_, i) => ({ ...pair, key: `pair-${i + from}` }));
  const opened = async () => {
    const root = await renderWorkspace({ ...populatedState, speaker_candidate_pair_items: pairs(30), totals: { pair: 30 } });
    await onCard(root, 'pair pair-3');
    return root;
  };
  const shown = (root) => root.querySelectorAll('[data-kind="speaker_candidate_pair"]').length;
  const moved = await opened();
  await moved.away((kept) => { kept.state.speaker_candidate_pair_items = [...pairs(40, 100), ...pairs(30)]; kept.state.totals = { pair: 70 }; });
  assert.ok(placed(moved, 'pair pair-3').matches('[data-curation-item]'));
  assert.strictEqual(shown(moved), 44);
  const gone = await opened();
  await gone.away((kept) => { kept.state.speaker_candidate_pair_items = pairs(60, 100); kept.state.totals = { pair: 60 }; });
  assert.ok(saysGone(gone, placed(gone, 'pair pair-3')));
  assert.strictEqual(shown(gone), 20);
  const unknown = await opened();
  await unknown.away((kept) => { kept.state.speaker_candidate_pair_items = [...pairs(300, 100), ...pairs(30)]; kept.state.totals = { pair: 330 }; });
  assert.strictEqual(placed(unknown, 'pair pair-3'), null);
  assert.strictEqual(shown(unknown), 20);
});

asyncTest('a facet the owner dismissed says so once when they are back, with nothing to undo there', async () => {
  const root = await renderWorkspace({ ...populatedState, facet_items: facetsNamed(SEVEN) });
  await press(root, act(placed(root, 'facet delta'), 'facet-dismiss'));
  const said = placed(root, 'facet delta').querySelector('p').textContent;
  await root.click(placed(root, 'facet delta').querySelector('p'));
  await root.away();
  const row = placed(root, 'facet delta');
  assert.deepStrictEqual([row.textContent.trim(), row.querySelectorAll('button').length], [said, 0]);
  assert.deepStrictEqual(rowsOf(root, 'facet').indexOf('facet delta'), 3);
});

asyncTest('a card the owner answered before leaving says what they chose', async () => {
  const root = await renderWorkspace(stateWithEveryGroup());
  const row = itemOf(root, 'speaker_name_variant');
  const id = row.dataset.place;
  await press(root, act(row, 'speaker-dismiss'));
  const said = placed(root, id).textContent;
  await onCard(root, id);
  await root.away();
  assert.strictEqual(placed(root, id).textContent, said);
  assert.ok(!saysGone(root, placed(root, id)));
  assert.strictEqual(root.journal.sent.length, 1);
});

const typeOn = async (root, id, text) => {
  await press(root, act(cardOf(root, id), 'agent-edit'));
  const field = cardOf(root, id).querySelector('[data-agent-edit-value]');
  field.value = text;
  await root.click(field);
};
const fieldOf = (root, id) => cardOf(root, id)?.querySelector('[data-agent-edit-value]') || null;

asyncTest('each suggestion keeps its own selection when the list changes order', async () => {
  const root = await ofAgents({ cards: [ACCOUNT, { ...A_NAME, id: 's2' }] });
  await typeOn(root, 's1', 'garden plan');
  const first = fieldOf(root, 's1');
  first.setSelectionRange(0, 6, 'backward');
  await typeOn(root, 's2', 'Anna Lee');
  fieldOf(root, 's2').setSelectionRange(4, 4);
  await root.away((kept) => { kept.cards.reverse(); });
  const read = (id) => {
    const field = fieldOf(root, id);
    return [field.value, field.selectionStart, field.selectionEnd, field.selectionDirection];
  };
  assert.notStrictEqual(fieldOf(root, 's1'), first);
  assert.deepStrictEqual(read('s1'), ['garden plan', 0, 6, 'backward']);
  assert.deepStrictEqual(read('s2'), ['Anna Lee', 4, 4, 'none']);
  await press(root, act(cardOf(root, 's2'), 'agent-edit-cancel'));
  await root.away();
  assert.strictEqual(fieldOf(root, 's2'), null);
  assert.deepStrictEqual(read('s1'), ['garden plan', 0, 6, 'backward']);
  assert.strictEqual(root.journal.sent.length, 0);
});

asyncTest("what is typed on an agent's card is there again, or shown when the card is gone, and is never sent", async () => {
  const root = await ofAgents();
  assert.strictEqual(root.save().unfinished, false);
  await typeOn(root, 's1', 'my own words');
  assert.strictEqual(root.save().unfinished, true);
  await root.away();
  assert.strictEqual(fieldOf(root, 's1').value, 'my own words');
  assert.strictEqual(root.save().unfinished, true);
  await root.away((kept) => { kept.cards = kept.cards.filter((card) => card.id !== 's1'); });
  assert.ok(saysGone(root, placed(root, 'agent s1')));
  assert.ok(placed(root, 'agent s1').textContent.includes('my own words'));
  assert.deepStrictEqual(rowsOf(root, 'agents'), ['agent s1', 'agent s3']);
  assert.strictEqual(root.journal.sent.length, 0);
});

asyncTest("the only agent's card, gone meanwhile, still shows what was typed on it, also after a redraw", async () => {
  for (const typed of ['my own words', '']) {
    const root = await ofAgents();
    if (typed) await typeOn(root, 's1', typed);
    else await root.click(cardOf(root, 's1'));
    await root.away((kept) => { kept.cards = []; });
    for (const _ of [0, 1]) {
      assert.deepStrictEqual(rowsOf(root, 'agents'), ['agent s1']);
      assert.ok(saysGone(root, placed(root, 'agent s1')));
      assert.ok(placed(root, 'agent s1').textContent.includes(typed));
      await root.comeBack();
    }
    assert.strictEqual(root.journal.sent.length, 0);
  }
  const root = await ofAgents();
  await root.away((kept) => { kept.cards = []; });
  assert.ok(!root.querySelector('[data-review-group="agents"]'), 'with nothing to say there is no group');
});

// Words that can't be sent from where they were typed.
const keptWords = (root, id) => placed(root, `agent ${id}`)?.querySelector('[data-kept-words]')?.dataset.keptWords || null;
// What the view gives the shell to keep of it.
const typedOf = (root) => clone(root.save()).state.agents.typed.map((one) => one.text);
const gone = (id) => (kept) => { kept.cards = kept.cards.filter((card) => card.id !== id); };
const noted = (id, how) => (kept) => { Object.assign(kept.cards.find((card) => card.id === id), how); };
const onDiscard = (root) => root.page.document.activeElement?.dataset?.action === 'words-discard';
// The two ways the list is read again: on a return, and on the page as it stands.
const READ_AGAIN = {
  'after a trip': (root, meanwhile) => root.away(meanwhile),
  'in place': async (root, meanwhile) => { meanwhile(root.journal.kept); await root.comeBack(); },
};

for (const [how, again] of Object.entries(READ_AGAIN)) {
  asyncTest(`words typed on a card that has gone stay the owner's through every trip, until they are put away: ${how}`, async () => {
    const root = await ofAgents();
    await typeOn(root, 's1', 'my own words');
    fieldOf(root, 's1').focus();
    await again(root, gone('s1'));
    for (const _ of [0, 1, 2]) {
      assert.ok(!onDiscard(root), 'the next key typed drops nothing');
      assert.deepStrictEqual([keptWords(root, 's1'), fieldOf(root, 's1'), root.save().unfinished], ['my own words', null, true]);
      assert.deepStrictEqual(rowsOf(root, 'agents'), ['agent s1', 'agent s3'], 'where the card was');
      await again(root, () => {});
    }
    await press(root, placed(root, 'agent s1').querySelector('[data-action="words-discard"]'));
    assert.deepStrictEqual([placed(root, 'agent s1'), root.save().unfinished], [null, false]);
    assert.ok(root.page.document.activeElement !== root.page.document.body);
    await root.away();
    assert.ok(!placed(root, 'agent s1'));
    assert.strictEqual(root.journal.sent.length, 0);
  });

  for (const card of [ACCOUNT, A_NAME]) asyncTest(`words typed on a card that is out of date are shown on it, with no way to send them: ${card.kind}, ${how}`, async () => {
    const root = await ofAgents({ cards: [card, OF_ANOTHER] });
    await typeOn(root, 's1', 'my own words');
    fieldOf(root, 's1').focus();
    await again(root, noted('s1', { status: 'stale' }));
    for (const _ of [0, 1]) {
      const card = placed(root, 'agent s1');
      assert.deepStrictEqual([keptWords(root, 's1'), root.save().unfinished], ['my own words', true]);
      assert.ok(!card.querySelector('form') && !card.matches('[data-answered-card]'));
      assert.deepStrictEqual(['agent-accept', 'agent-edit', 'agent-dismiss'].filter((name) => act(card, name)), []);
      assert.strictEqual(card.querySelectorAll('[data-kept-words]').length, 1);
      assert.ok(!act(card, 'agent-stale-ok'), 'nothing puts the words away by another name');
      assert.ok(!onDiscard(root), 'the next key typed drops nothing');
      // After a trip the shell puts the keyboard back (places.js).
      if (how === 'in place') assert.ok(card.contains(root.page.document.activeElement), 'the keyboard is on the card');
      await again(root, () => {});
    }
    await again(root, noted('s1', { status: 'pending' }));
    assert.deepStrictEqual([fieldOf(root, 's1')?.value, keptWords(root, 's1')], ['my own words', null], 'typed again once it can be');
    assert.strictEqual(root.journal.sent.length, 0);
  });

  asyncTest(`a new suggestion on top never takes the card being typed on off the page: ${how}`, async () => {
    const many = Array.from({ length: 20 }, (_, i) => ({ ...ACCOUNT, id: `m${i}` }));
    const root = await renderWorkspace(populatedState, { cards: many });
    await typeOn(root, 'm19', 'my own words');
    await again(root, (kept) => { kept.cards.unshift({ ...ACCOUNT, id: 'new' }); });
    assert.strictEqual(fieldOf(root, 'm19')?.value, 'my own words');
  });

  asyncTest(`words typed wait for a list that can't be read, also through a trip: ${how}`, async () => {
    let down = false;
    const root = await ofAgents({ holds: (url) => (down && url.startsWith('/app/agents/api/suggestions') ? jsonReply(500, { error: 'no' }) : null) });
    await typeOn(root, 's1', 'my own words');
    down = true;
    await again(root, () => {});
    assert.ok(act(root, 'agent-reload'));
    assert.strictEqual(root.save().unfinished, true);
    await again(root, () => {});
    down = false;
    await press(root, act(root, 'agent-reload'));
    assert.strictEqual(fieldOf(root, 's1')?.value, 'my own words');
  });
}

for (const card of [ACCOUNT, A_NAME]) asyncTest(`discarding words on a card that is out of date leaves the card, and they stay gone: ${card.kind}`, async () => {
  const root = await ofAgents({ cards: [card, OF_ANOTHER] });
  await typeOn(root, 's1', 'my own words');
  await root.away(noted('s1', { status: 'stale' }));
  await press(root, act(placed(root, 'agent s1'), 'words-discard'));
  assert.ok(placed(root, 'agent s1').contains(root.page.document.activeElement), 'the keyboard is on the card');
  for (const _ of [0, 1]) {
    const card = placed(root, 'agent s1');
    assert.deepStrictEqual([keptWords(root, 's1'), root.save().unfinished], [null, false]);
    assert.ok(act(card, 'agent-stale-ok') && !card.textContent.includes('my own words'));
    await root.away();
  }
  assert.strictEqual(root.journal.sent.length, 0);
});

const WAYS_TO_SEND = ['agent-accept', 'agent-edit', 'agent-dismiss'];
const ways = (card) => WAYS_TO_SEND.filter((name) => act(card, name)).concat(card.querySelector('form') ? ['form'] : []);
const EARLIER = (url) => url.startsWith('/app/agents/api/suggestions') && url.includes('dismissed');
// The two lists as they come when the journal changes a card between them: the first
// still has it waiting, the second has what it became.
const inBoth = (id, status) => (kept) => { kept.cards.push({ ...kept.cards.find((card) => card.id === id), status }); };

for (const [how, again] of Object.entries(READ_AGAIN)) {
  for (const status of ['stale', 'accepted']) for (const card of [ACCOUNT, A_NAME]) {
    asyncTest(`a card that is in both lists can't be answered, and what was typed on it is shown: ${status}, ${card.kind}, ${how}`, async () => {
      const root = await ofAgents({ cards: [card, OF_ANOTHER] });
      await typeOn(root, 's1', 'my own words');
      await again(root, inBoth('s1', status));
      for (const _ of [0, 1]) {
        const now = placed(root, 'agent s1');
        assert.deepStrictEqual([keptWords(root, 's1'), ways(now), root.save().unfinished], ['my own words', [], true]);
        assert.deepStrictEqual(rowsOf(root, 'agents').filter((id) => id === 'agent s1').length, 1);
        await again(root, () => {});
      }
      // The next pair of lists agrees.
      await again(root, (kept) => { kept.cards = kept.cards.filter((one) => one.id !== 's1' || one.status === status); });
      assert.deepStrictEqual([keptWords(root, 's1'), ways(placed(root, 'agent s1'))], ['my own words', []]);
      assert.strictEqual(root.journal.sent.length, 0);
    });
  }

  asyncTest(`what was typed waits for the earlier list too, held or refused, through another trip: ${how}`, async () => {
    for (const status of ['stale', 'accepted']) {
      let earlier = null;
      const root = await ofAgents({ holds: (url) => (earlier && EARLIER(url) ? earlier() : null) });
      await typeOn(root, 's1', 'my own words');
      earlier = () => new Promise(() => {});
      await again(root, noted('s1', { status }));
      assert.deepStrictEqual(typedOf(root), ['my own words'], 'held');
      await root.away();
      assert.deepStrictEqual(typedOf(root), ['my own words'], 'held, and left again');
      earlier = () => jsonReply(500, { error: 'no' });
      await root.away();
      assert.ok(act(root, 'agent-reload'), 'refused, and it says so');
      assert.strictEqual(root.save().unfinished, true);
      await root.away();
      assert.ok(act(root, 'agent-reload'));
      earlier = null;
      await press(root, act(root, 'agent-reload'));
      assert.deepStrictEqual([keptWords(root, 's1'), ways(placed(root, 'agent s1')), root.journal.sent.length], ['my own words', [], 0]);
    }
  });

  asyncTest(`a card that is out of date is found among many earlier ones, and past what is read it is said to be answered or gone: ${how}`, async () => {
    for (const [many, own] of [[30, true], [120, false]]) {
      const root = await ofAgents();
      await typeOn(root, 's1', 'my own words');
      await again(root, (kept) => {
        kept.cards.unshift(...Array.from({ length: many }, (_, index) => ({ ...ACCOUNT, id: `n${index}`, status: 'dismissed' })));
        noted('s1', { status: 'stale' })(kept);
      });
      const card = placed(root, 'agent s1');
      assert.deepStrictEqual([card.matches('.sg-stale'), saysGone(root, card)], [own, !own], `${many} earlier ones`);
      assert.deepStrictEqual([keptWords(root, 's1'), ways(card), root.journal.sent.length], ['my own words', [], 0]);
    }
  });
}

asyncTest("what was typed and sent stays on the card when the journal can't take it any more", async () => {
  const REFUSED = {
    stale: (card) => [409, { error: 'no', reason_code: 'already_changed', suggestion: card }],
    dismissed: () => [409, { error: 'no', reason_code: 'not_pending' }],
  };
  for (const [status, refusal] of Object.entries(REFUSED)) {
    const root = await ofAgents();
    await typeOn(root, 's1', 'my own words');
    noted('s1', { status })(root.journal.kept);
    root.journal.mode = ['refuse', null];
    root.journal.refusal = refusal(root.journal.kept.cards[0]);
    root.listeners.submit.forEach((listener) => listener({ type: 'submit', target: root.querySelector('[data-agent-edit-form]'), preventDefault() {} }));
    await settle();
    for (const step of [() => root.comeBack(), () => root.away(), async () => {}]) {
      const card = placed(root, 'agent s1');
      assert.deepStrictEqual([keptWords(root, 's1'), ways(card), root.save().unfinished], ['my own words', [], true], status);
      assert.deepStrictEqual(rowsOf(root, 'agents').filter((id) => id === 'agent s1').length, 1, status);
      await step();
    }
    await press(root, act(placed(root, 'agent s1'), 'words-discard'));
    assert.deepStrictEqual([keptWords(root, 's1'), root.save().unfinished], [null, false], status);
    await root.away();
    assert.ok(!root.textContent.includes('my own words'), status);
    assert.strictEqual(root.journal.sent.length, 1, 'only what the owner pressed');
  }
});

for (const [status, after] of Object.entries({
  accepted: { typed: null, shown: null, unfinished: false },
  pending: { typed: 'my own words', shown: null, unfinished: true },
  stale: { typed: null, shown: 'my own words', unfinished: true },
  dismissed: { typed: null, shown: 'my own words', unfinished: true },
})) asyncTest(`words still on their way as the owner leaves are there again, unless the journal took them: ${status}`, async () => {
  const root = await ofAgents();
  await typeOn(root, 's1', 'my own words');
  root.journal.mode = 'held';
  root.listeners.submit.forEach((listener) => listener({ type: 'submit', target: root.querySelector('[data-agent-edit-form]'), preventDefault() {} }));
  await settle();
  assert.deepStrictEqual([root.save().unfinished, typedOf(root)], [false, ['my own words']], 'kept, with nothing to ask');
  for (const meanwhile of [noted('s1', { status }), () => {}]) {
    await root.away(meanwhile);
    assert.deepStrictEqual({ typed: fieldOf(root, 's1')?.value ?? null, shown: keptWords(root, 's1'), unfinished: root.save().unfinished }, after);
  }
  if (status === 'pending') {
    await root.away(noted('s1', { status: 'accepted' }));
    assert.deepStrictEqual([fieldOf(root, 's1'), keptWords(root, 's1'), root.save().unfinished], [null, null, false], 'taken after all');
  }
  assert.strictEqual(root.journal.sent.length, 1, 'sent once, by the owner');
});

asyncTest('the open list of earlier ones is open again, also after a visit that never drew it', async () => {
  let down = false;
  const root = await ofAgents({ cards: [ACCOUNT, { ...ACCOUNT, id: 'e1', status: 'accepted' }], holds: (url) => (down && !url.startsWith('/app/curation/api/summary') ? jsonReply(500, { error: 'no' }) : null) });
  assert.strictEqual(root.save().state.agents.earlier, false);
  root.querySelector('.sg-earlier').open = true;
  down = true;
  await root.away();
  assert.strictEqual(root.querySelector('.sg-earlier'), null);
  down = false;
  await root.away();
  assert.strictEqual(root.querySelector('.sg-earlier').open, true);
});

asyncTest('a card said to be gone stays where the card was, however often the list is read again', async () => {
  const root = await ofAgents({ cards: [ACCOUNT, OF_ANOTHER, { ...ACCOUNT, id: 'e1', status: 'accepted' }] });
  await root.click(cardOf(root, 's1'));
  await root.away(gone('s1'));
  for (const _ of [0, 1, 2]) {
    assert.ok(saysGone(root, placed(root, 'agent s1')));
    assert.deepStrictEqual(rowsOf(root, 'agents'), ['agent s1', 'agent s3']);
    await root.comeBack();
  }
});

asyncTest('each earlier suggestion has a place of its own, for its link to be found by', async () => {
  const past = Array.from({ length: 3 }, (_, i) => ({ ...ACCOUNT, id: `e${i}`, status: 'accepted' }));
  const root = await renderWorkspace(populatedState, { cards: [ACCOUNT, ...past] });
  const places = root.querySelectorAll('[data-earlier]').map((row) => row.dataset.place);
  assert.deepStrictEqual([places.length, new Set([...places, 'agent s1']).size, places.includes(undefined)], [3, 4, false]);
  const [row] = root.querySelectorAll('[data-earlier]');
  await root.click(row);
  root.querySelector('.sg-earlier').open = true;
  await root.away();
  assert.strictEqual(root.querySelector('.sg-earlier').open, true);
  assert.deepStrictEqual(rowsOf(root, 'agents'), ['agent s1'], 'and none of them is said to be gone');
});

asyncTest("a card that can't be looked for further down doesn't hold up the page", async () => {
  const [pair] = populatedState.speaker_candidate_pair_items;
  const pairs = (count, from = 0) => Array.from({ length: count }, (_, i) => ({ ...pair, key: `pair-${i + from}` }));
  const root = await renderWorkspace({ ...populatedState, speaker_candidate_pair_items: pairs(30), totals: { pair: 30 } });
  await onCard(root, 'pair pair-3');
  let reads = 0;
  await root.away((kept) => {
    kept.state.speaker_candidate_pair_items = pairs(60, 100);
    kept.state.totals = { pair: 60 };
    root.journal.holds = (url) => (url.startsWith('/app/curation/api/state') && ++reads > 1 ? Promise.reject(new TypeError('Failed to fetch')) : null);
  });
  assert.ok(reads > 1, 'it was looked for');
  assert.strictEqual(root.querySelectorAll('[data-kind="speaker_candidate_pair"]').length, 20);
  assert.strictEqual(placed(root, 'pair pair-3'), null, 'nor is it said to be gone');
});

asyncTest('a card being typed on keeps the keyboard as the list turns to everyone', async () => {
  const root = await ofAgents({ search: FROM_ONE });
  await typeOn(root, 's1', 'my own words');
  const waiting = [];
  root.journal.holds = (url) => (url.startsWith('/app/agents/') ? new Promise((resolve) => { waiting.push(() => resolve(jsonReply(200, root.journal.read(url)))); }) : null);
  await showAll(root);
  const field = fieldOf(root, 's1');
  field.focus();
  waiting.forEach((go) => go());
  await settle();
  assert.deepStrictEqual(shownAgents(root).cards.length, 2);
  assert.ok(root.page.document.activeElement === fieldOf(root, 's1') && fieldOf(root, 's1').value === 'my own words');
});

asyncTest('discarding words from an answer that came too late leaves what the card became', async () => {
  const root = await ofAgents();
  await typeOn(root, 's1', 'my own words');
  noted('s1', { status: 'dismissed' })(root.journal.kept);
  root.journal.mode = ['refuse', null];
  root.journal.refusal = [409, { error: 'no', reason_code: 'not_pending' }];
  root.listeners.submit.forEach((listener) => listener({ type: 'submit', target: root.querySelector('[data-agent-edit-form]'), preventDefault() {} }));
  await settle();
  await press(root, act(placed(root, 'agent s1'), 'words-discard'));
  assert.deepStrictEqual([placed(root, 'agent s1').dataset.phase, keptWords(root, 's1')], ['dismissed', null]);
});

// The list of agent A is on its way, and the owner types on a card of agent B, which it leaves out.
const waitsForOne = async ({ typed = '', yes }) => {
  const root = await ofAgents({ search: FROM_ONE });
  await showAll(root);
  const asked = [];
  const answers = [...yes];
  root.page.solRouter = { ...root.page.solRouter, confirmLoss: async () => { asked.push(fieldOf(root, 's3')?.value); return answers.shift(); } };
  if (typed) await typeOn(root, 's3', typed);
  else await press(root, act(cardOf(root, 's3'), 'agent-edit'));
  const waiting = [];
  root.journal.holds = (url) => (url.includes('agent=abcd1234') ? new Promise((resolve) => {
    waiting.push((status = 200) => resolve(status === 200 ? jsonReply(200, root.journal.read(url)) : jsonReply(status, { error: 'no' })));
  }) : null);
  const answer = async (status) => { waiting.splice(0).forEach((go) => go(status)); await settle(); };
  const type = async (text) => { fieldOf(root, 's3').value = text; await root.click(fieldOf(root, 's3')); };
  return { root, asked, answer, type };
};

asyncTest("what is typed on another agent's card while one agent's list is read is asked about before the list turns", async () => {
  for (const yes of [false, true]) {
    const { root, asked, answer, type } = await waitsForOne({ yes: [yes] });
    await root.goBack();
    assert.deepStrictEqual([asked, shownAgents(root).cards], [[], EVERYONE.cards], 'nothing typed yet');
    await type('my own words');
    await answer();
    assert.deepStrictEqual(asked, ['my own words']);
    if (yes) assert.deepStrictEqual(shownAgents(root), ONE);
    else assert.deepStrictEqual([shownAgents(root), fieldOf(root, 's3').value, root.save().unfinished], [EVERYONE, 'my own words', true]);
    assert.strictEqual(root.journal.sent.length, 0);
  }
});

asyncTest('a yes to losing what was typed is not a yes to what is typed after it', async () => {
  for (const [last, then] of [[false, EVERYONE], [true, ONE]]) {
    const { root, asked, answer, type } = await waitsForOne({ typed: 'my own', yes: [true, last] });
    await root.goBack();
    assert.deepStrictEqual(asked, ['my own']);
    await type('my own words');
    await answer();
    assert.deepStrictEqual([asked, shownAgents(root)], [['my own', 'my own words'], then]);
    if (!last) assert.strictEqual(fieldOf(root, 's3').value, 'my own words');
  }
  const same = await waitsForOne({ typed: 'my own words', yes: [true] });
  await same.root.goBack();
  await same.answer();
  assert.deepStrictEqual([same.asked, shownAgents(same.root)], [['my own words'], ONE], 'the same words are asked about once');
});

asyncTest('a list that failed and is asked for again also asks about what was typed since', async () => {
  const { root, asked, answer, type } = await waitsForOne({ typed: 'my own', yes: [true, false, true] });
  await root.goBack();
  await answer(500);
  assert.deepStrictEqual([asked, shownAgents(root)], [['my own'], EVERYONE], 'it failed, and everything is as it was');
  await type('my own words');
  root.page.document.body.querySelector('.move-notice-action').listeners.click.forEach((listener) => listener({ type: 'click' }));
  await settle();
  await answer();
  assert.deepStrictEqual([asked, shownAgents(root), fieldOf(root, 's3').value], [['my own', 'my own words'], EVERYONE, 'my own words']);
});

asyncTest('a card opened for typing and left as it was says nothing once it has gone', async () => {
  const root = await ofAgents();
  await press(root, act(cardOf(root, 's1'), 'agent-edit'));
  assert.strictEqual(root.save().unfinished, false);
  root.journal.kept.cards = root.journal.kept.cards.filter((card) => card.id !== 's1');
  await root.comeBack();
  assert.ok(!placed(root, 'agent s1'));
});

asyncTest("words on a card that has gone are asked about before another agent's list, and are there for everyone's", async () => {
  const root = await ofAgents();
  let asked = 0;
  root.page.solRouter = { ...root.page.solRouter, confirmLoss: async () => { asked += 1; return false; } };
  await typeOn(root, 's1', 'my own words');
  await root.away(gone('s1'));
  await root.menu('/app/curation/?agent=efgh5678');
  assert.deepStrictEqual([asked, keptWords(root, 's1')], [1, 'my own words']);
});

asyncTest("an agent's card answered elsewhere says what was answered", async () => {
  const root = await ofAgents();
  await root.click(cardOf(root, 's1'));
  await root.away((kept) => { kept.cards.find((card) => card.id === 's1').status = 'dismissed'; });
  const row = placed(root, 'agent s1');
  assert.deepStrictEqual([row.matches('.sg-receipt'), row.dataset.phase], [true, 'dismissed']);
  assert.deepStrictEqual(rowsOf(root, 'agents'), ['agent s1', 'agent s3']);
});

asyncTest("another agent's list asks before it takes a card being typed on, and not otherwise", async () => {
  const root = await ofAgents();
  const asked = [];
  let yes = false;
  root.page.solRouter = { ...root.page.solRouter, confirmLoss: async (options) => { asked.push(options.back); return yes; } };
  await typeOn(root, 's3', 'my own words');
  await root.menu(`/app/curation/${FROM_ONE}`);
  assert.deepStrictEqual([asked, fieldOf(root, 's3')?.value, root.page.location.search], [[false], 'my own words', '']);
  yes = true;
  await root.menu(`/app/curation/${FROM_ONE}`);
  assert.deepStrictEqual(shownAgents(root), ONE);
  await typeOn(root, 's1', 'my own words');
  asked.length = 0;
  await showAll(root);
  assert.deepStrictEqual([asked, fieldOf(root, 's1')?.value], [[], 'my own words']);
});

asyncTest("a page still opening is given up before another agent's list asks about words, and not without any", async () => {
  for (const [typed, given] of [['my own words', ['cancelled']], ['', []]]) {
    const root = await ofAgents();
    const asked = [];
    root.page.solRouter = { ...root.page.solRouter, confirmLoss: async () => { asked.push(ended.length); return false; } };
    if (typed) await typeOn(root, 's3', typed);
    const ended = [];
    const { current } = root.page.solMoves;
    root.page.solMoves = { ...root.page.solMoves, current: () => (ended.length ? current() : { asked: true, committed: false, mode: 'push', end: (how) => ended.push(how) }) };
    await root.menu(`/app/curation/${FROM_ONE}`);
    assert.deepStrictEqual([ended, asked], [given, typed ? [1] : []]);
    if (typed) assert.deepStrictEqual([fieldOf(root, 's3')?.value, shownAgents(root)], [typed, EVERYONE]);
  }
});

// The looks themselves are the shell's. What each is given is this view's.
const looked = (root) => {
  const seen = [];
  Object.assign(root.page.SolGlance.looks, { moment: (options) => seen.push(options), person: (options) => seen.push(options) });
  return seen;
};

asyncTest('evidence opens as a look at that moment, and as its page with a key held', async () => {
  const root = await renderWorkspace({ ...populatedState, facet_items: facetsNamed(SEVEN) });
  const link = () => placed(root, 'facet delta').querySelector('a[data-look="moment"]');
  const seen = looked(root);
  await root.click(link(), { ctrlKey: true });
  assert.strictEqual(seen.length, 0);
  const first = link();
  await root.click(first);
  assert.strictEqual(seen[0].href, '/app/memories/20260309?stream=desk#133000_300');
  assert.ok(seen[0].opener() === first);
  // The list is drawn again underneath, in another order.
  reordered(root.journal.kept, ['delta', 'alpha']);
  await root.comeBack();
  assert.ok(seen[0].opener().isConnected && seen[0].opener() === link());
  assert.strictEqual(root.loaded.length, 0);
  assert.strictEqual(root.journal.sent.length, 0);
});

asyncTest('a name a suggestion asks about opens as a look at that person', async () => {
  const root = await renderWorkspace(stateWithEveryGroup());
  const seen = looked(root);
  await root.click(itemOf(root, 'ambiguity_group').querySelector('a[data-look="person"]'));
  const [{ link, href }] = seen;
  assert.deepStrictEqual([link.dataset.lookName, href], ['Jordan Vance', '/app/entities/#jordan-vance']);
  assert.strictEqual(root.journal.sent.length, 0);
});

// ---- the dashboard's lock, and the one read each return makes

const EVERY_CHOICE = {
  ...CHOICES,
  ...Object.fromEntries(Object.entries(AGENT_CHOICES).map(([verb, choice]) => [`an agent's suggestion, ${verb}`, {
    ...choice,
    made: (root) => root.querySelector('.sg-receipt')?.dataset.phase === choice.status,
  }])),
};
async function openFor(choice) {
  const root = await renderWorkspace(stateWithEveryGroup(), { cards: [ACCOUNT] });
  await choice.first?.(root);
  Object.assign(root.journal, { sent: [], commits: 0 });
  return root;
}
const notes = (root) => errorIn(root).map((note) => note.textContent);
const unsureWords = (root, choice) => [choice.unsure ? root.page.JournalI18n.render(choice.unsure) : root.unsettled('unconfirmed')];
const pageReads = (reads) => reads.filter((url) => url.includes('/curation/api/state')).length;
const twice = (reads) => reads.filter((url, i) => reads.indexOf(url) !== i);
// Voices leave the list both ways, and only the reply says which.
const shownMade = (root, choice, name) => (choice.untold
  ? itemOf(root, 'speaker_candidate_pair') === null && root.querySelectorAll('[data-answered-card]').length === 0
  : choice.made(root));

// The choices about one thing, where a later one has to ask about an earlier.
const ABOUT_ONE = [
  ['a facet created', 'a facet dismissed'],
  ['a name chosen', 'none of these'],
  ['speaker names merged', 'speaker names kept separate'],
  ['voices combined', 'voices kept separate'],
  ["an agent's suggestion, accept", "an agent's suggestion, dismiss"],
];
for (const [first, next] of ABOUT_ONE.flatMap(([a, b]) => [[a, b], [b, a]])) {
  const open = async () => {
    const root = await openFor({ first: async (page) => { await EVERY_CHOICE[first].first?.(page); await EVERY_CHOICE[next].first?.(page); } });
    root.journal.mode = 'none';
    await press(root, EVERY_CHOICE[first].button(root));
    assert.deepStrictEqual(notes(root), unsureWords(root, EVERY_CHOICE[first]));
    root.journal.mode = null;
    return root;
  };

  asyncTest(`${first}, unconfirmed and never made, then ${next}: asked about once, and then made`, async () => {
    const root = await open();
    await press(root, EVERY_CHOICE[next].button(root));
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length], [1, 1], 'a no sends nothing');
    root.question.yes = true;
    await press(root, EVERY_CHOICE[next].button(root));
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length, root.journal.commits], [2, 2, 1]);
    assert.ok(EVERY_CHOICE[next].made(root) && notes(root).length === 0);
  });

  asyncTest(`${first}, unconfirmed but made after all, then ${next}: a read shows it, and this one goes`, async () => {
    const root = await open();
    root.journal.commit(root.journal.sent[0].url, root.journal.sent[0].body);
    root.question.yes = true;
    await press(root, EVERY_CHOICE[next].button(root));
    // Which way the voices went no read can say. No facet can be made of a
    // suggestion that is dismissed, so that is shown instead, with its undo.
    const over = first === 'a facet dismissed';
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length], [EVERY_CHOICE[first].untold ? 1 : 0, over ? 1 : 2]);
    if (!over) return;
    assert.ok(EVERY_CHOICE[first].made(root) && notes(root).length === 0);
    await press(root, act(root, 'facet-restore'));
    await press(root, EVERY_CHOICE[next].button(root));
    assert.ok(EVERY_CHOICE[next].made(root) && root.journal.kept.facets[0].status === 'accepted', 'undone, it can be made');
  });
}

// The two answers to one thing, the first still out over a lock as the second
// is pressed: nothing passes it, and the page says what became of the second.
for (const [first, next] of ABOUT_ONE.flatMap(([a, b]) => [[a, b], [b, a]])) {
  const pressedNext = async (mode, refusal) => {
    const root = await openFor({ first: async (page) => { await EVERY_CHOICE[first].first?.(page); await EVERY_CHOICE[next].first?.(page); } });
    if (refusal) root.journal.refusal = refusal;
    root.journal.mode = mode;
    await press(root, EVERY_CHOICE[first].button(root));
    await root.lock();
    await root.unlock();
    root.journal.mode = null;
    await press(root, EVERY_CHOICE[next].button(root));
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length], [0, 1], 'not past the one that is out');
    root.end = async () => {
      root.journal.late.splice(0).forEach((answer) => answer());
      await settle();
      await settle();
    };
    return root;
  };

  asyncTest(`${first}, landing late after a lock, then ${next}: that goes second, and what the journal does with it is told`, async () => {
    const root = await pressedNext('late');
    await root.end();
    assert.strictEqual(root.journal.sent.length, 2);
    // Only a name still open can be answered, and a facet made only of a
    // suggestion that is. The others take the newer answer.
    const names = root.journal.kept.ambiguities[0].status;
    if (first === 'a name chosen' || next === 'a name chosen') {
      assert.strictEqual(names, first === 'a name chosen' ? 'resolved' : 'dismissed');
      assert.deepStrictEqual(notes(root), [root.page.JournalI18n.render(EVERY_CHOICE[next].reason)]);
    } else if (next === 'a facet created') {
      assert.strictEqual(root.journal.kept.facets[0].status, 'dismissed');
      assert.deepStrictEqual(notes(root), ['candidate is dismissed']);
    } else {
      assert.ok(EVERY_CHOICE[next].made(root), 'made');
      assert.deepStrictEqual(notes(root), []);
    }
    await root.lock();
    await root.unlock();
    assert.deepStrictEqual([root.journal.sent.length, notes(root)], [2, []], 'the next return shows the journal');
  });

  asyncTest(`${first}, turned away after a lock, then ${next}: that is made`, async () => {
    const root = await pressedNext('late-refuse', TURNED_AWAY);
    await root.end();
    assert.strictEqual(root.journal.sent.length, 2);
    assert.ok(EVERY_CHOICE[next].made(root));
    assert.deepStrictEqual(notes(root), []);
  });

  asyncTest(`${first}, out for good after a lock, then ${next}: that isn't sent and says so, and works once the first has ended`, async () => {
    const root = await pressedNext('late-refuse', TURNED_AWAY);
    await root.limitsPass();
    assert.deepStrictEqual([root.journal.sent.length, notes(root)], [1, [root.unsettled('not_sent')]]);
    assert.ok(live(root), 'nothing is left off');
    await root.end();
    assert.strictEqual(root.journal.sent.length, 1, 'nothing goes by itself');
    await press(root, EVERY_CHOICE[next].button(root));
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length], [0, 2]);
    assert.ok(EVERY_CHOICE[next].made(root));
  });

  asyncTest(`${first}, denied after a lock, then ${next}: that isn't sent`, async () => {
    const root = await pressedNext('late-refuse', [403, { error: 'access ended', reason_code: 'pl_revoked' }]);
    await root.end();
    await root.limitsPass();
    assert.deepStrictEqual([root.journal.sent.length, root.journal.commits], [1, 0]);
  });

  asyncTest(`${first}, still out as another journal answers at this address, then ${next}: that one is asked at once`, async () => {
    const root = await openFor({ first: async (page) => { await EVERY_CHOICE[first].first?.(page); await EVERY_CHOICE[next].first?.(page); } });
    root.journal.refusal = TURNED_AWAY;
    root.journal.mode = 'late-refuse';
    await press(root, EVERY_CHOICE[first].button(root));
    await root.lock();
    root.page.SolWrites.otherJournal();
    await root.unlock();
    root.journal.mode = null;
    await press(root, EVERY_CHOICE[next].button(root));
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length], [0, 2]);
    assert.ok(EVERY_CHOICE[next].made(root));
  });
}

for (const [name, choice] of Object.entries(EVERY_CHOICE)) {
  asyncTest(`${name}, made after it was said to be unconfirmed: pressed again it is told as done, and so it is if it lands while that is asked`, async () => {
    for (const meanwhile of [false, true]) {
      const root = await openFor(choice);
      const land = () => root.journal.commit(root.journal.sent[0].url, root.journal.sent[0].body);
      root.journal.mode = 'none';
      await press(root, choice.button(root));
      root.journal.mode = null;
      if (meanwhile) root.page.SolQuestion.ask = async () => { root.question.asked += 1; land(); return true; };
      else land();
      await press(root, choice.button(root));
      if (choice.untold) {
        assert.deepStrictEqual([root.question.asked, root.journal.sent.length], meanwhile ? [1, 2] : [1, 1], 'only asked about');
        continue;
      }
      assert.deepStrictEqual([root.question.asked, root.journal.sent.length, root.journal.commits], [meanwhile ? 1 : 0, 1, 1], String(meanwhile));
      assert.ok(choice.made(root) && notes(root).length === 0, String(meanwhile));
    }
  });
}

asyncTest('a dismissal undone, unconfirmed and drawn again as open, then dismissed or made into a facet', async () => {
  for (const next of ['a facet dismissed', 'a facet created']) {
    const root = await openFor(CHOICES['a dismissal undone']);
    root.journal.mode = 'none';
    await press(root, act(root, 'facet-restore'));
    root.journal.mode = null;
    root.journal.commit(root.journal.sent[0].url, root.journal.sent[0].body);
    // Another choice draws the page again.
    await press(root, CHOICES['none of these'].button(root));
    await press(root, CHOICES[next].button(root));
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length], [0, 3], next);
    assert.ok(CHOICES[next].made(root), next);
  }
});

asyncTest('a lock with nothing out: the page is read once and is current, and the next choice is made', async () => {
  for (const [name, choice] of Object.entries(EVERY_CHOICE)) {
    const root = await openFor(choice);
    await root.lock();
    const from = root.journal.reads.length;
    root.journal.kept.state.copy.CUR_HEADING = 'changed elsewhere';
    await settle();
    assert.strictEqual(root.journal.reads.length, from, `${name}: nothing is asked behind the lock`);
    const reads = await root.unlock();
    assert.deepStrictEqual([pageReads(reads), twice(reads)], [1, []], name);
    assert.ok(root.textContent.includes('changed elsewhere'), `${name}: current`);
    await press(root, choice.button(root));
    assert.ok(choice.made(root), name);
    assert.deepStrictEqual([root.journal.sent.length, root.question.asked], [1, 0], name);
  }
});

for (const [name, choice] of Object.entries(EVERY_CHOICE)) {
  asyncTest(`${name}, a lock after the journal has it: nothing is told behind it, then one read shows it`, async () => {
    for (const reply of ['never comes', 'comes behind the lock']) {
      const root = await openFor(choice);
      root.journal.mode = 'held';
      await press(root, choice.button(root));
      await root.lock();
      const before = root.textContent;
      if (reply !== 'never comes') root.journal.late.splice(0).forEach((answer) => answer());
      await settle();
      assert.strictEqual(root.textContent, before, `${reply}: nothing is told behind the lock`);
      const reads = await root.unlock();
      assert.deepStrictEqual([pageReads(reads), twice(reads)], [1, []], reply);
      assert.ok(shownMade(root, choice), `${reply}: shown`);
      assert.deepStrictEqual(notes(root), [], `${reply}: nothing says otherwise`);
      assert.ok(live(root), `${reply}: nothing is left off`);
      assert.strictEqual(root.journal.sent.length, 1);
    }
  });

  asyncTest(`${name}, a lock before the journal has it: said to be unconfirmed, its late answer tells nothing, and the next return shows it`, async () => {
    const root = await openFor(choice);
    root.journal.mode = 'late';
    await press(root, choice.button(root));
    await root.lock();
    await root.unlock();
    assert.deepStrictEqual(notes(root), unsureWords(root, choice));
    assert.ok(live(root), 'nothing is left off');
    const before = root.textContent;
    root.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.strictEqual(root.textContent, before, 'its late answer tells nothing');
    await root.lock();
    const reads = await root.unlock();
    assert.deepStrictEqual([pageReads(reads), twice(reads)], [1, []]);
    assert.ok(shownMade(root, choice), 'the next return shows it');
    assert.deepStrictEqual(notes(root), []);
    assert.strictEqual(root.journal.sent.length, 1);
  });

  // Its first request is still out at the next press, which the owner says yes to.
  const pressedAgain = async () => {
    const root = await openFor(choice);
    root.journal.mode = 'late-refuse';
    root.journal.refusal = TURNED_AWAY;
    await press(root, choice.button(root));
    await root.lock();
    await root.unlock();
    root.journal.mode = null;
    root.question.yes = true;
    await press(root, choice.button(root));
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length, root.journal.commits], [1, 1, 0], 'nothing passes the one that is out');
    return root;
  };

  asyncTest(`${name}, a lock while it is out, then turned away: the next press asks first, and goes once that is known`, async () => {
    const root = await pressedAgain();
    root.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.ok(choice.made(root));
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length, root.journal.commits], [1, 2, 1]);
  });

  asyncTest(`${name}, a lock while it is out, and out for good: the next press sends nothing and says so, and one after it has ended works`, async () => {
    const root = await pressedAgain();
    await root.limitsPass();
    assert.deepStrictEqual([root.journal.sent.length, root.journal.commits], [1, 0], 'nothing goes');
    assert.deepStrictEqual(notes(root), [root.unsettled('not_sent')]);
    assert.ok(live(root), 'nothing is left off');
    root.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.strictEqual(root.journal.sent.length, 1, 'nor by itself');
    await press(root, choice.button(root));
    assert.ok(choice.made(root));
    assert.deepStrictEqual([root.question.asked, root.journal.sent.length, root.journal.commits], [1, 2, 1]);
  });

  asyncTest(`${name}, back in sight while it is out or its question is open: the page is read once that is over`, async () => {
    const root = await openFor(choice);
    root.journal.mode = 'late-refuse';
    await press(root, choice.button(root));
    let from = root.journal.reads.length;
    await root.comeBack();
    assert.strictEqual(root.journal.reads.length, from, 'not while it is out');
    root.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    await settle();
    assert.strictEqual(pageReads(root.journal.reads.slice(from).filter((url) => !url.includes('limit=1&'))), 1);
    // Nobody can speak for the next one, so the one after that is asked about.
    root.journal.mode = 'none';
    await press(root, choice.button(root));
    let answer;
    root.page.SolQuestion.ask = () => new Promise((resolve) => { answer = resolve; });
    await press(root, choice.button(root));
    assert.ok(answer, 'it asks');
    from = root.journal.reads.length;
    await root.comeBack();
    assert.strictEqual(root.journal.reads.length, from, 'not while its question is open');
    answer(null);
    await settle();
    await settle();
    assert.strictEqual(pageReads(root.journal.reads.slice(from).filter((url) => !url.includes('limit=1&'))), 1);
  });

  asyncTest(`${name}, sent twice by the browser: the second copy finds it gone or busy, and nothing says it was refused`, async () => {
    let root = await openFor(choice);
    root.journal.mode = 'twice';
    await press(root, choice.button(root));
    if (choice.untold) assert.deepStrictEqual(notes(root), unsureWords(root, choice));
    else assert.ok(choice.made(root) && notes(root).length === 0, 'shown as made');
    root = await openFor(choice);
    root.journal.mode = 'busy';
    await press(root, choice.button(root));
    assert.deepStrictEqual(notes(root), unsureWords(root, choice));
    assert.strictEqual(root.journal.sent.length, 1);
  });
}

asyncTest('a return that shows a choice leaves nothing open behind it, and several need one read', async () => {
  let root = await openFor(CHOICES['a facet dismissed']);
  root.journal.mode = 'held';
  for (const item of root.querySelectorAll('[data-kind="facet_candidate"]')) await press(root, act(item, 'facet-dismiss'));
  assert.strictEqual(root.journal.sent.length, 2);
  await root.lock();
  const reads = await root.unlock();
  assert.deepStrictEqual([pageReads(reads), twice(reads), notes(root)], [1, [], []]);
  assert.strictEqual(root.querySelectorAll('[data-facet-receipt]').length, 2);
  // The mark a reload would find.
  const open = () => root.page.sessionStorage.getItem('solstone.openWrites');
  for (const name of ['a facet dismissed', 'voices kept separate']) {
    root = await openFor(CHOICES[name]);
    let down = true;
    root.journal.holds = () => (down ? jsonReply(500, { error: 'no' }) : null);
    root.journal.mode = 'commit-no-answer';
    await press(root, CHOICES[name].button(root));
    assert.deepStrictEqual(notes(root), [root.unsettled('unconfirmed')], name);
    assert.ok(open(), name);
    down = false;
    await root.comeBack();
    assert.ok(CHOICES[name].made(root), name);
    assert.deepStrictEqual([notes(root), open()], [[], null], name);
  }
});

asyncTest('a return that waited into a lock makes no read of its own beside the one after it', async () => {
  const root = await openFor(CHOICES['a facet dismissed']);
  root.journal.mode = 'held';
  await press(root, CHOICES['a facet dismissed'].button(root));
  await root.comeBack();
  await root.lock();
  const reads = await root.unlock();
  assert.deepStrictEqual([pageReads(reads), twice(reads)], [1, []]);
});

asyncTest("what was said of an agent's suggestion stays with its undo through a return, until it was undone elsewhere", async () => {
  const root = await openFor(AGENT_CHOICES.accept);
  await press(root, AGENT_CHOICES.accept.button(root));
  await root.comeBack();
  assert.ok(act(root.querySelector('.sg-receipt'), 'agent-undo'));
  root.journal.kept.cards[0].status = 'undone';
  await root.comeBack();
  assert.ok(root.querySelector('.sg-receipt') === null);
});

asyncTest('what is typed, picked and open is still there after a lock', async () => {
  const state = stateWithEveryGroup();
  state.ambiguity_groups.push(TWO_FAMILIES);
  const root = await renderWorkspace(state, { cards: [ACCOUNT, SAME_PERSON] });
  await press(root, act(itemOf(root, 'facet_candidate'), 'facet-dismiss'));
  await press(root, act(itemOf(root, 'speaker_name_variant'), 'speaker-preview'));
  await press(root, act(itemOf(root, 'speaker_candidate_pair'), 'speaker-pair-accept'));
  const box = root.querySelectorAll('[data-kind="ambiguity_group"]')[1].querySelectorAll('input')[1];
  box.checked = true;
  change(root, box);
  await press(root, act(cardOf(root, 's1'), 'agent-edit'));
  const typed = root.querySelector('[data-agent-edit-value]');
  typed.value = "the owner's words";
  await root.lock();
  await root.unlock();
  assert.ok(typed.isConnected);
  assert.strictEqual(typed.value, "the owner's words");
  assert.ok(!root.querySelector('[data-pair-confirm]').hidden);
  assert.ok(!itemOf(root, 'speaker_name_variant').querySelector('.curation-preview').hidden);
  assert.ok(root.querySelectorAll('[data-kind="ambiguity_group"]')[1].querySelectorAll('input')[1].checked);
  assert.ok(act(root.querySelector('[data-facet-receipt]'), 'facet-restore'), 'the undo too');
});

asyncTest('a choice pressed while a return reads the page is not undone by that read, nor judged by it', async () => {
  for (const mode of [null, 'commit-no-answer']) {
    const root = await openFor(CHOICES['a facet created']);
    let answer;
    root.journal.holds = (url) => {
      if (!url.includes('/curation/api/state') || answer) return null;
      const body = root.journal.read(url);
      return new Promise((resolve) => { answer = () => resolve(jsonReply(200, body)); });
    };
    await root.comeBack();
    assert.ok(answer, 'the page is being read');
    root.journal.mode = [mode];
    await press(root, act(itemOf(root, 'speaker_name_variant'), 'speaker-dismiss'));
    assert.ok(itemOf(root, 'speaker_name_variant') === null, String(mode));
    answer();
    await settle();
    await settle();
    assert.ok(itemOf(root, 'speaker_name_variant') === null && itemOf(root, 'facet_candidate') !== null, String(mode));
  }
});

asyncTest("\"show more\" of the agents' suggestions says when it couldn't", async () => {
  const pending = { items: [ACCOUNT], agents: [], next_cursor: 'c1' };
  const root = await renderWorkspace(populatedState, {
    cards: [ACCOUNT],
    holds: (url) => (url.includes('before=') ? jsonReply(500, { error: 'no' }) : url.includes('status=pending') ? jsonReply(200, pending) : null),
  });
  const more = act(root, 'agent-more');
  for (let i = 0; i < 2; i += 1) await press(root, more);
  assert.deepStrictEqual(errorIn(more.parentElement).map((note) => note.textContent), [root.page.JournalI18n.render('journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents')]);
  assert.strictEqual(more.disabled, false);
});

asyncTest('an answer that failed gives the keyboard back to its suggestion, unless the owner has gone on to another', async () => {
  for (const moved of [false, true]) {
    const root = await renderWorkspace(populatedState, { cards: [ACCOUNT] });
    root.journal.mode = 'late-refuse';
    root.journal.refusal = [400, { error: 'invalid_body', reason_code: 'invalid_body' }];
    const accept = act(cardOf(root, 's1'), 'agent-accept');
    accept.focus();
    await press(root, accept);
    const other = root.querySelector('[data-action="speaker-pair-dismiss"]');
    if (moved) other.focus();
    root.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.ok(root.page.document.activeElement === (moved ? other : accept), `moved: ${moved}`);
  }
});

asyncTest('answering a suggestion hands the keyboard to the next one', async () => {
  const [first, second] = populatedState.speaker_candidate_pair_items.concat({
    ...populatedState.speaker_candidate_pair_items[0], key: 'next-pair',
  });
  const root = await renderWorkspace({ ...populatedState, speaker_candidate_pair_items: [first, second] });
  await press(root, root.querySelector('[data-action="speaker-pair-dismiss"]'));
  const active = root.page.document.activeElement;
  assert.strictEqual(active.tagName, 'BUTTON');
  assert.strictEqual(active.closest('[data-curation-item]').dataset.key, 'next-pair');
  await press(root, root.querySelector('[data-action="speaker-pair-dismiss"]'));
  const pairs = root.querySelector('[data-review-group="pair"]');
  assert.strictEqual(itemOf(root, 'speaker_candidate_pair'), null, 'nothing is left to answer in the group');
  assert.ok(root.page.document.activeElement === pairs.querySelector('summary'), 'so it goes to the heading of the group');
});

asyncTest('an answered suggestion keeps its place and says what was saved, also when the page is drawn again', async () => {
  const answers = {
    ambiguity: ['ambiguity-group-resolve', 'ambiguity-dismiss'], speaker: ['speaker-dismiss'], pair: ['speaker-pair-dismiss'], set_aside: ['review-restore'],
  };
  for (const [key, actions] of Object.entries(answers)) {
    for (const action of actions) {
      const about = `${key}, ${action}`;
      const root = await renderWorkspace(stateOfMany(4));
      const placed = () => root.querySelector(`[data-review-group="${key}"] .curation-group-items`).children
        .filter((child) => child.matches('[data-curation-item], [data-review-history], [data-answered-card]'));
      const names = () => placed().map((card) => (card.matches('[data-answered-card]') ? 'answered' : ['key', 'groupKey', 'restoreId'].map((id) => card.dataset[id]).find(Boolean)));
      const [first, second, ...rest] = names();
      const button = act(placed()[1], action);
      const pressed = button.textContent.trim();
      await press(root, button);
      assert.deepStrictEqual(names(), [first, 'answered', ...rest], about);
      const said = placed()[1].querySelector('[role="status"]').textContent;
      assert.ok(said.includes(action === 'ambiguity-group-resolve' ? 'Jordan Vance' : pressed), `${about}: ${said}`);
      assert.strictEqual(placed()[1].querySelector('button'), null, `${about}: nothing on it can be pressed`);
      await root.comeBack();
      assert.deepStrictEqual(names(), [first, 'answered', ...rest], `${about}: and after a return`);
      assert.strictEqual(placed()[1].querySelector('[role="status"]').textContent, said, about);
      // The next one down is answered in its own place too.
      await press(root, act(placed()[2], action));
      assert.deepStrictEqual(names(), [first, 'answered', 'answered', ...rest.slice(1)], `${about}, twice`);
      assert.ok(second);
    }
  }
});

asyncTest('the last suggestion shown keeps its place when it is answered, and the one brought for it comes after', async () => {
  for (const [key, action] of [['ambiguity', 'ambiguity-dismiss'], ['speaker', 'speaker-dismiss'], ['pair', 'speaker-pair-dismiss'], ['set_aside', 'review-restore']]) {
    const root = await renderWorkspace(stateOfMany(30));
    const placed = () => root.querySelector(`[data-review-group="${key}"] .curation-group-items`).children
      .filter((child) => child.matches('[data-curation-item], [data-review-history], [data-answered-card]'))
      .map((card) => (card.matches('[data-answered-card]') ? 'answered' : ['key', 'groupKey', 'restoreId'].map((id) => card.dataset[id]).find(Boolean)));
    const shown = placed();
    await press(root, act(cardsIn(root, key).at(-1), action));
    const now = placed();
    assert.deepStrictEqual(now.slice(0, 20), [...shown.slice(0, 19), 'answered'], key);
    assert.ok(now.length === 21 && !shown.includes(now[20]), `${key}: a new one comes last`);
  }
});

asyncTest('a suggestion whose reply is still out stays when another answer draws the page again, and then says what was saved', async () => {
  for (const [key, action] of [['ambiguity', 'ambiguity-dismiss'], ['pair', 'speaker-pair-dismiss'], ['set_aside', 'review-restore']]) {
    const root = await renderWorkspace(stateOfMany(4));
    const [, second, third] = cardsIn(root, key);
    const inPlace = () => second.isConnected || groupOf(root, key).querySelector('[data-answered-card]') !== null;
    root.journal.mode = ['held', null];
    await press(root, act(second, action));
    assert.strictEqual(root.journal.commits, 1, key);
    // One of another kind draws the whole page again.
    const other = key === 'ambiguity' ? act(cardsIn(root, 'set_aside')[0], 'review-restore') : act(cardsIn(root, 'ambiguity')[0], 'ambiguity-dismiss');
    await press(root, other);
    assert.ok(inPlace() && third.isConnected, `${key}: it waits in its place`);
    root.journal.late.forEach((answer) => answer());
    await settle();
    const now = groupOf(root, key).querySelector('.curation-group-items').children
      .filter((child) => child.matches('[data-curation-item], [data-review-history], [data-answered-card]'));
    assert.deepStrictEqual(now.map((card) => card.matches('[data-answered-card]')), [false, true, false, false], key);
    assert.ok(now[1].querySelector('[role="status"]').textContent, key);
  }
});

asyncTest('an answered suggestion is as tall as it was, also when its names are saved one by one', async () => {
  const several = await renderWorkspace(clarify([ALEX, OTHER], [['a1', 'alex'], ['a2', 'al'], ['a3', 'lex']]));
  const plain = await renderWorkspace(stateOfMany(3));
  for (const [root, card, action] of [
    [several, itemOf(several, 'ambiguity_group'), 'ambiguity-dismiss'],
    [plain, cardsIn(plain, 'speaker')[1], 'speaker-dismiss'],
    [plain, cardsIn(plain, 'pair')[1], 'speaker-pair-dismiss'],
  ]) {
    card.querySelectorAll('input[data-action="ambiguity-family-select"]').forEach((box) => tick(root, box));
    const tall = card.offsetHeight;
    const group = card.closest('[data-review-group]').dataset.reviewGroup;
    assert.ok(tall > 40, group);
    await press(root, act(card, action));
    const answered = groupOf(root, group).querySelector('[data-answered-card]');
    assert.ok(answered, group);
    assert.strictEqual(answered.offsetHeight, tall, group);
  }
  // Saved, though the page can't be read again: the card is still as tall.
  const unread = await renderWorkspace(clarify([ALEX, OTHER], [['a1', 'alex'], ['a2', 'al'], ['a3', 'lex']]));
  const names = itemOf(unread, 'ambiguity_group');
  names.querySelectorAll('input[data-action="ambiguity-family-select"]').forEach((box) => tick(unread, box));
  const whole = names.offsetHeight;
  unread.journal.holds = (url) => (url.startsWith('/app/curation/api/state') ? jsonReply(500, { error: 'no' }) : null);
  await press(unread, act(names, 'ambiguity-dismiss'));
  await settle();
  assert.deepStrictEqual([unread.journal.sent.length, errorIn(names).length], [3, 1]);
  assert.ok(names.offsetHeight >= whole);
  // One that didn't go through is as tall as what is on it.
  const root = await renderWorkspace(stateOfMany(3));
  root.journal.mode = 'refuse';
  const card = cardsIn(root, 'speaker')[0];
  await press(root, act(card, 'speaker-dismiss'));
  assert.ok(errorIn(card).length === 1 && !card.style.minHeight);
});

const FOUR_WAITING = ['w1', 'w2', 'w3', 'w4'].map((id) => ({ ...ACCOUNT, id }));
const agentCards = (root) => groupOf(root, 'agents').querySelector('.curation-group-items').children
  .filter((child) => child.matches('[data-agent-suggestion]'));
const answerAnother = (root) => press(root, act(itemOf(root, 'entity_ambiguity_set_aside'), 'review-restore'));

asyncTest('however an answer to an agent suggestion went, the card says so in its place, also through a redraw', async () => {
  const refused = (reason, suggestion) => [409, { error: reason, reason_code: reason, ...(suggestion && { suggestion }) }];
  const WAYS = {
    'answered elsewhere': { phase: 'dismissed', action: 'agent-accept', set: { status: 'dismissed' }, reply: () => refused('not_pending') },
    'accepted elsewhere': { phase: 'accepted', action: 'agent-dismiss', set: { status: 'accepted', can_undo: true }, reply: () => refused('not_pending') },
    'changed already': { phase: 'stale', action: 'agent-accept', set: { status: 'stale' }, reply: (card) => refused('already_changed', card) },
    'changed as it was accepted': { phase: 'stale', action: 'agent-accept', set: { status: 'stale' }, reply: (card) => refused('already_changed', { ...card, status: 'pending' }) },
  };
  for (const [name, way] of Object.entries(WAYS)) {
    const root = await renderWorkspace(stateWithEveryGroup(), { cards: FOUR_WAITING });
    const tall = agentCards(root)[1].offsetHeight;
    const three = countOf(root, 'agents').replace('4', '3');
    const held = Object.assign(root.journal.kept.cards[1], way.set);
    root.journal.mode = ['refuse', null];
    root.journal.refusal = way.reply({ ...held });
    const toldInPlace = () => {
      assert.deepStrictEqual(agentCards(root).map((card) => card.dataset.suggestionId), ['w1', 'w2', 'w3', 'w4'], name);
      assert.strictEqual(agentCards(root)[1].dataset.phase, way.phase, name);
      assert.strictEqual(agentCards(root)[1].offsetHeight, tall, name);
      assert.strictEqual(countOf(root, 'agents'), three, name);
    };
    await press(root, act(agentCards(root)[1], way.action));
    await settle();
    toldInPlace();
    await answerAnother(root);
    toldInPlace();
  }
});

asyncTest('what an agent suggestion became is kept when newer ones fill the list of earlier ones', async () => {
  const newer = Array.from({ length: 25 }, (_, index) => ({ ...ACCOUNT, id: `n${index}`, status: 'dismissed' }));
  const root = await renderWorkspace(stateWithEveryGroup(), { cards: [...newer, ...FOUR_WAITING] });
  // Newest made first and a page at a time, as the journal lists them.
  root.journal.holds = (url) => {
    if (!url.startsWith('/app/agents/api/suggestions')) return null;
    const query = new URL(url, 'http://journal.test').searchParams;
    const all = root.journal.kept.cards;
    const from = all.findIndex((one) => one.id === query.get('before')) + 1;
    const rest = all.slice(from).filter((one) => query.get('status').split(',').includes(one.status));
    const items = rest.slice(0, Number(query.get('limit')));
    return jsonReply(200, { items, agents: [], next_cursor: rest.length > items.length ? items.at(-1).id : null });
  };
  await root.comeBack();
  await press(root, act(agentCards(root)[1], 'agent-accept'));
  await press(root, act(agentCards(root)[2], 'agent-dismiss'));
  await answerAnother(root);
  assert.deepStrictEqual(agentCards(root).map((card) => [card.dataset.suggestionId, card.dataset.phase || '']),
    [['w1', ''], ['w2', 'accepted'], ['w3', 'dismissed'], ['w4', '']]);
  await press(root, act(root.querySelector('.sg-earlier'), 'agent-more'));
  assert.strictEqual(root.querySelectorAll('.sg-earlier li').length, 27, 'and they are among the earlier ones');
});

asyncTest('an undo says so wherever the page has the suggestion, and one the journal refuses leaves it accepted', async () => {
  for (const [name, from] of [['its place', (root) => agentCards(root)[1]], ['the earlier ones', (root) => root.querySelector('.sg-earlier li')]]) {
    for (const refuse of [false, true]) {
      const about = `${name}, ${refuse ? 'refused' : 'undone'}`;
      const root = await renderWorkspace(stateWithEveryGroup(), { cards: FOUR_WAITING });
      await press(root, act(agentCards(root)[1], 'agent-accept'));
      await root.comeBack();
      if (refuse) {
        root.journal.mode = ['refuse', null];
        root.journal.refusal = [409, { error: 'undo_refused', reason_code: 'undo_refused', suggestion: { ...root.journal.kept.cards[1], can_undo: false } }];
      }
      await press(root, act(from(root), 'agent-undo'));
      const both = () => {
        const told = [agentCards(root)[1], root.querySelector('.sg-earlier li').querySelector('.sg-receipt')];
        assert.deepStrictEqual(told.map((one) => one?.dataset.phase), Array(2).fill(refuse ? 'accepted' : 'undone'), about);
        assert.ok(told.every((one) => act(one, 'agent-undo') === null), about);
        assert.strictEqual(agentCards(root).length, 4, about);
      };
      both();
      await answerAnother(root);
      both();
    }
  }
});

asyncTest('an undo among the earlier ones: with its reply out the card keeps its place; not confirmed, the row is as the journal has it', async () => {
  for (const mode of ['held', 'commit-no-answer']) {
    const root = await renderWorkspace(stateWithEveryGroup(), { cards: FOUR_WAITING });
    await press(root, act(agentCards(root)[1], 'agent-accept'));
    await root.comeBack();
    root.journal.mode = [mode, null];
    if (mode !== 'held') root.journal.holds = (url) => (url.startsWith('/app/agents') ? jsonReply(500, { error: 'no' }) : null);
    await press(root, act(root.querySelector('.sg-earlier'), 'agent-undo'));
    root.journal.holds = null;
    await answerAnother(root);
    if (mode === 'held') {
      assert.strictEqual(agentCards(root).length, 4);
      root.journal.late.forEach((answer) => answer());
      await settle();
      assert.strictEqual(agentCards(root)[1].dataset.phase, 'undone');
    }
    assert.ok(act(root.querySelector('.sg-earlier'), 'agent-undo') === null, mode);
  }
});

asyncTest('an answered agent suggestion keeps its place and height, also through a redraw and while its reply is out', async () => {
  const waiting = FOUR_WAITING;
  const placed = agentCards;
  const names = (root) => placed(root).map((card) => card.dataset.suggestionId);
  for (const action of ['agent-accept', 'agent-dismiss']) {
    for (const at of [1, 3]) {
      const about = `${action}, ${at}`;
      const root = await renderWorkspace(stateWithEveryGroup(), { cards: waiting });
      const order = names(root);
      assert.strictEqual(order.length, 4);
      const tall = placed(root)[at].offsetHeight;
      const answered = () => {
        assert.deepStrictEqual(names(root), order, about);
        assert.ok(placed(root)[at].matches('.sg-receipt') && placed(root)[at].dataset.phase, about);
        assert.strictEqual(placed(root)[at].offsetHeight, tall, about);
      };
      await press(root, act(placed(root)[at], action));
      answered();
      await root.comeBack();
      answered();
    }
    // Saved, with its reply still out when another answer draws the page again.
    const root = await renderWorkspace(stateWithEveryGroup(), { cards: waiting });
    const order = names(root);
    root.journal.mode = ['held', null];
    await press(root, act(placed(root)[1], action));
    await answerAnother(root);
    assert.deepStrictEqual(names(root), order, `${action}: it waits in its place`);
    root.journal.late.forEach((answer) => answer());
    await settle();
    assert.deepStrictEqual(names(root), order, action);
    assert.ok(placed(root)[1].dataset.phase, `${action}: and says what was saved`);
  }
});

// ---- the strongest few of each group

const LEAD = 'journal.window.facets.curation.review.lead';
const leadOf = (root) => root.querySelector('[data-review-lead]').textContent;
const groupOf = (root, key) => root.querySelector(`[data-review-group="${key}"]`);
const cardsIn = (root, key) => groupOf(root, key).querySelectorAll('[data-curation-item], [data-review-history]');
const countOf = (root, key) => groupOf(root, key).querySelector('[data-group-count]')?.textContent;
const moreIn = (root, key) => act(groupOf(root, key), 'curation-load-more');
const many = (one, count) => Array.from({ length: count }, (_, index) => ({ ...one, key: `${one.kind}-${String(index).padStart(3, '0')}` }));
const stateOfMany = (count) => {
  const state = stateWithEveryGroup();
  const [setAside] = state.set_aside_items;
  return {
    ...state,
    facet_items: many(state.facet_items[0], count).map((item, index) => ({ ...item, name: `Topic ${index}`, evidence: { count: count - index, samples: [] } })),
    ambiguity_groups: Array.from({ length: count }, (_, index) => ({
      ...clone(state.ambiguity_groups[0]), candidate_ids: [`match-${index}`],
      members: [{ ...state.ambiguity_groups[0].members[0], ambiguity_id: `amb-${index}` }],
    })),
    speaker_items: many(state.speaker_items[0], count),
    speaker_candidate_pair_items: many(state.speaker_candidate_pair_items[0], count),
    set_aside_items: many(setAside, count).map((item) => ({ ...item, restore_id: item.key, restore: { ...item.restore, source_slug: item.key } })),
    totals: { ambiguity: count, set_aside: count, pair: count },
  };
};
const ALL_GROUPS = ['facet', 'ambiguity', 'speaker', 'pair', 'set_aside'];

asyncTest('each group shows its strongest twenty, "show more" brings twenty more, and no number says how many wait behind', async () => {
  const root = await renderWorkspace(stateOfMany(45));
  assert.strictEqual(leadOf(root), root.page.JournalI18n.render(LEAD));
  assert.ok(root.journal.reads.every((url) => !url.includes('/state') || url.includes('limit=20&')), 'only a page of each is read');
  for (const key of ALL_GROUPS) {
    const inOrder = () => cardsIn(root, key).map((card) => ['nameKey', 'key', 'groupKey', 'restoreId'].map((id) => card.dataset[id]).find(Boolean));
    const first = inOrder();
    assert.strictEqual(first.length, 20, key);
    const more = moreIn(root, key);
    await press(root, more);
    assert.deepStrictEqual([inOrder().length, inOrder().slice(0, 20)], [40, first], key);
    assert.ok(moreIn(root, key) === more && !more.disabled, key);
    assert.ok(!countOf(root, key), key);
  }
  // What one group shows is its own, also after the page is drawn again.
  await root.comeBack();
  assert.deepStrictEqual(ALL_GROUPS.map((key) => cardsIn(root, key).length), [40, 40, 40, 40, 40]);
  await press(root, moreIn(root, 'pair'));
  assert.deepStrictEqual([cardsIn(root, 'pair').length, moreIn(root, 'pair')], [45, null]);
  assert.strictEqual(root.page.document.activeElement.closest('[data-curation-item]')?.dataset.key, cardsIn(root, 'pair')[40].dataset.key, 'the keyboard goes on to what came');
  await root.comeBack();
  assert.deepStrictEqual(ALL_GROUPS.map((key) => cardsIn(root, key).length), [40, 40, 40, 45, 40]);
});

asyncTest('after an answer a group shows as many as before, the new one last', async () => {
  const answers = {
    facet: ['facet-dismiss', 'facet-accept'], ambiguity: ['ambiguity-group-resolve', 'ambiguity-dismiss'],
    speaker: ['speaker-dismiss'], pair: ['speaker-pair-dismiss'], set_aside: ['review-restore'],
  };
  for (const [key, actions] of Object.entries(answers)) {
    const root = await renderWorkspace(stateOfMany(23));
    const all = () => cardsIn(root, key).map((card) => ['nameKey', 'key', 'groupKey', 'restoreId'].map((id) => card.dataset[id]).find(Boolean));
    let before = all();
    for (const action of [...actions, ...actions].slice(0, 2)) {
      await press(root, act(cardsIn(root, key)[1], action));
      const now = all();
      assert.strictEqual(now.length, 20, `${key}, ${action}`);
      assert.deepStrictEqual(now.slice(0, 19), [before[0], ...before.slice(2)], `${key}, ${action}: nothing else moves`);
      before = now;
    }
    // One short of what is left, and then there is no more to show.
    await press(root, act(cardsIn(root, key)[1], actions[0]));
    assert.deepStrictEqual([all().length, moreIn(root, key)], [20, null], key);
    await press(root, act(cardsIn(root, key)[1], actions[0]));
    assert.strictEqual(all().length, 19, key);
    if (key !== 'set_aside') assert.ok(countOf(root, key).includes('19'), `${key}: few enough to say`);
  }
});

asyncTest('an answer whose group cannot be filled up again stands, and the next "show more" brings what is missing', async () => {
  const root = await renderWorkspace(stateOfMany(45));
  root.journal.holds = (url) => (url.includes('group=pair') ? jsonReply(500, { error: 'no' }) : null);
  await press(root, act(itemOf(root, 'speaker_candidate_pair'), 'speaker-pair-dismiss'));
  assert.deepStrictEqual([cardsIn(root, 'pair').length, errorIn(root).length, moreIn(root, 'pair').disabled], [19, 0, false]);
  await press(root, moreIn(root, 'pair'));
  assert.deepStrictEqual([cardsIn(root, 'pair').length, errorIn(groupOf(root, 'pair')).length], [19, 1], 'pressed for, it says so');
  root.journal.holds = null;
  await press(root, moreIn(root, 'pair'));
  assert.deepStrictEqual([cardsIn(root, 'pair').length, errorIn(root).length], [39, 0]);
});

// With 22 the first read to land brings the last one, and takes "show more" with it.
for (const count of [45, 22]) asyncTest(`two answers in a row of ${count} each make up for one, whichever read lands first`, async () => {
  const root = await renderWorkspace(stateOfMany(count));
  const held = [];
  const wrong = [];
  root.page.logError = (error) => wrong.push(String(error));
  root.journal.holds = (url) => {
    if (!url.includes('group=pair') || held.length > 1) return null;
    const body = root.journal.read(url);
    return new Promise((resolve) => { held.push(() => resolve(jsonReply(200, body))); });
  };
  const before = cardsIn(root, 'pair').map((card) => card.dataset.key);
  await press(root, act(cardsIn(root, 'pair')[0], 'speaker-pair-dismiss'));
  await press(root, act(cardsIn(root, 'pair')[0], 'speaker-pair-dismiss'));
  assert.strictEqual(held.length, 2);
  for (const answer of held.reverse()) {
    answer();
    await settle();
  }
  const now = cardsIn(root, 'pair').map((card) => card.dataset.key);
  assert.deepStrictEqual([now.length, new Set(now).size, now.slice(0, 18)], [20, 20, before.slice(2)]);
  assert.deepStrictEqual([wrong, Boolean(moreIn(root, 'pair'))], [[], count > 22]);
});

asyncTest('facet suggestions that are one facet count together, and that decides where the row stands', async () => {
  const [one] = populatedState.facet_items;
  const row = (key, name, count) => ({ ...one, key, name, evidence: { count, samples: [] } });
  const root = await renderWorkspace({
    ...populatedState,
    facet_items: [row('a', 'Garden', 9), row('b', 'Boat', 6), row('c', 'boat', 5), row('d', 'Choir', 4), row('e', 'Attic', 4)],
  });
  assert.deepStrictEqual(cardsIn(root, 'facet').map((card) => card.dataset.nameKey), ['b', 'a', 'd', 'e']);
});

asyncTest('suggestions in any script stand apart unless the journal says they are one, and a facet made without an answer is found by its title', async () => {
  const [one] = populatedState.facet_items;
  const row = (key, count) => ({ ...one, key, name: key, evidence: { count, samples: [] } });
  const root = await renderWorkspace({
    ...populatedState,
    // A facet an earlier version named for the only Latin letter in its title.
    facet_titles: { ...populatedState.facet_titles, a: '周会A' },
    facet_items: [row('会议A', 9), row('授课A', 6), row('工作', 5)],
  });
  assert.deepStrictEqual(cardsIn(root, 'facet').map((card) => card.dataset.nameKey), ['会议A', '授课A', '工作']);
  root.journal.mode = ['commit-no-answer'];
  await press(root, act(itemOf(root, 'facet_candidate'), 'facet-accept'));
  assert.deepStrictEqual(root.journal.sent.map(({ body }) => body.name_key), ['会议A']);
  assert.deepStrictEqual(cardsIn(root, 'facet').map((card) => card.dataset.nameKey), ['授课A', '工作']);
});

asyncTest('with nothing left to review the page says so, also beside what was set aside, and the keyboard is not lost', async () => {
  const state = stateWithEveryGroup();
  const only = { ...state, facet_items: [], ambiguity_groups: [], speaker_candidate_pair_items: [], totals: { set_aside: 2 } };
  const root = await renderWorkspace({ ...only, set_aside_items: [] });
  assert.strictEqual(leadOf(root), root.page.JournalI18n.render(LEAD));
  await press(root, act(itemOf(root, 'speaker_name_variant'), 'speaker-dismiss'));
  assert.strictEqual(leadOf(root), state.copy.CUR_EMPTY_STATE);
  assert.strictEqual(root.querySelectorAll('[data-curation-item]').length, 0);
  assert.strictEqual(root.page.document.activeElement.tagName, 'SUMMARY');
  const aside = await renderWorkspace({ ...only, speaker_items: [] });
  assert.strictEqual(leadOf(aside), state.copy.CUR_EMPTY_STATE);
  assert.strictEqual(cardsIn(aside, 'set_aside').length, 2);
  assert.ok(!countOf(aside, 'set_aside'), 'and they are not counted');
  // Not known, so not said.
  const unread = await renderWorkspace({ ...only, speaker_items: [] }, { cards: [], holds: (url) => (url.startsWith('/app/agents') ? jsonReply(500, { error: 'no' }) : null) });
  assert.strictEqual(leadOf(unread), '');
});

asyncTest("the agents' suggestions come twenty at a time too, and one that is answered is made up for", async () => {
  const cards = Array.from({ length: 45 }, (_, index) => ({ ...ACCOUNT, id: `s${index}` }));
  const root = await renderWorkspace(populatedState, { cards });
  // The journal pages them after the last one shown.
  root.journal.holds = (url) => {
    const query = new URL(url, 'http://journal.test').searchParams;
    if (!url.startsWith('/app/agents') || query.get('status') !== 'pending') return null;
    const waiting = root.journal.kept.cards.filter((one) => one.status === 'pending');
    const from = query.get('before') ? cards.findIndex((one) => one.id === query.get('before')) + 1 : 0;
    const items = waiting.filter((one) => cards.findIndex((card) => card.id === one.id) >= from).slice(0, Number(query.get('limit')));
    const last = items.at(-1)?.id;
    return jsonReply(200, { items, agents: [{ source: 'abcd1234', label: 'helper', pending_count: waiting.length }], next_cursor: last && last !== waiting.at(-1).id ? last : null });
  };
  await root.comeBack();
  const waiting = () => root.querySelectorAll('[data-action="agent-accept"]').length;
  assert.deepStrictEqual([waiting(), countOf(root, 'agents')], [20, '']);
  await press(root, act(root, 'agent-more'));
  assert.strictEqual(waiting(), 40);
  await press(root, act(cardOf(root, 's3'), 'agent-accept'));
  await press(root, act(cardOf(root, 's4'), 'agent-dismiss'));
  assert.strictEqual(waiting(), 40);
  await root.comeBack();
  assert.strictEqual(waiting(), 40, 'also drawn again');
  await press(root, act(root, 'agent-more'));
  assert.deepStrictEqual([waiting(), root.querySelector('[data-action="agent-more"][data-list="pending"]')], [43, null]);
});

asyncTest('entity merge suggestions do not render; every other group does', async () => {
  const state = stateWithEveryGroup();
  assert.ok(state.entity_items.length > 0, 'fixture carries entity merge suggestions');
  const root = await renderWorkspace(state);
  assert.ok(root.querySelector('[data-review-group="merge"]') === null, 'no merge group');
  assert.deepStrictEqual(root.querySelectorAll('[data-kind="entity_merge"]'), [], 'no entity merge item');
  assert.deepStrictEqual(root.querySelectorAll('[data-curation-batch]'), [], 'no merge batch toolbar');
  const groups = root.querySelectorAll('[data-review-group]').map((group) => group.dataset.reviewGroup);
  assert.deepStrictEqual(groups, ['facet', 'ambiguity', 'speaker', 'pair', 'set_aside']);
  assert.strictEqual(root.querySelectorAll('[data-kind="facet_candidate"]').length, 2);
  assert.strictEqual(root.querySelectorAll('[data-kind="ambiguity_group"]').length, 1);
  assert.strictEqual(root.querySelectorAll('[data-kind="speaker_name_variant"]').length, 1);
  assert.strictEqual(root.querySelectorAll('[data-kind="speaker_candidate_pair"]').length, 1);
  const setAside = root.querySelector('[data-review-group="set_aside"]');
  assert.deepStrictEqual(
    setAside.querySelectorAll('[data-review-history]').map((item) => item.dataset.kind),
    ['entity_merge_set_aside', 'entity_ambiguity_set_aside'],
    'set-aside merge suggestions still offer restore'
  );
  assert.strictEqual(leadOf(root), root.page.JournalI18n.render(LEAD));
});

asyncTest('a journal whose only open suggestions are entity merges has nothing to review', async () => {
  const state = {
    ...populatedState,
    facet_items: [],
    speaker_items: [],
    speaker_candidate_pair_items: [],
    totals: { entity: 75, ambiguity: 0, set_aside: 0, pair: 0 },
  };
  assert.ok(state.entity_items.length > 0, 'fixture carries entity merge suggestions');
  const root = await renderWorkspace(state);
  assert.deepStrictEqual(root.querySelectorAll('[data-review-group]'), []);
  assert.strictEqual(leadOf(root), populatedState.copy.CUR_EMPTY_STATE);
});

asyncTest("the journal's count of suggestions is what the view has, shown or behind \"show more\"", async () => {
  const state = JSON.parse(fs.readFileSync(statePath, 'utf8'));
  const summary = JSON.parse(fs.readFileSync(summaryPath, 'utf8'));
  assert.ok(summary.to_review > 0, 'the seeded journal must have suggestions to review');
  const root = await renderWorkspace(state);
  const inView = root.querySelectorAll('[data-review-group]')
    .filter((group) => group.dataset.reviewGroup !== 'set_aside')
    .reduce((sum, group) => sum + group.querySelectorAll('[data-curation-item]').length + Number(group.dataset.groupUnloaded), 0);
  assert.strictEqual(inView, summary.to_review);
});

(async () => {
  for (const run of asyncCases) await run();
  console.log(`DOM CASES: ${cases} passed`);
})().catch((err) => {
  console.error(err);
  process.exit(1);
});
