// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const manifestDir = process.argv[2];
assert.ok(manifestDir, 'manifest directory argument is required');
const registeredImportItems = process.argv[3] ? JSON.parse(process.argv[3]) : null;

const dateFormatSource = fs.readFileSync(
  path.resolve(manifestDir, '../solstone-core-convey-shell/assets/static/date_format.js'),
  'utf8'
);
const searchHtml = fs.readFileSync(
  path.join(manifestDir, 'assets/search.html'),
  'utf8'
);

class Node {
  constructor(tagName) {
    this.tagName = tagName ? tagName.toUpperCase() : '';
    this.children = [];
    this.attributes = {};
    this._textContent = '';
    this.nodeType = tagName ? 1 : 3;
    this.childNodes = this.children;
  }
  get textContent() {
    if (this.children.length > 0) return this.children.map((c) => c.textContent).join('');
    return this._textContent;
  }
  set textContent(v) {
    this.children = [];
    this._textContent = String(v);
  }
  get className() {
    return this.attributes.class || '';
  }
  set className(v) {
    this.attributes.class = String(v);
  }
  setAttribute(k, v) {
    this.attributes[k] = String(v);
  }
  getAttribute(k) {
    return Object.prototype.hasOwnProperty.call(this.attributes, k) ? this.attributes[k] : null;
  }
  append(...nodes) {
    for (const n of nodes) {
      if (typeof n === 'string') {
        const textNode = new Node('');
        textNode.textContent = n;
        this.children.push(textNode);
      } else if (n && n.nodeType === 11) {
        this.children.push(...n.children);
      } else if (n) {
        this.children.push(n);
      }
    }
  }
  appendChild(child) {
    this.append(child);
    return child;
  }
  replaceChildren(...nodes) {
    this.children.length = 0;
    this.append(...nodes);
  }
  // Walked in a loop, not a closure: while the engine compiles a closure in
  // the background it keeps the closure's matches, and through `parentNode`
  // the tree they came from.
  querySelectorAll(sel) {
    const results = [];
    const pending = [this];
    while (pending.length) {
      const child = pending.pop();
      if (child !== this) {
        const isTag = child.tagName && child.tagName.toLowerCase() === sel.toLowerCase();
        const isClass =
          sel.startsWith('.') &&
          child.attributes.class &&
          child.attributes.class.split(' ').includes(sel.slice(1));
        if (isTag || isClass) results.push(child);
      }
      const kids = child.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
    }
    return results;
  }
  querySelector(sel) {
    return this.querySelectorAll(sel)[0] || new Node('div');
  }
  addEventListener() {}
}

let cases = 0;
async function asyncTest(name, fn) {
  cases += 1;
  try {
    await fn();
  } catch (err) {
    console.error(`FAILED: ${name}`);
    throw err;
  }
}
function test(name, fn) {
  cases += 1;
  try {
    fn();
  } catch (err) {
    console.error(`FAILED: ${name}`);
    throw err;
  }
}

function createSearchEnvironment() {
  const location = { search: '' };
  // The script only registers on the view contract; these cases call its
  // helpers directly.
  const windowObj = { SolViews: { register() {} }, location, addEventListener() {} };
  const doc = {
    createElement: (tag) => new Node(tag),
    createTextNode: (t) => {
      const n = new Node('');
      n.textContent = t;
      return n;
    },
    createDocumentFragment: () => {
      const f = new Node('');
      f.nodeType = 11;
      return f;
    },
    getElementById: () => new Node('div'),
  };

  class DOMParser {
    parseFromString(str) {
      const parsedDoc = { body: new Node('body') };
      for (const [index, part] of str.split(/<strong>(.*?)<\/strong>/g).entries()) {
        if (index % 2) {
          const emphasis = new Node('strong');
          emphasis.append(part);
          parsedDoc.body.append(emphasis);
        } else if (part) parsedDoc.body.append(part.replace(/<[^>]+>/g, ''));
      }
      return parsedDoc;
    }
  }

  const context = vm.createContext({
    window: windowObj,
    document: doc,
    DOMParser,
    URL,
    URLSearchParams,
    Intl,
    location,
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

  const scriptStart = searchHtml.indexOf('<script>') + '<script>'.length;
  const scriptEnd = searchHtml.indexOf('</script>', scriptStart);
  let script = searchHtml.slice(scriptStart, scriptEnd);
  script = script.replace(
    'function renderHit(hit,dayHref){',
    'window.renderHit = renderHit; window.matchesStatus = matchesStatus;\n function renderHit(hit,dayHref){'
  );
  vm.runInContext(script, context);

  return { context, window: windowObj };
}

// Seeded labels are synthetic and never contain the stream name; what a
// label says comes from the table's parts, the way the journal serves it.
function seededSearch() {
  const env = createSearchEnvironment();
  env.window.JournalFormat.installStreamLabels({
    status: 'complete',
    labels: { ja1r: 'LABEL-ONE', phone_audio: 'LABEL-TWO', 'import.oura': 'LABEL-THREE' },
    says: {
      ja1r: { what: 'screen', imported: false },
      phone_audio: { what: 'audio', imported: false },
      'import.oura': { what: null, imported: true },
    },
  });
  return env;
}

function metaSpans(env, hit) {
  const card = env.window.renderHit({ text: 'synthetic text', ts: 1775199600000, ...hit }, '/app/memories/20260403');
  return card.querySelector('.search-meta').querySelectorAll('span');
}

test('experience search shows one range on the journal clock', () => {
  const env = seededSearch();
  const format = env.window.JournalFormat;
  for (const end of ['102200', '']) {
    const spans = metaSpans(env, { ts: null, facet_title: 'studio', experience_times: ['090500', end] });
    const range = format.clockSpan(format.segmentTimeOfDay('090500'), end && format.segmentTimeOfDay(end));
    assert.ok(range);
    assert.deepStrictEqual(spans.map((span) => span.textContent), ['studio', range]);
  }
});

test('renderHit renders seeded stream label with raw name in title attribute', () => {
  const spans = metaSpans(seededSearch(), { stream: 'ja1r', facet_title: 'personal' });
  const streamSpan = spans.find((s) => s.getAttribute('title') === 'ja1r');
  assert.ok(streamSpan, 'stream span carries the stream name as its title');
  assert.strictEqual(streamSpan.textContent, 'LABEL-ONE');
});

test('renderHit drops an agent label the stream label already says, and keeps any other', () => {
  const env = seededSearch();
  const agentShown = (hit) => metaSpans(env, hit).some((s) => s.textContent === hit.agent_label);
  // The indexed agent is a file's basename: "screen", "audio", "imported",
  // or a talent such as "audio_transcript" or "event_transcript".
  assert.strictEqual(agentShown({ stream: 'ja1r', agent_label: 'Screen' }), false);
  assert.strictEqual(agentShown({ stream: 'phone_audio', agent_label: 'Audio' }), false);
  assert.strictEqual(agentShown({ stream: 'import.oura', agent_label: 'Imported' }), false);
  assert.strictEqual(agentShown({ stream: 'ja1r', agent_label: 'Audio' }), true);
  assert.strictEqual(agentShown({ stream: 'phone_audio', agent_label: 'Audio Transcript' }), true);
  assert.strictEqual(agentShown({ stream: 'import.oura', agent_label: 'Event Transcript' }), true);
  assert.strictEqual(agentShown({ stream: 'ja1r', agent: 'screen', agent_label: '⟦Şćřḗḗƞ⟧' }), false);
  assert.strictEqual(agentShown({ stream: 'import.oura', agent: 'imported', agent_label: '⟦Īḿƥǿřŧḗḓ⟧' }), false);
  assert.strictEqual(agentShown({ stream: 'ja1r', agent_label: 'Describe' }), true);
  // An imported conversation is indexed under its stream's name.
  assert.strictEqual(agentShown({ stream: 'import.chat.1a2b', agent: 'import.chat.1a2b', agent_label: 'import.chat.1a2b' }), false);
});

test('a filed note replaces file-derived metadata and keeps the matched entry action', () => {
  const env = seededSearch();
  const hit = {
    day: '20260403', stream: 'import.text', path: '20260403/import.text/090000_300/note_transcript.md',
    agent_label: 'FILE-LABEL', segment: '090000_300', time: '09:00:00',
    text: 'filed text', ts: 1775199600000, entry_id: 21, idx: 0,
  };
  const reading = env.window.renderHit(hit, '/app/memories/20260403');
  const baseline = metaSpans(env, hit).map((span) => span.textContent);
  const item = { kind: 'notes', source: 'imported' };
  const note = env.window.renderHit({ ...hit, item }, '/app/memories/20260403');
  const metadata = note.querySelector('.search-meta').querySelectorAll('span').map((span) => span.textContent);
  assert.ok(baseline.includes(hit.agent_label));
  // One time, however many the hit carries, and never the stored one.
  const clock = env.window.JournalFormat.time(hit.ts);
  const stored = env.window.JournalFormat.segmentTimeOfDay(hit.segment);
  assert.ok(baseline.includes(clock));
  assert.ok(!baseline.includes(stored));
  assert.ok(!baseline.includes(hit.time));
  assert.ok(!metadata.includes(clock));
  assert.ok(!metadata.includes(stored));
  assert.ok(!metadata.includes(hit.agent_label));
  assert.ok(metadata.includes(env.window.JournalFormat.importItem(item)));
  assert.ok(metadata.includes(env.window.JournalFormat.filedDay(hit.day)));
  assert.strictEqual(note.querySelector('.search-excerpt').textContent, reading.querySelector('.search-excerpt').textContent);
  assert.strictEqual(note.querySelector('button').getAttribute('aria-expanded'), 'false');

  const transcript = { kind: 'transcripts', source: 'imported' };
  const timed = metaSpans(env, { ...hit, item: transcript }).map((span) => span.textContent);
  assert.ok(timed.includes(clock));
  assert.ok(!timed.includes(stored));
  assert.ok(!timed.includes(hit.agent_label));
});

test('the count line takes the one form for one match and one day, and the many form otherwise', () => {
  const env = createSearchEnvironment();
  const words = (line) => line.replace(/[0-9,.]/g, ' ').split(/\s+/).filter(Boolean);
  const one = words(env.window.matchesStatus(1, 1));
  assert.ok(one.includes('match') && one.includes('day'), one.join(' '));
  assert.ok(!one.includes('matches') && !one.includes('days'), one.join(' '));
  const many = words(env.window.matchesStatus(1200, 3));
  assert.ok(many.includes('matches') && many.includes('days'), many.join(' '));
});

test('screen-text continuation hits retain their segment citation and direct link', () => {
  const env = seededSearch();
  for (const prefix of ['', 'chronicle/']) {
    const card = env.window.renderHit({
      path: prefix + '20260403/ja1r/090000_300/talents/screen_text.md',
      stream: 'ja1r', segment: '090000_300', minute: '02:05', time: '09:02:05',
      text: 'a continuation chunk without its original heading',
    }, '/app/memories/20260403');
    // The citation is the time the server names, on the page's clock.
    assert.strictEqual(card.querySelector('.search-citation').textContent, env.window.JournalFormat.segmentTimeOfDay('090205'));
    assert.ok(!card.querySelector('.search-meta').textContent.includes('09:02:05'));
    assert.ok(!card.textContent.includes('090000_300'));
    const links = card.querySelectorAll('a');
    assert.strictEqual(links.length, 1);
    assert.strictEqual(links[0].href, '/app/memories/20260403?stream=ja1r#090000_300/md-screen_text/090205');
  }
  const base = '/app/memories/20260403?stream=ja1r#235900_300';
  const link = (time, minute) => env.window.renderHit({
    path: '20260403/ja1r/235900_300/talents/screen_text.md',
    stream: 'ja1r', segment: '235900_300', time, minute, text: 'a match',
  }, '/app/memories/20260403').querySelector('a').href;
  assert.strictEqual(link('00:00:00', '01:00'), base + '/md-screen_text/000000');
  assert.strictEqual(link('23:59:00'), base);
  assert.strictEqual(link('24:00:00', '01:00'), base);
  assert.strictEqual(link(undefined, '01:00'), base);
  const ordinary = env.window.renderHit({
    path: '20260403/ja1r/090000_300/screen.jsonl', stream: 'ja1r', text: 'ordinary',
  }, '/app/memories/20260403');
  assert.strictEqual(ordinary.querySelectorAll('.search-citation').length, 0);
  assert.strictEqual(ordinary.querySelectorAll('a')[0].href, '/app/memories/20260403?stream=ja1r#090000_300');
});

test('anything kept in a moment opens that moment and says when, whichever file it is in', () => {
  const env = seededSearch();
  const card = (path, more) => env.window.renderHit({ path, stream: 'ja1r', text: 'kiln', time: '09:00:00', ...more }, '/app/memories/20260403');
  for (const file of ['talents/sense.json', 'talents/topics.md', 'talents/activity.md', 'talents/screen.json', 'browser_pages.jsonl', 'audio.jsonl']) {
    const shown = card('20260403/ja1r/090000_300/' + file);
    assert.deepStrictEqual(shown.querySelectorAll('a').map((a) => a.href), ['/app/memories/20260403?stream=ja1r#090000_300'], file);
    assert.strictEqual(shown.querySelector('.search-citation').textContent, env.window.JournalFormat.segmentTimeOfDay('090000'), file);
  }
  assert.strictEqual(card('chronicle/20260403/090000_300/talents/activity.md').querySelectorAll('a')[0].href, '/app/memories/20260403#090000_300');
  // A file of the whole day is in no moment.
  assert.strictEqual(card('20260403/talents/pulse.jsonl', { time: undefined }).querySelectorAll('a').length, 0);
});

test('words that came up again name their other times, and each opens its own moment', () => {
  const env = seededSearch();
  const path = (key) => `20260403/desk/${key}_300/talents/activity.md`;
  const hit = (keys) => ({
    path: path('090000'), stream: 'desk', text: 'kiln', time: '09:00:00', idx: 0, entry_id: 1,
    also: keys.map((key) => ({ time: key.replace(/(..)(..)(..)/, '$1:$2:$3'), path: path(key) })),
  });
  const times = (card) => card.querySelector('.search-also').querySelectorAll('a').map((a) => a.href);
  const link = (key) => `/app/memories/20260403?stream=desk#${key}_300`;
  const few = ['091500', '093000'];
  assert.deepStrictEqual(times(env.window.renderHit(hit(few), '')), few.map(link));
  const many = ['091500', '093000', '094500', '100000', '101500', '103000'];
  const card = env.window.renderHit(hit(many), '');
  assert.deepStrictEqual(times(card), many.slice(0, 3).map(link));
  assert.ok(card.querySelector('.search-also').querySelector('button').textContent.includes('3'));
  assert.strictEqual(env.window.renderHit(hit([]), '').querySelectorAll('.search-also').length, 0);
});

test('a place says when it was there, and each other time opens its own row of the map', () => {
  const env = seededSearch();
  const path = '20260403/location.md';
  const row = (key) => `/app/map/20260403#location=${key}`;
  const card = env.window.renderHit({
    path, day: '20260403', text: '<strong>Fernhollow</strong>, Oregon', time: '01:04:00', location_key: 'a1', idx: 0, entry_id: 1,
    also: [{ path, time: '01:09:00', location_key: 'b2' }, { path, time: '12:00:00', location_key: 'c3' }],
  }, '/app/memories/20260403');
  const clock = (time) => env.window.JournalFormat.segmentTimeOfDay(time);
  assert.strictEqual(card.querySelector('.search-citation').textContent, clock('010400'));
  const also = card.querySelector('.search-also').querySelectorAll('a');
  assert.deepStrictEqual(also.map((a) => [a.textContent, a.href]), [[clock('010900'), row('b2')], [clock('120000'), row('c3')]]);
  assert.ok(card.querySelector('.search-actions').querySelectorAll('a').some((a) => a.href === row('a1')));
});

test('each repeated screen match opens at its own heading when known', () => {
  const env = seededSearch();
  const path = (key) => `20260403/desk/${key}_300/talents/screen_text.md`;
  const card = env.window.renderHit({
    path: path('090000'), text: 'kiln', time: '09:00:12', minute: '00:12',
    also: [
      { path: path('100000'), time: '10:02:05', minute: '02:05' },
      { path: path('110000'), time: '11:00:00', minute: '00:00' },
      { path: path('120000'), time: '12:00:00' },
    ],
  }, '');
  const links = card.querySelector('.search-also').querySelectorAll('a');
  assert.deepStrictEqual(links.map((a) => a.href.split('#')[1]), [
    '100000_300/md-screen_text/100205', '110000_300/md-screen_text/110000', '120000_300',
  ]);
});

test('an activity opens at itself on its day, and only when the journal names it', () => {
  const env = seededSearch();
  const card = (more) => env.window.renderHit({
    path: 'facets/home & garden/activities/20260403.jsonl', day: '20260403', agent_label: 'activity',
    text: 'kiln', time: '09:15:00', idx: 1, entry_id: 1, ...more,
  }, '/app/memories/20260403');
  const named = card({ activity_id: 'meeting/1 #2' });
  const facet = 'home%20%26%20garden';
  assert.deepStrictEqual(named.querySelectorAll('a').map((a) => [a.href, a.textContent]), [[
    `/app/activities/20260403?facet=${facet}#${facet}/meeting%2F1%20%232`,
    env.window.JournalI18n.render('journal.window.facets.experiences.action.open.in.activities'),
  ]]);
  assert.strictEqual(named.querySelector('.search-citation').textContent, env.window.JournalFormat.segmentTimeOfDay('091500'));
  assert.strictEqual(card().querySelectorAll('a').length, 0);
});

test('a card says what else of its moment matched, and says nothing when nothing did', () => {
  const env = seededSearch();
  const said = (more) => env.window.renderHit({ path: '20260403/desk/090000_300/talents/activity.md', stream: 'desk', text: 'kiln', ...more }, '')
    .querySelector('.search-meta').querySelectorAll('span').map((span) => span.textContent);
  const line = (kinds) => env.window.JournalI18n.render('journal.window.search.hit.also.matched', [['kinds', kinds]]);
  assert.ok(said({ also_matched: 'topics, names' }).includes(line('topics, names')));
  assert.strictEqual(said({ also_matched: 'topics' }).length, said().length + 1);
});

test('a time inside the words reads on the page clock and no other number changes', () => {
  const env = seededSearch();
  const words = (text) => env.window.renderHit({ path: '20260403/location.md', text }, '').querySelector('.search-excerpt').textContent;
  const at = (clock) => env.window.JournalFormat.segmentTimeOfDay(clock);
  assert.strictEqual(
    words('near <strong>Cafe</strong> 21:15: arrived <strong>21\u000146</strong>, left 00\u000110'),
    `near Cafe 21:15: arrived ${at('214600')}, left ${at('001000')}`,
  );
});

test('a stored control character between numbers is not a time outside a day of places', () => {
  const env = seededSearch();
  const words = (path) => env.window.renderHit({ path, text: '9=65\u000135=A <strong>filled</strong>' }, '').querySelector('.search-excerpt').textContent;
  for (const path of ['20260403/import.text/090000_300/talents/topics.md', '20260403/desk/location.md', 'facets/work/news/20260403.md']) {
    assert.strictEqual(words(path), '9=65\u000135=A filled', path);
  }
});

test('a result that shows its whole entry offers nothing more to read', () => {
  const env = seededSearch();
  const card = (more) => env.window.renderHit({ path: '20260403/desk/090000_300/talents/activity.md', stream: 'desk', text: 'kiln', idx: 0, entry_id: 1, ...more }, '');
  const reads = (shown) => shown.querySelectorAll('button').length;
  assert.deepStrictEqual([reads(card()), reads(card({ whole: true }))], [1, 0]);
  assert.strictEqual(card({ whole: true }).querySelectorAll('a').length, 1);
});

test('an extracted email file opens its own occurrence inside the exchange', () => {
  const env = seededSearch();
  const url = '/app/memories/20261118?stream=import.email&item=' + 'e'.repeat(64) + '#101600_0/transcript';
  const card = env.window.renderHit({
    day: '20261118', stream: 'import.email', agent_label: 'document', text: 'Room seven', attachment_url: url,
    path: '20261118/import.email/101600_0/items/' + 'e'.repeat(64) + '/document_transcript.md',
  }, '/app/memories/20261118');
  assert.ok(card.querySelectorAll('a').some(link => link.href === url));
});

test('a message hit names its item, who wrote it and to whom, and opens the reader at the passage', () => {
  const env = seededSearch();
  const conversation = { file: 'conversation_transcript.jsonl', day: '20261117', first_sent_at: '2026-11-18T01:44:00Z', last_sent_at: '2026-11-18T01:44:00Z', source: 'ChatGPT', content_kind: 'messages' };
  const turn = 'conversation_transcript.jsonl#0-b479';
  const card = env.window.renderHit({
    day: '20261117', stream: 'import.chatgpt', agent_label: 'import.chatgpt',
    path: '20261117/import.chatgpt/184400_300/conversation_transcript.jsonl', idx: 0, entry_id: 2,
    text: 'the <strong>shelves</strong> arrive', ts: null, conversation_item: conversation,
    message: { file: 'conversation_transcript.jsonl', turn_id: turn, sent_at: '2026-11-18T01:44:00Z', is_owner: true, role: 'user', offset: 10109 },
  }, '/app/memories/20261117');
  const meta = card.querySelector('.search-meta').querySelectorAll('span').map((span) => span.textContent);
  assert.ok(meta.includes(env.window.JournalFormat.conversationItem(conversation)), meta.join(' | '));
  assert.ok(meta.includes(env.window.JournalFormat.time('2026-11-18T01:44:00Z')), meta.join(' | '));
  assert.ok(meta.includes(env.window.JournalI18n.render('journal.window.search.message.you')), meta.join(' | '));
  assert.ok(!meta.includes('import.chatgpt'));
  const links = card.querySelectorAll('a');
  assert.strictEqual(links.length, 1);
  assert.strictEqual(links[0].textContent, env.window.JournalI18n.render('journal.window.search.link.transcript'));
  const href = new URL(links[0].href, 'https://journal.example');
  assert.strictEqual(href.pathname, '/app/memories/20261117');
  assert.strictEqual(href.searchParams.get('stream'), 'import.chatgpt');
  assert.strictEqual(href.searchParams.get('turn'), turn);
  assert.strictEqual(href.searchParams.get('at'), '10109');
  assert.strictEqual(href.hash, '#184400_300/transcript');
  assert.strictEqual(card.querySelectorAll('button').length, 0, 'a message opens in the reader, not as a stored record');
});

test('a hit opens the turn the journal names, whichever file holds it', () => {
  const env = seededSearch();
  const links = (hit) => env.window.renderHit({
    day: '20261117', stream: 'lap top', text: 'rename', ts: null, idx: 0, entry_id: 2, ...hit,
  }, '/app/memories/20261117').querySelectorAll('a').map((a) => a.href);
  for (const file of ['claude_code_transcript.jsonl', 'codex_transcript.jsonl']) {
    const path = `chronicle/20261117/lap top/184400_300_a#b/${file}`;
    const message = { file, turn_id: `${file}#3-a&b`, offset: 0 };
    const [link] = links({ path, message });
    const href = new URL(link, 'https://journal.example');
    assert.strictEqual(href.pathname, '/app/memories/20261117');
    assert.deepStrictEqual([...href.searchParams], [['stream', 'lap top'], ['turn', message.turn_id], ['at', '0']]);
    assert.strictEqual(href.hash, '#184400_300_a%23b/transcript');
    const plain = new URL(links({ path, message: { file, turn_id: 't' } })[0], 'https://journal.example');
    assert.strictEqual(plain.searchParams.has('at'), false);
    const attachment = '/app/memories/20261117?stream=x&item=y#z/transcript';
    assert.deepStrictEqual(links({ path, message, attachment_url: attachment }), [attachment]);
    for (const unsettled of [{ path }, { path, message: { file } }]) {
      assert.ok(links(unsettled).every((l) => !l.includes('turn=')), JSON.stringify(unsettled));
    }
  }
});

test('a clock-only message hit reads by date, names recipients, and promises no passage without an offset', () => {
  const env = seededSearch();
  const conversation = { file: 'conversation_transcript.jsonl', day: '20261117', untimed: true, source: 'imported', content_kind: 'messages' };
  const card = env.window.renderHit({
    day: '20261117', stream: 'import.text', path: '20261117/import.text/100200_300/conversation_transcript.jsonl', idx: 1, entry_id: 5,
    text: 'check the <strong>vent</strong>', ts: null, conversation_item: conversation, item: { kind: 'transcripts', source: 'imported' },
    message: { file: 'conversation_transcript.jsonl', turn_id: 't1', author: 'Mira Alder', to: ['Everyone'] },
  }, '/app/memories/20261117');
  const meta = card.querySelector('.search-meta').querySelectorAll('span').map((span) => span.textContent);
  assert.ok(meta.includes(env.window.JournalFormat.filedDay('20261117')), meta.join(' | '));
  assert.ok(meta.includes(env.window.JournalI18n.render('journal.window.search.message.meta', [
    ['sender', 'Mira Alder'], ['recipients', env.window.JournalI18n.render('journal.window.search.message.everyone')],
  ])), meta.join(' | '));
  const href = new URL(card.querySelectorAll('a')[0].href, 'https://journal.example');
  assert.strictEqual(href.searchParams.get('at'), null);
  assert.strictEqual(href.searchParams.get('turn'), 't1');
});

test('a conversation the journal cannot place is labelled so and keeps the stored entry action', () => {
  const env = seededSearch();
  const conversation = { file: 'conversation_transcript.jsonl', day: '20261117', untimed: true, source: 'imported', conversation_state: 'unresolved', reason_code: 'insufficient_evidence' };
  const card = env.window.renderHit({
    day: '20261117', stream: 'import.text', path: '20261117/import.text/130400_300/conversation_transcript.jsonl', idx: 0, entry_id: 9,
    text: '**Mira Alder:** who has the <strong>cart</strong>', ts: null, conversation_item: conversation, item: { kind: 'transcripts', source: 'imported' },
  }, '/app/memories/20261117');
  const meta = card.querySelector('.search-meta').querySelectorAll('span').map((span) => span.textContent);
  assert.ok(meta.includes(env.window.JournalFormat.conversationItem(conversation)), meta.join(' | '));
  assert.strictEqual(card.querySelectorAll('button').length, 1);
  assert.strictEqual(card.querySelector('.search-speaker').textContent, 'Mira Alder:');
});

test('spoken excerpts ignore highlighted sources and speakers when choosing direction', () => {
  const env = seededSearch();
  const excerpt = (file, text, agent = 'audio') => env.window.renderHit({
    day: '20261117', stream: 'desk', agent, path: '20261117/desk/100000_300/' + file, text,
  }, '').querySelector('.search-excerpt');
  const spoken = excerpt('mic_audio.jsonl', '(<strong>mic</strong>) Speaker 2: إن <strong>MTI</strong> في 34 دقيقة.');
  assert.strictEqual(spoken.getAttribute('dir'), 'auto');
  assert.deepStrictEqual(spoken.querySelectorAll('bdi').map(n => n.textContent), ['(mic)', 'Speaker 2:']);
  assert.strictEqual(spoken.textContent, '(mic) Speaker 2: إن MTI في 34 دقيقة.');
  assert.deepStrictEqual(spoken.querySelectorAll('mark').map(n => n.textContent), ['mic', 'MTI']);
  const named = excerpt('audio.jsonl', '<strong>Mira</strong>: هنا.');
  assert.strictEqual(named.querySelector('bdi').textContent, 'Mira:');
  const session = excerpt('session_transcript.jsonl', '[13:03:04] Speaker 2: رسالة Sampleword تجربة.');
  assert.deepStrictEqual(session.querySelectorAll('bdi').map(n => n.textContent), ['[13:03:04]', 'Speaker 2:']);
  const meeting = excerpt('audio.jsonl', '[12:34:48.939] <strong>Granola</strong>: Alex: إن MTI في', 'granola');
  assert.strictEqual(meeting.querySelector('mark').textContent, 'Granola');
  assert.deepStrictEqual(meeting.querySelectorAll('bdi').map(n => n.textContent), ['[12:34:48.939]', 'Granola: Alex:']);
  assert.strictEqual(excerpt('audio.jsonl', 'Meeting notes', 'granola').getAttribute('dir'), null);
  assert.strictEqual(excerpt('talents/audio.md', '(mic) هنا').getAttribute('dir'), null);
  const plain = excerpt('audio.jsonl', 'Listen to 2G Net Radio.');
  assert.strictEqual(plain.getAttribute('dir'), 'auto');
  assert.strictEqual(plain.querySelectorAll('bdi').length, 0);
  assert.strictEqual(excerpt('screen.jsonl', '(mic) هنا', 'screen').getAttribute('dir'), null);
});

test('a spoken hit names its speaker, never stored Markdown or caption voice markup', () => {
  const env = seededSearch();
  const card = (text) => env.window.renderHit({ day: '20261117', stream: 'import.text', path: '20261117/import.text/100000_300/conversation_transcript.jsonl', text }, '/app/memories/20261117');
  for (const text of ['**Mira Alder:** The kiln <strong>shelves</strong> arrive', '&lt;v Mira Alder&gt;The kiln <strong>shelves</strong> arrive&lt;/v&gt;']) {
    const speakers = card(text).querySelectorAll('.search-speaker');
    assert.strictEqual(speakers.length, 1, text);
    assert.strictEqual(speakers[0].textContent, 'Mira Alder:');
  }
  assert.strictEqual(card('no speaker <strong>here</strong>').querySelectorAll('.search-speaker').length, 0);
});

test('fallback assistant and unknown message roles localize while real author names stay literal', () => {
  const env = seededSearch();
  const conversation = { file: 'conversation_transcript.jsonl', day: '20261117', untimed: true, source: 'Claude', content_kind: 'messages' };
  const assistantCard = env.window.renderHit({
    day: '20261117', stream: 'import.claude', path: '20261117/import.claude/100000_300/conversation_transcript.jsonl',
    text: 'hello <strong>world</strong>', conversation_item: conversation,
    message: { file: 'conversation_transcript.jsonl', turn_id: 't1', author: 'Assistant', role: 'assistant', is_owner: false },
  }, '/app/memories/20261117');
  const assistantMeta = assistantCard.querySelector('.search-meta').querySelectorAll('span').map((span) => span.textContent);
  assert.ok(assistantMeta.includes(env.window.JournalI18n.render('journal.window.search.message.assistant')), assistantMeta.join(' | '));

  const unknownCard = env.window.renderHit({
    day: '20261117', stream: 'import.claude', path: '20261117/import.claude/100000_300/conversation_transcript.jsonl',
    text: 'hello <strong>world</strong>', conversation_item: conversation,
    message: { file: 'conversation_transcript.jsonl', turn_id: 't2', author: 'Unknown', role: 'unknown' },
  }, '/app/memories/20261117');
  const unknownMeta = unknownCard.querySelector('.search-meta').querySelectorAll('span').map((span) => span.textContent);
  assert.ok(unknownMeta.includes(env.window.JournalI18n.render('journal.window.search.message.unknown')), unknownMeta.join(' | '));

  const literalCard = env.window.renderHit({
    day: '20261117', stream: 'import.text', path: '20261117/import.text/100000_300/conversation_transcript.jsonl',
    text: 'hello <strong>world</strong>', conversation_item: conversation,
    message: { file: 'conversation_transcript.jsonl', turn_id: 't3', author: 'Assistant' },
  }, '/app/memories/20261117');
  const literalMeta = literalCard.querySelector('.search-meta').querySelectorAll('span').map((span) => span.textContent);
  assert.ok(literalMeta.includes('Assistant'), literalMeta.join(' | '));
});

test('a selected email hit shows singular message · email, recipients with subject, and opens at the passage', () => {
  const env = seededSearch();
  const conversation = {
    file: 'conversation_transcript.jsonl',
    day: '20261118',
    first_sent_at: '2026-11-18T17:16:00Z',
    last_sent_at: '2026-11-18T17:16:00Z',
    source: 'email',
    content_kind: 'messages',
    turn_count: 1,
  };
  const turn = 'conversation_transcript.jsonl#0-e1';
  const card = env.window.renderHit({
    day: '20261118',
    stream: 'import.email',
    path: '20261118/import.email/101600_300/conversation_transcript.jsonl',
    idx: 0,
    entry_id: 1,
    text: "I've attached the <strong>revised agenda</strong>.",
    ts: null,
    conversation_item: conversation,
    message: {
      file: 'conversation_transcript.jsonl',
      turn_id: turn,
      sent_at: '2026-11-18T17:16:00Z',
      is_owner: true,
      to: ['Casey'],
      subject: 'Thursday meeting',
      offset: 27,
    },
  }, '/app/memories/20261118');
  const meta = card.querySelector('.search-meta').querySelectorAll('span').map((span) => span.textContent);
  assert.ok(meta.includes(env.window.JournalFormat.conversationItem(conversation)), meta.join(' | '));
  assert.ok(meta.includes('message · email'), meta.join(' | '));
  const msgMeta = card.querySelector('.search-message-meta').textContent;
  assert.ok(msgMeta.includes('Casey') && msgMeta.includes('Thursday meeting'), msgMeta);
  const href = new URL(card.querySelectorAll('a')[0].href, 'https://journal.example');
  assert.strictEqual(href.searchParams.get('stream'), 'import.email');
  assert.strictEqual(href.searchParams.get('turn'), turn);
  assert.strictEqual(href.searchParams.get('at'), '27');
});

test('Bluesky and Atmosphere social hits show attribution, open transcripts directly, and block non-https external links', () => {
  const env = seededSearch();
  const i18n = env.window.JournalI18n;
  const articleCard = env.window.renderHit({
    day: '20261209',
    stream: 'import.bluesky.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
    path: '20261209/import.bluesky.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/140000_0/social_transcript.md',
    idx: 0,
    entry_id: 1,
    text: 'notes on <strong>local</strong> memory',
    social_item: {
      item_kind: 'article',
      account_handle: 'pub.example',
      author_label: 'Ada Writer',
      title: 'Local-first journals',
      source_url: 'https://pub.example/local-first',
      published_at: '2026-12-09T14:00:00Z',
      uri: 'at://did:plc:pub/site.standard.document/abc',
    },
  }, '/app/memories/20261209');
  assert.strictEqual(articleCard.getAttribute('data-social-kind'), 'article');
  assert.strictEqual(articleCard.querySelector('.search-social-badge').textContent, i18n.render('journal.window.transcripts.social.kind.article'));
  assert.strictEqual(articleCard.querySelector('.search-social-title').textContent, 'Local-first journals');
  const articleLinks = articleCard.querySelectorAll('a');
  assert.strictEqual(articleLinks.length, 2);
  assert.strictEqual(
    articleLinks[0].href,
    '/app/memories/20261209?stream=import.bluesky.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa#140000_0/transcript',
  );
  assert.strictEqual(articleLinks[1].href, 'https://pub.example/local-first');
  assert.strictEqual(articleLinks[1].getAttribute('rel'), 'noopener noreferrer');

  // Unsafe javascript: URL is rejected and reaction attribution separates actor vs original author.
  const repostCard = env.window.renderHit({
    day: '20261210',
    stream: 'import.bluesky.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',
    path: '20261210/import.bluesky.bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb/150000_0/social_transcript.md',
    idx: 0,
    entry_id: 2,
    text: 'reposted <strong>note</strong>',
    social_item: {
      item_kind: 'repost',
      account_handle: 'alice.bsky.social',
      author_label: 'did:plc:orig',
      source_url: 'javascript:alert(1)',
      published_at: '2026-12-10T15:00:00Z',
      uri: 'at://did:plc:alice/app.bsky.feed.repost/xyz',
    },
  }, '/app/memories/20261210');
  const repostMeta = repostCard.querySelector('.search-meta').textContent;
  assert.ok(repostMeta.includes(i18n.render('journal.window.transcripts.social.reposted.by', [['account', '@alice.bsky.social']])));
  assert.ok(!repostMeta.includes('did:'), 'an account code never shows');
  assert.strictEqual(repostCard.querySelectorAll('.search-social-external').length, 0, 'javascript: URL must not render as external link');

  // Untitled WhiteWind article renders WhiteWind badge with no empty .search-social-title,
  // while titled WhiteWind article resolves via URI fallback too.
  const wwUntitledCard = env.window.renderHit({
    day: '20261211',
    stream: 'import.bluesky.cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc',
    path: '20261211/import.bluesky.cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc/160000_0/social_transcript.md',
    idx: 0,
    entry_id: 3,
    text: 'untitled <strong>whitewind</strong> note',
    social_item: {
      item_kind: 'article',
      collection: 'com.whtwnd.blog.entry',
      account_handle: 'pub.example',
      title: null,
      source_url: 'https://pds.example/xrpc/com.atproto.repo.getRecord?repo=did%3Aplc%3Apub&collection=com.whtwnd.blog.entry&rkey=w1',
      published_at: '2026-12-11T16:00:00Z',
      uri: 'at://did:plc:pub/com.whtwnd.blog.entry/w1',
    },
  }, '/app/memories/20261211');
  assert.strictEqual(wwUntitledCard.getAttribute('data-social-kind'), 'article');
  assert.strictEqual(
    wwUntitledCard.querySelector('.search-social-badge').textContent,
    i18n.render('journal.window.transcripts.social.kind.whitewind.article'),
  );
  assert.strictEqual(wwUntitledCard.querySelectorAll('.search-social-title').length, 0);

  const wwUriFallbackCard = env.window.renderHit({
    day: '20261211',
    stream: 'import.bluesky.dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd',
    path: '20261211/import.bluesky.dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd/161000_0/social_transcript.md',
    idx: 0,
    entry_id: 4,
    text: 'titled <strong>whitewind</strong> note',
    social_item: {
      item_kind: 'article',
      account_handle: 'pub.example',
      title: 'Archive Post',
      published_at: '2026-12-11T16:10:00Z',
      uri: 'at://did:plc:pub/com.whtwnd.blog.entry/w2',
    },
  }, '/app/memories/20261211');
  assert.strictEqual(
    wwUriFallbackCard.querySelector('.search-social-badge').textContent,
    i18n.render('journal.window.transcripts.social.kind.whitewind.article'),
  );
  assert.strictEqual(wwUriFallbackCard.querySelector('.search-social-title').textContent, 'Archive Post');
});

test('glow search hits render modality-appropriate meta, speaker prefix only on voice, short time, open glow link, and omit stored-entry disclosure', () => {
  const env = seededSearch();
  const i18n = env.window.JournalI18n;
  env.window.JournalFormat.installStreamLabels({
    status: 'complete',
    labels: {
      glow_dev_1: 'My Glow Phone',
      glow_dev_2: 'Desk Mac · glow',
    },
    says: {
      glow_dev_1: { what: null, imported: false },
      glow_dev_2: { what: null, imported: false },
    },
  });

  // 1. Voice hit: omits modality badge, keeps glow label even when device label contains "glow",
  //    prepends .search-speaker, names one time on the page's clock, ignores hit.ts duplicate,
  //    links to hit.glow_url, and omits raw stored-entry button/pre.
  const voiceCard = env.window.renderHit({
    day: '20261212',
    stream: 'glow_dev_1',
    segment: '091422_38',
    path: '20261212/glow_dev_1/091422_38/glow.json',
    idx: 0,
    entry_id: 42,
    ts: 1797066862,
    agent: 'glow',
    agent_label: i18n.render('journal.window.search.glow.label'),
    modality: 'voice',
    time: '09:14:22',
    at_ms: 0,
    glow_url: '/app/memories/20261212?stream=glow_dev_1#091422_38',
    text: 'the <strong>porch</strong> light is on',
    record: null,
  }, '/app/memories/20261212');
  assert.strictEqual(voiceCard.getAttribute('data-glow-modality'), 'voice');
  const voiceSpans = voiceCard.querySelector('.search-meta').querySelectorAll('span');
  const voiceMeta = voiceSpans.map((s) => s.textContent);
  assert.deepStrictEqual(voiceMeta, [
    i18n.render('journal.window.search.glow.label'),
    'My Glow Phone',
    env.window.JournalFormat.segmentTimeOfDay('091422'),
  ]);
  assert.strictEqual(voiceSpans[1].getAttribute('title'), 'glow_dev_1');
  assert.strictEqual(voiceCard.querySelector('.search-excerpt').getAttribute('dir'), 'auto');
  assert.strictEqual(voiceCard.querySelector('.search-speaker').getAttribute('dir'), 'auto');
  const voiceSpeakers = voiceCard.querySelectorAll('.search-speaker');
  assert.strictEqual(voiceSpeakers.length, 1);
  assert.strictEqual(voiceSpeakers[0].textContent, i18n.render('journal.window.search.message.you') + ':');
  const voiceLinks = voiceCard.querySelectorAll('a');
  assert.strictEqual(voiceLinks.length, 1);
  assert.strictEqual(voiceLinks[0].href, '/app/memories/20261212?stream=glow_dev_1#091422_38');
  assert.strictEqual(voiceLinks[0].textContent, i18n.render('journal.window.search.glow.open'));
  assert.strictEqual(voiceCard.querySelectorAll('button').length, 0);
  assert.strictEqual(voiceCard.querySelectorAll('.search-source').length, 0);

  // 2. Typed hit starting with markdown bold colon must NOT dress up as .search-speaker,
  //    strips trailing " · glow" from stream label, and includes typed modality span.
  const typedCard = env.window.renderHit({
    day: '20261212',
    stream: 'glow_dev_2',
    segment: '091422_38',
    path: '20261212/glow_dev_2/091422_38/glow.json',
    idx: 1,
    entry_id: 43,
    agent_label: i18n.render('journal.window.search.glow.label'),
    modality: 'typed',
    time: '09:15:04',
    at_ms: 42000,
    glow_url: '/app/memories/20261212?stream=glow_dev_2#091422_38',
    text: '**note:** buy <strong>tea</strong>',
    record: null,
  }, '/app/memories/20261212');
  assert.strictEqual(typedCard.getAttribute('data-glow-modality'), 'typed');
  const typedMeta = typedCard.querySelector('.search-meta').querySelectorAll('span').map((s) => s.textContent);
  assert.deepStrictEqual(typedMeta, [
    i18n.render('journal.window.search.glow.label'),
    i18n.render('journal.window.search.glow.modality.typed'),
    'Desk Mac',
    env.window.JournalFormat.segmentTimeOfDay('091504'),
  ]);
  assert.strictEqual(typedCard.querySelectorAll('.search-speaker').length, 0, 'typed hit must never render .search-speaker');

  // 3. Rear, front, and watch-tapped hits show their localized modality spans and zero .search-speaker.
  for (const [modality, key] of [
    ['tapped', 'journal.window.search.glow.modality.tapped'],
    ['rear', 'journal.window.search.glow.modality.rear'],
    ['front', 'journal.window.search.glow.modality.front'],
  ]) {
    const frameCard = env.window.renderHit({
      day: '20261212',
      stream: 'glow_dev_2',
      segment: '091422_38',
      path: '20261212/glow_dev_2/091422_38/glow.json',
      idx: 2,
      entry_id: 44,
      agent_label: i18n.render('journal.window.search.glow.label'),
      modality,
      time: '09:15:30',
      at_ms: 68000,
      glow_url: '/app/memories/20261212?stream=glow_dev_2#091422_38',
      text: '**scene:** <strong>cedar</strong> table',
      record: null,
    }, '/app/memories/20261212');
    assert.strictEqual(frameCard.getAttribute('data-glow-modality'), modality);
    const frameMeta = frameCard.querySelector('.search-meta').querySelectorAll('span').map((s) => s.textContent);
    assert.ok(frameMeta.includes(i18n.render(key)), frameMeta.join(' | '));
    assert.strictEqual(frameCard.querySelectorAll('.search-speaker').length, 0);
  }

  // 4. Negative twin: non-glow hit with path + entry_id still renders the raw stored-entry button/pre.
  const regularCard = env.window.renderHit({
    day: '20261212',
    stream: 'audio_dev',
    path: '20261212/audio_dev/090000_60/audio.jsonl',
    idx: 0,
    entry_id: 99,
    text: 'ordinary <strong>audio</strong> hit',
  }, '/app/memories/20261212');
  assert.strictEqual(regularCard.querySelectorAll('button').length, 1);
  assert.strictEqual(regularCard.querySelectorAll('.search-source').length, 1);
});

test('every DashboardImportItem emitted by kinds.rs renders cleanly in search with distinct source labels', () => {
  const env = seededSearch();
  assert.ok(
    Array.isArray(registeredImportItems) && registeredImportItems.length > 0,
    'registered DashboardImportItem JSON argument is required'
  );
  const bySource = new Map();
  for (const item of registeredImportItems) {
    const label = env.window.JournalFormat.importItem(item);
    assert.ok(label && label.trim().length > 0, `empty importItem label for ${JSON.stringify(item)}`);
    const stream = item.source === 'imported' ? 'import.text' : `import.${item.source}`;
    const card = env.window.renderHit({
      day: '20261215',
      stream,
      path: `20261215/${stream}/090000_300/note_transcript.md`,
      agent_label: 'FILE-LABEL',
      segment: '090000_300',
      time: '09:00:00',
      text: 'imported <strong>memory</strong>',
      ts: 1775199600000,
      entry_id: 7,
      idx: 0,
      item,
    }, '/app/memories/20261215');
    const metadata = card.querySelector('.search-meta').querySelectorAll('span').map((s) => s.textContent);
    assert.ok(metadata.includes(label), `expected ${label} in search metadata for ${JSON.stringify(item)}: ${metadata.join(' | ')}`);
    // Extract the source portion after the middle-dot separator (or full label) so distinct sources must differ.
    if (!bySource.has(item.source)) bySource.set(item.source, label);
  }
  assert.ok(bySource.size >= 10, `expected at least 10 distinct sources, got ${bySource.size}`);
  for (const source of ['old_blogs', 'apple_notes', 'day_one', 'google_keep', 'daylio', 'apple_journal']) {
    assert.ok(bySource.has(source), `missing registered source ${source}`);
  }
  // Distinct note-kind sources must produce distinct rendered labels (prevents a constant stub passing).
  const noteLabels = registeredImportItems
    .filter((item) => item.kind === 'notes')
    .map((item) => env.window.JournalFormat.importItem(item));
  assert.strictEqual(new Set(noteLabels).size, noteLabels.length, `duplicate note labels: ${noteLabels.join(', ')}`);

  // Negative twins: unknown and prototype-property sources fail safely without throwing.
  for (const bad of ['unmapped_future_source', 'toString', 'constructor', '__proto__']) {
    assert.strictEqual(env.window.JournalFormat.importItem({ kind: 'notes', source: bad }), '');
    const card = env.window.renderHit({
      day: '20261215',
      stream: 'import.oura',
      path: '20261215/import.oura/090000_300/note_transcript.md',
      text: 'fallback <strong>hit</strong>',
      ts: 1775199600000,
      item: { kind: 'notes', source: bad },
    }, '/app/memories/20261215');
    const metadata = card.querySelector('.search-meta').querySelectorAll('span').map((s) => s.textContent);
    assert.ok(metadata.includes('LABEL-THREE'), `expected stream label fallback for ${bad}: ${metadata.join(' | ')}`);
  }
});

require('./search_contract_dom.js')({ manifestDir, searchHtml, dateFormatSource, test: asyncTest })
  .then(() => console.log(`DOM CASES: ${cases} passed`))
  .catch((err) => { console.error(err); process.exit(1); });
