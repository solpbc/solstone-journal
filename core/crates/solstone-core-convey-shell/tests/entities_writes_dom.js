// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// What Entities says and keeps when a reply is lost: the real page of
// entities_contract_dom.js over a small journal that counts what it commits.
// entities_workspace_dom.js runs these; alone: node entities_writes_dom.js <crate dir>.

const assert = require('assert');
const { answerQuestion } = require('./question_controls.js');
const { pageEnv, settle, journal: contractJournal, boot, ORIGIN } = require('./entities_contract_dom.js');

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `${name}: ${error.message}`;
    throw error;
  }
}

const json = (status, body) => new Response(JSON.stringify(body), { status });
const refusal = (status, reason, extra) => () => json(status, { error: 'Entity request refused', reason_code: reason, detail: `no: ${reason}`, ...extra });
const noAnswer = () => new TypeError('Failed to fetch');
const cutBody = () => new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status: 200 });

// What becomes of a change the journal has made.
const LOST = {
  'commit then 500': refusal(500, 'entity_operation_failed'),
  'commit then a cut body': cutBody,
  'commit then no answer': noAnswer,
};

const API = '/app/entities/api';
const ONE = `${API}/journal/entity`;
const CHANGED = 'this changed since the page loaded. refresh the page.';

// The journal: `next` decides the reply to the next changes. `commit: false`
// makes no change, and `late` keeps the change for the case to make.
// `entities` goes by folder, and each holds an id, nearly always the same word.
// A read of an entity's record and its notes, and an edit of the record, name
// the folder. Any other request names the id, and is about whoever holds it. One
// from the page also says the folder it showed, which has to be that one.
function entityJournal(env) {
  const base = contractJournal(env.copy);
  const facetOf = (name, extra) => ({ name, title: name === 'home' ? 'Home' : 'Work', color: '#2f6fdd', observation_count: 0, description: '', ...extra });
  const person = (id, extra) => ({
    id, entity_id: id, name: `Person ${id}`, type: 'Person', aka: [], facets: [facetOf('work')], blocked: false, is_principal: false, total_observation_count: 0, ...extra,
  });
  const j = {
    facetOf, person,
    entities: new Map(['p1', 'p2', 'p3'].map((id) => [id, person(id)])),
    history: new Map(),
    faces: new Map(),
    notes: [],
    voices: [],
    linkedin: { connected: '20230105', title: 'Editor', company: 'Fen & Co', exported: '20261203', day: '20230105', stream: 'import.linkedin', segment: '120000_299' },
    detected: [{ name: 'Ada', type: 'Person', count: 2, last_seen: '20261101' }],
    hidden: [{ name: 'Bo', type: 'Person', count: 1, last_seen: '20261101' }],
    trash: [],
    pairs: [],
    commits: [],
    sent: [],
    late: [],
    next: null,
    get: {},
    write: [],
  };
  const gone = () => refusal(404, 'entity_not_found')();
  const holder = (id) => [...j.entities.values()].find((one) => one.entity_id === id)?.id;
  // The folder a request with an id is about, or the journal's refusal.
  const chosen = (id, folder) => {
    const live = holder(id);
    if (folder == null) return live ?? gone();
    if (live === folder) return folder;
    return j.entities.has(folder) ? refusal(409, 'entity_changed', { detail: CHANGED })() : gone();
  };
  // A facet's own entities have only the id.
  const inFacet = ({ entity_id: id, ...entity }) => ({ ...entity, id });
  const historyOf = (id) => j.history.get(id) || [];
  const facetsRead = () => ({ facets: [{ name: 'work', title: 'Work', color: '#2f6fdd' }, { name: 'home', title: 'Home', color: '#2f6fdd' }] });

  const link = (id, facet) => j.entities.get(id)?.facets.find((one) => one.name === facet);
  const linked = (facet) => [...j.entities.values()].filter((entity) => entity.facets.some((one) => one.name === facet && !one.detached));
  const note = (facet, entity, id) => j.notes.find((one) => one.facet === facet && one.entity === holder(entity) && one.id === Number(id));
  const notesRead = (id, query) => {
    const facet = query.get('facet');
    const rows = j.notes.filter((one) => one.entity === id && (!facet || one.facet === facet))
      .map((one) => ({ ...one, facet_title: one.facet, facet_color: '#2f6fdd', source_day: '20261101', edited: false }));
    const live = rows.filter((one) => !one.hidden);
    const [offset, limit] = [Number(query.get('offset') || 0), Number(query.get('limit') || 200)];
    const items = live.slice(offset, offset + limit);
    return { total: live.length, all_count: live.length, offset, limit, has_more: offset + items.length < live.length, items, hidden_items: rows.filter((one) => one.hidden), hidden_count: rows.length - live.length };
  };
  const attach = (id, name, { description = '' } = {}) => {
    const entity = j.entities.get(id);
    entity.facets = [...entity.facets.filter((one) => one.name !== name), facetOf(name, { description, detached: false })];
  };
  const trash = (id) => {
    j.entities.delete(id);
    j.trash.push(`t-${id}`);
    return { id: `t-${id}`, erase_at: null };
  };

  // Each read and change by its method and address.
  const reads = [
    [/^\/app\/entities\/api\/journal\/entity\/([^/]+)\/observations$/, notesRead],
    [/^\/app\/entities\/api\/journal\/entity\/([^/]+)\/linkedin$/, () => ({ connection: j.linkedin })],
    [/^\/app\/entities\/api\/journal\/entity\/([^/]+)\/voice-samples$/, () => ({ total: j.voices.length, items: j.voices, cursor: null })],
    [/^\/app\/entities\/api\/journal\/tidy-up$/, () => ({ id_shaped: { count: 0, members: [], items: [] }, duplicates: { count: j.pairs.length, members: j.pairs, items: j.pairs }, damage: { count: 0, paths: [] } })],
    [/^\/app\/entities\/api\/(work|home)$/, (facet) => ({ attached: linked(facet).map(inFacet), detected: j.detected, hidden: j.hidden })],
    [/^\/app\/entities\/api\/(work|home)\/entity\/([^/]+)$/, (facet, id) => {
      const one = link(holder(id), facet);
      const entity = j.entities.get(one ? holder(id) : id);
      if (!entity) return gone();
      return { entity: { ...(one ? inFacet(entity) : entity), description: one?.description || '', needs_attachment: !one, detached: one?.detached === true }, observations: [] };
    }],
    [/^\/app\/settings\/api\/facets$/, facetsRead],
    [/^\/app\/entities\/api\/journal\/entity\/([^/]+)$/, (id) => (j.entities.has(id) ? { entity: j.entities.get(id) } : gone())],
    [/^\/app\/entities\/api\/journal\/entity\/([^/]+)\/history$/, (id) => ({ entity_id: id, items: historyOf(id) })],
    [/^\/app\/entities\/api\/journal\/entity\/([^/]+)\/faces$/, (id) => j.faces.get(id) || { state: 'none', faces: [], default: null, looks: 0, last_action: null }],
  ];
  const writes = [
    [/^POST \/app\/entities\/api\/merge$/, (body) => {
      const [source, target] = [chosen(body.source_slug, body.source_folder), chosen(body.target_slug, body.target_folder)];
      for (const one of [source, target]) if (one instanceof Response) return one;
      if (!body.commit) return { aliases_added: 1, emails_added: 0, ...j.preview };
      j.commits.push(`merge ${source} ${target}`);
      j.entities.delete(source);
      const operation = { merge_id: `em_${j.commits.length}`, source_id: body.source_slug, target_id: body.target_slug };
      j.history.set(target, [{ kind: 'merge', operation, merge_id: operation.merge_id, merge_state: 'open', ts: '2026-11-12T10:00:00Z' }, ...historyOf(target)]);
      return operation;
    }],
    [/^POST \/app\/entities\/api\/journal\/entity\/([^/]+)\/faces\/(\w+)$/, (body, id, verb) => {
      const panel = j.faces.get(id);
      if (verb === 'undo') {
        if (panel.last_action !== body.token) return refusal(409, 'face_action_changed')();
        j.commits.push('undo');
        j.faces.set(id, { ...panel.before, last_action: null });
        return { state: 'undone' };
      }
      j.commits.push(verb);
      const token = `token-${j.commits.length}`;
      const next = { ...panel, before: panel, last_action: token };
      if (verb === 'choose') Object.assign(next, { state: 'confirmed', default: body.key });
      if (verb === 'dismiss') Object.assign(next, { state: 'dismissed', default: null });
      if (verb === 'reject') next.faces = panel.faces.filter((face) => JSON.stringify(face.key) !== JSON.stringify(body.key));
      j.faces.set(id, next);
      return { token };
    }],
    [/^PUT \/app\/entities\/api\/journal\/entity\/([^/]+)$/, (body, id) => {
      j.commits.push(`identity ${id}`);
      Object.assign(j.entities.get(id), body);
      return { success: true, entity: j.entities.get(id) };
    }],
    [/^DELETE \/app\/entities\/api\/journal\/entity\/([^/]+)$/, (body, id) => {
      j.commits.push(`${body.erase ? 'erase' : 'delete'} ${id}`);
      const moved = trash(id);
      return body.erase ? { success: true, erased: true } : { success: true, trash: moved };
    }],
    [/^POST \/app\/entities\/api\/journal\/delete$/, ({ ids, folders }) => {
      const rows = ids.map((id, i) => ({ id, folder: folders[i], live: chosen(id, folders[i]) }));
      const going = rows.filter((row) => row.live === row.folder);
      if (going.length) j.commits.push(`delete ${going.map((row) => row.folder)}`);
      return {
        done: going.map(({ id, folder }) => ({ id, folder, trash: trash(folder) })),
        failed: rows.filter((row) => row.live !== row.folder).map(({ id, folder, live }) => ({ id, folder, reason: live.status === 404 ? 'gone' : 'changed' })),
      };
    }],
    [/^POST \/app\/settings\/api\/trash\/recover$/, ({ ids }) => {
      j.commits.push(`recover ${ids}`);
      j.trash = j.trash.filter((id) => !ids.includes(id));
      return { done: ids, failed: [] };
    }],
    [/^POST \/app\/entities\/api\/journal\/entity\/([^/]+)\/(block|unblock)$/, (_body, id, verb) => {
      j.commits.push(`${verb} ${id}`);
      j.entities.get(id).blocked = verb === 'block';
      return { success: true };
    }],
    [/^POST \/app\/entities\/api\/journal\/entity\/([^/]+)\/restore$/, (body, id) => {
      j.commits.push(`restore ${id}`);
      j.history.set(id, [{ kind: 'restore', operation: { restored_version_id: body.version_id }, ts: '2026-11-13T10:00:00Z' }, ...historyOf(id)]);
      return { success: true };
    }],
    [/^POST \/app\/entities\/api\/journal\/entity\/([^/]+)\/linkedin$/, (body, id) => {
      j.commits.push(`linkedin ${id} ${body.not_them}`);
      j.linkedin = body.not_them ? null : { connected: '20230105', title: 'Editor' };
      return { connection: j.linkedin };
    }],
    [/^POST \/app\/entities\/api\/journal\/entity\/([^/]+)\/voice-samples\/remove$/, ({ key }, id) => {
      j.commits.push(`voice ${id} ${key}`);
      j.voices = j.voices.filter((one) => one.key !== key);
      return { removed: 1 };
    }],
    [/^POST \/app\/entities\/api\/move$/, (body) => {
      const id = holder(body.entity_id);
      j.commits.push(`move ${id} ${body.from_facet} ${body.to_facet}`);
      attach(id, body.to_facet);
      link(id, body.from_facet).detached = true;
      return { success: true };
    }],
    [/^POST \/app\/entities\/api\/(work|home)\/observe$/, (body, facet) => {
      j.commits.push(`note ${facet}`);
      j.notes.push({ id: 90 + j.commits.length, entity: holder(body.entity_id), facet, content: body.content });
      return { success: true };
    }],
    [/^POST \/app\/entities\/api\/(work|home)\/detected\/(hide|unhide)$/, ({ name }, _facet, verb) => {
      j.commits.push(`${verb} ${name}`);
      const [from, to] = verb === 'hide' ? ['detected', 'hidden'] : ['hidden', 'detected'];
      j[to] = [...j[to], ...j[from].filter((one) => one.name === name)];
      j[from] = j[from].filter((one) => one.name !== name);
      return { success: true, search_queued: true };
    }],
    [/^POST \/app\/entities\/api\/(work|home)$/, (body, facet) => {
      const live = body.entity_id === undefined ? undefined : chosen(body.entity_id, body.folder);
      if (live instanceof Response) return live;
      let entity = live ? j.entities.get(live) : [...j.entities.values()].find((one) => one.name === body.name);
      if (!entity) {
        entity = person(`new-${j.commits.length}`, { name: body.name, facets: [] });
        j.entities.set(entity.id, entity);
      }
      j.commits.push(`attach ${body.name} ${facet}`);
      attach(entity.id, facet, body);
      return { success: true };
    }],
    [/^DELETE \/app\/entities\/api\/(work|home)\/entity\/([^/]+)$/, (_body, facet, id) => {
      j.commits.push(`detach ${holder(id)} ${facet}`);
      link(holder(id), facet).detached = true;
      return { success: true };
    }],
    [/^PUT \/app\/entities\/api\/(work|home)\/entity\/([^/]+)\/description$/, (body, facet, id) => {
      j.commits.push(`describe ${holder(id)} ${facet}`);
      link(holder(id), facet).description = body.description;
      return { success: true };
    }],
    [/^PATCH \/app\/entities\/api\/(work|home)\/entity\/([^/]+)\/observations\/(\d+)$/, (body, facet, entity, id) => {
      j.commits.push(`edit ${facet} ${id}`);
      note(facet, entity, id).content = body.content;
      return { success: true };
    }],
    [/^POST \/app\/entities\/api\/(work|home|garden)\/entity\/([^/]+)\/observations\/(\d+)\/(hide|unhide|move)$/, (body, facet, entity, id, verb) => {
      j.commits.push(`${verb} ${facet} ${id}`);
      const one = note(facet, entity, id);
      if (verb === 'move') Object.assign(one, { facet: body.to_facet, id: 80 });
      else one.hidden = verb === 'hide';
      return { success: true };
    }],
    [/^POST \/app\/curation\/api\/entity\/accept-batch$/, ({ items }) => {
      const { source_slug, target_slug } = items[0];
      if (j.pairNotFound) return { results: [{ status: 'error' }] };
      j.commits.push(`pair ${source_slug}`);
      j.pairs = j.pairs.filter((pair) => pair.pair[0] !== source_slug);
      j.entities.delete(holder(source_slug));
      j.history.set(holder(target_slug), [{ kind: 'merge', operation: { merge_id: 'em_9', source_id: source_slug, target_id: target_slug }, merge_state: 'open', ts: '2026-11-12T10:00:00Z' }, ...historyOf(holder(target_slug))]);
      return { results: [{ status: j.pairUnnoted ? 'error' : 'accepted' }] };
    }],
    [/^POST \/app\/curation\/api\/entity\/dismiss-batch$/, ({ items }) => {
      j.pairs = j.pairs.filter((pair) => !items.some((item) => item.source_slug === pair.pair[0]));
      return { results: items.map(() => ({ status: 'dismissed' })) };
    }],
  ];
  j.reads = reads;
  j.writes = writes;

  const answered = (value) => (value instanceof Response ? value : structuredClone(value));
  const match = (table, line, before = [], after = []) => {
    for (const [pattern, fn] of table) {
      const found = pattern.exec(line);
      if (found) return () => fn(...before, ...found.slice(1).map(decodeURIComponent), ...after);
    }
    return null;
  };
  // What the journal does with an address about one entity's id: that of the
  // folder it is about, or its refusal, which each part of it words its own way.
  const placed = (method, pathname, searchParams) => {
    const [, id, rest = ''] = new RegExp(`^${ONE}/([^/]+)(/.+)?$`).exec(pathname) || [];
    if (!id || rest === '/observations' || (!rest && method === 'GET')) return { pathname };
    const folder = chosen(decodeURIComponent(id), searchParams.get('folder'));
    if (!(folder instanceof Response)) return { pathname: `${ONE}/${encodeURIComponent(folder)}${rest}` };
    if (folder.status === 404) return { refused: rest === '/block' || rest === '/unblock' ? refusal(400, 'entity_operation_failed') : gone };
    if (!rest && method === 'DELETE') return { refused: () => json(409, { success: false, reason: 'changed', error: CHANGED }) };
    if (rest.startsWith('/faces') || rest === '/photo') return { refused: () => json(409, { error: CHANGED, reason_code: 'face_action_changed' }) };
    return { refused: () => folder };
  };
  j.answers = (url, opts) => {
    const { pathname, searchParams } = new URL(url, ORIGIN);
    const method = String(opts?.method || 'GET').toUpperCase();
    const at = placed(method, pathname, searchParams);
    if (method === 'GET') {
      if (j.get[pathname]) return j.get[pathname]();
      if (at.refused) return at.refused();
      const read = match(reads, at.pathname, [], [searchParams]);
      return read ? answered(read()) : base(url, opts);
    }
    const body = opts.body ? JSON.parse(opts.body) : {};
    const commit = at.refused || match(writes, `${method} ${at.pathname}`, [body]) || (() => ({}));
    // A preview of a merge changes nothing.
    if (pathname === `${API}/merge` && !body.commit) return commit();
    j.sent.push(`${method} ${pathname} ${opts.body || ''}`.trim());
    const { next } = j;
    if (!next) return answered(commit());
    if (next.late) j.late.push(commit);
    else if (next.commit !== false) commit();
    return next.reply();
  };
  return j;
}

module.exports = async function entitiesWritesCases(manifestDir) {
  const env = pageEnv(manifestDir);
  const { copy } = env;

  async function open(address, prepare = () => {}, { journal: j = entityJournal(env), storage } = {}) {
    prepare(j);
    const p = await boot(env, address, { answers: j.answers, storage });
    // The page's time moves with the case's clock.
    p.context.Date = class extends Date { static now() { return 1_800_000_000_000 + p.clock.now(); } };
    return Object.assign(p, { j });
  }
  // The link goes for a while, and comes back.
  async function linkBack(p, whileGone = () => {}) {
    p.link(false);
    for (let i = 0; i < 4; i += 1) await pass(p, 60000);
    whileGone();
    p.j.get = {};
    p.link(true);
    for (let i = 0; i < 4; i += 1) await pass(p, 1000);
  }
  // Every read-back a change asks for, and its waits.
  async function pass(p, ms = 0) {
    p.clock.advance(ms);
    await settle();
  }
  const notSent = (p) => p.window.SolWrites.unsettledText('not_sent');
  const unconfirmed = (p) => p.window.SolWrites.unsettledText('unconfirmed');
  const asking = (p) => Boolean(p.q('.convey-question'));
  async function answer(p, yes = true) {
    answerQuestion(p, yes ? true : null);
    await settle();
  }

  const goTo = async (p, address) => {
    p.window.history.pushState(p.window.history.state, '', address);
    p.window.fire({ type: 'popstate' });
    await settle();
  };

  // ---- merging two people

  async function readyToMerge(p) {
    p.type('journal-detail-merge-target', 'Person 1');
    await pass(p, 400);
    p.byId('journal-detail-merge-results').querySelectorAll('button').find((b) => /^Person 1(?!\d)/.test(b.textContent.trim())).click();
    p.byId('journal-detail-merge-btn').click();
    await settle();
  }
  const mergeButton = (p) => p.byId('journal-detail-merge-preview').querySelector('button');
  async function merge(p) {
    mergeButton(p).click();
    await settle();
    await answer(p);
  }
  const trustError = (p) => p.byId('journal-detail-trust-error').textContent;

  for (const [how, reply] of Object.entries({
    ...LOST,
    'commit then a 404': refusal(404, 'entity_not_found'),
    'commit then a 400': refusal(400, 'invalid_request_value'),
    'commit then a 503': refusal(503, 'entity_busy'),
    'commit then the repair envelope': refusal(500, 'entity_operation_failed', { operation_state: 'partially_applied', mutation_applied: true }),
  })) {
    await test(`a merge, ${how}: the merged person opens, with one request`, async () => {
      const p = await open('/app/entities/#p3');
      await readyToMerge(p);
      p.j.next = { reply };
      await merge(p);
      assert.strictEqual(p.location.hash, '#p1');
      assert.strictEqual(p.byId('journal-detail-merge-panel').textContent, copy.ENT_TRUST_MERGE_DONE);
      assert.deepStrictEqual(p.j.commits, ['merge p3 p1']);
      assert.strictEqual(p.j.sent.length, 1);
      assert.strictEqual(p.notices.length, 0);
    });
  }

  await test('a merge that was not made says that nobody can tell, and is only sent again with a yes', async () => {
    const p = await open('/app/entities/#p3');
    await readyToMerge(p);
    p.j.next = { commit: false, reply: refusal(500, 'entity_operation_failed') };
    await merge(p);
    assert.strictEqual(p.location.hash, '#p3');
    assert.strictEqual(trustError(p), unconfirmed(p));
    assert.strictEqual(mergeButton(p).disabled, false);
    p.j.next = null;
    await merge(p);
    assert.strictEqual(p.j.sent.length, 1, 'the second yes is about the earlier one');
    assert.ok(asking(p));
    await answer(p);
    assert.deepStrictEqual(p.j.commits, ['merge p3 p1']);
    assert.strictEqual(p.location.hash, '#p1');
  });

  for (const [name, meanwhile] of Object.entries({
    'the person was deleted elsewhere': (j) => j.entities.delete('p3'),
    'the person was deleted elsewhere, and another was merged': (j) => {
      j.entities.delete('p3');
      j.history.set('p1', [{ kind: 'merge', operation: { merge_id: 'em_0', source_id: 'p9' }, merge_state: 'open', ts: '2026-11-12T10:00:00Z' }]);
    },
    'the person was deleted elsewhere, and an earlier merge of theirs had been undone': (j) => {
      j.entities.delete('p3');
      j.history.set('p1', [{ kind: 'merge', operation: { merge_id: 'em_0', source_id: 'p3' }, merge_state: 'undone', ts: '2026-11-12T10:00:00Z' }]);
    },
    'they were merged before and are there again': (j) => j.history.set('p1', [{ kind: 'merge', operation: { merge_id: 'em_0', source_id: 'p3' }, merge_state: 'open', ts: '2026-11-12T10:00:00Z' }]),
  })) {
    await test(`a merge that was not made, while ${name}: not taken for a merge`, async () => {
      const p = await open('/app/entities/#p3');
      await readyToMerge(p);
      meanwhile(p.j);
      p.j.next = { commit: false, reply: noAnswer };
      await merge(p);
      assert.strictEqual(p.location.hash, '#p3');
      assert.strictEqual(trustError(p), unconfirmed(p));
    });
  }

  await test('a merge that lands after its reply was lost is found by the next press, not made again', async () => {
    const p = await open('/app/entities/#p3');
    await readyToMerge(p);
    p.j.next = { late: true, reply: noAnswer };
    await merge(p);
    assert.strictEqual(trustError(p), unconfirmed(p));
    p.j.late.pop()();
    await merge(p);
    assert.strictEqual(p.location.hash, '#p1');
    assert.strictEqual(p.byId('journal-detail-merge-panel').textContent, copy.ENT_TRUST_MERGE_DONE, 'and it is said to be done');
    assert.strictEqual(p.j.sent.length, 1);
    assert.deepStrictEqual(p.j.commits, ['merge p3 p1']);
  });

  await test('a merge that lands while the owner is asked about sending it again: said to be done, with one request', async () => {
    const p = await open('/app/entities/#p3');
    await readyToMerge(p);
    p.j.next = { late: true, reply: noAnswer };
    await merge(p);
    await merge(p);
    assert.ok(asking(p));
    p.j.late.pop()();
    await answer(p);
    assert.strictEqual(p.location.hash, '#p1');
    assert.strictEqual(p.byId('journal-detail-merge-panel').textContent, copy.ENT_TRUST_MERGE_DONE);
    assert.strictEqual(p.j.sent.length, 1);
  });

  await test('while a merge is out the same two can\'t be merged the other way round, also from a preview made since', async () => {
    const buttons = (p) => p.byId('journal-detail-merge-preview').querySelectorAll('button').map((button) => button.disabled);
    for (const landed of [true, false]) {
      const p = await open('/app/entities/#p3');
      await readyToMerge(p);
      assert.deepStrictEqual(buttons(p), [false, false]);
      p.holds.push((call) => call.body?.commit === true);
      await merge(p);
      assert.deepStrictEqual(buttons(p), [true, true]);
      await readyToMerge(p);
      assert.deepStrictEqual(buttons(p), [true, true], 'the new preview waits too');
      p.holds.length = 0;
      const commit = p.calls.find((call) => call.body?.commit === true);
      if (landed) commit.answer(p.j.answers(commit.url, { method: 'POST', body: JSON.stringify(commit.body) }));
      else commit.answer({ error: 'x' }, 500);
      await settle();
      if (landed) assert.deepStrictEqual([p.location.hash, p.byId('journal-detail-merge-panel').textContent], ['#p1', copy.ENT_TRUST_MERGE_DONE]);
      else assert.deepStrictEqual([trustError(p), buttons(p)], [unconfirmed(p), [false, false]]);
      assert.strictEqual(p.writes().filter((call) => call.body?.commit).length, 1);
    }
  });

  await test('a merge that takes minutes stays open until it is answered', async () => {
    const p = await open('/app/entities/#p3');
    await readyToMerge(p);
    p.holds.push((call) => call.body?.commit === true);
    await merge(p);
    await pass(p, 299000);
    assert.strictEqual(p.byId('journal-detail-trust-error').style.display, 'none');
    assert.strictEqual(mergeButton(p).disabled, true);
    const commit = p.calls.find((call) => call.body?.commit === true);
    commit.answer(p.j.answers(commit.url, { method: 'POST', body: JSON.stringify(commit.body) }));
    await settle();
    assert.strictEqual(p.location.hash, '#p1');
  });

  for (const landed of [true, false]) {
    await test(`a merge whose ${landed ? 'yes' : 'no'} comes after another person was opened leaves that one alone`, async () => {
      const p = await open('/app/entities/#p3');
      await readyToMerge(p);
      p.holds.push((call) => call.body?.commit === true);
      await merge(p);
      p.window.history.pushState(p.window.history.state, '', '/app/entities/#p2');
      p.window.fire({ type: 'popstate' });
      await settle();
      const commit = p.calls.find((call) => call.body?.commit === true);
      if (landed) commit.answer({ merge_id: 'em_1' });
      else commit.answer({ error: 'Entity request refused', reason_code: 'entity_operation_failed' }, 500);
      await settle();
      assert.strictEqual(p.location.hash, '#p2');
      assert.strictEqual(p.byId('journal-detail-name').textContent, 'Person p2');
      assert.strictEqual(p.byId('journal-detail-trust-error').style.display, 'none');
      assert.strictEqual(p.notices.length, landed ? 0 : 1);
      if (!landed) assert.deepStrictEqual([p.notices[0].title, p.notices[0].message], [unconfirmed(p), 'Person p3']);
    });
  }

  // ---- which two a merge preview is about

  // Two people of one name, p1 and p2, seen from p3.
  const namesakes = (j) => {
    ['p1', 'p2'].forEach((id) => { j.entities.get(id).name = 'Alex Reed'; });
    j.get[`${API}/journal/summary`] = () => ({ items: [...j.entities.values()], total: j.entities.size, offset: 0, entity_total: j.entities.size, folder_counts: {}, facet_counts: {} });
  };
  const merges = (p) => p.writes().filter((call) => call.url === `${API}/merge`);
  const pairs = (p, commit) => merges(p).filter((call) => Boolean(call.body.commit) === commit).map(({ body }) => `${body.source_folder} into ${body.target_folder}`);
  const choose = async (p, n) => {
    p.type('journal-detail-merge-target', 'Alex Reed');
    await pass(p, 400);
    p.byId('journal-detail-merge-results').querySelectorAll('button').filter((b) => /Alex Reed/.test(b.textContent))[n - 1].click();
  };
  const preview = async (p) => {
    p.byId('journal-detail-merge-btn').click();
    await settle();
  };
  const swapButton = (p) => p.byId('journal-detail-merge-preview').querySelector('[data-action="swap-merge-direction"]');
  const holdPreviews = (p) => p.holds.push((call) => call.url === `${API}/merge` && !call.body?.commit);
  const reply = async (p, call, fails = false) => {
    if (fails) call.answer({ error: 'no', reason_code: 'entity_busy' }, 503);
    else call.answer(p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body) }));
    await settle();
  };
  // Both are on a tab that isn't open, so what counts is whether each is put up.
  const refused = (p) => p.byId('journal-detail-trust-error').style.display === 'block';
  const noPreview = (p, why) => {
    assert.strictEqual(p.byId('journal-detail-merge-preview').hidden, true, why);
    assert.ok(!mergeButton(p), why);
  };

  await test('each one offered to merge into says what it is', async () => {
    const p = await open('/app/entities/#p3', (j) => { namesakes(j); j.entities.get('p2').type = 'Organization'; delete j.entities.get('p1').type; });
    p.type('journal-detail-merge-target', 'Alex Reed');
    await pass(p, 400);
    const offered = p.byId('journal-detail-merge-results').querySelectorAll('button').filter((b) => /Alex Reed/.test(b.textContent));
    const word = p.window.JournalFormat.entityType;
    offered.forEach((option, index) => {
      assert.ok(option.querySelector('.entity-merge-option-meta')?.textContent.includes(word(['person', 'organization'][index])), option.textContent);
    });
    assert.strictEqual(offered.length, 2);
  });

  await test('two of one name are not told apart by that name', async () => {
    const p = await open('/app/entities/#p1', (j) => { namesakes(j); j.preview = { both_have_profile_pic: true, other_changes_not_previewed: true }; });
    await choose(p, 1);
    await preview(p);
    for (const swapped of [false, true]) {
      if (swapped) {
        swapButton(p).click();
        await settle();
      }
      const panel = p.byId('journal-detail-merge-preview');
      const said = [...panel.querySelectorAll('p'), ...panel.querySelectorAll('button')].map((part) => part.textContent);
      mergeButton(p).click();
      await settle();
      said.push(p.q('.convey-question').textContent);
      await answer(p, false);
      assert.ok(said.length >= 5, said.join(' | '));
      const labels = [...panel.querySelectorAll('button')].map((part) => part.textContent);
      assert.notStrictEqual(labels[0], labels[1]);
      said.forEach((words) => assert.ok(words.split('Alex Reed').length <= 2, words));
      labels.forEach((words) => assert.ok(!words.includes('Alex Reed'), words));
      // The picked one's details stay until the owner swaps, and the words agree.
      assert.strictEqual(pairs(p, false).at(-1), swapped ? 'p2 into p1' : 'p1 into p2');
      const say = (id, picked) => p.window.JournalI18n.render(`journal.window.entities.trust.merge.${id}.same.name${picked ? '.picked' : ''}`);
      assert.strictEqual(labels[1], say('swap', swapped));
      assert.strictEqual(said.filter((words) => words.includes(say('preview.photo.conflict', !swapped))).length, 2, said.join(' | '));
      const asks = (picked) => p.window.JournalI18n.render(`journal.window.entities.trust.merge.confirm.same.name${picked ? '.picked' : ''}`, [['target_name', 'Alex Reed']]);
      assert.ok(said.at(-1).includes(asks(!swapped)), said.at(-1));
      assert.notStrictEqual(asks(true), asks(false));
    }
    assert.deepStrictEqual(p.j.commits, []);
  });

  for (const [how, change] of Object.entries({
    'choosing the other one of the same name': (p) => choose(p, 2),
    'choosing the other one from the list, without typing,': async (p) => {
      p.doc.dispatch(p.byId('journal-detail-merge-target'), { type: 'keydown', key: 'ArrowDown', preventDefault() {} });
      await pass(p, 400);
      p.byId('journal-detail-merge-results').querySelectorAll('button').filter((b) => /Alex Reed/.test(b.textContent))[1].click();
    },
    'typing over the name': async (p) => { p.type('journal-detail-merge-target', 'Alex'); await settle(); },
  })) {
    await test(`${how} takes down the merge preview of the first`, async () => {
      const p = await open('/app/entities/#p3', namesakes);
      await choose(p, 1);
      await preview(p);
      assert.ok(mergeButton(p));
      await change(p);
      noPreview(p, 'the first one\'s merge can\'t be pressed any more');
      await choose(p, 2);
      await preview(p);
      await merge(p);
      assert.deepStrictEqual([pairs(p, false), pairs(p, true)], [['p3 into p1', 'p3 into p2'], ['p3 into p2']]);
      assert.deepStrictEqual(p.j.commits, ['merge p3 p2']);
    });
  }

  for (const fails of [false, true]) {
    await test(`a merge preview whose ${fails ? 'refusal' : 'answer'} comes after the other one of the same name was chosen draws nothing`, async () => {
      const p = await open('/app/entities/#p3', namesakes);
      holdPreviews(p);
      await choose(p, 1);
      await preview(p);
      await choose(p, 2);
      const [first] = merges(p);
      await reply(p, first, fails);
      noPreview(p);
      assert.strictEqual(refused(p), false);
      await preview(p);
      const [, second] = merges(p);
      assert.strictEqual(p.byId('journal-detail-merge-btn').disabled, true, 'the second one is being read');
      await reply(p, second);
      await merge(p);
      assert.deepStrictEqual(pairs(p, true), ['p3 into p2']);
    });

    await test(`a merge preview whose ${fails ? 'refusal' : 'answer'} comes after a later one leaves that one up`, async () => {
      const p = await open('/app/entities/#p3', namesakes);
      holdPreviews(p);
      await choose(p, 1);
      await preview(p);
      await choose(p, 2);
      await preview(p);
      const [first, second] = merges(p);
      await reply(p, second);
      await reply(p, first, fails);
      assert.strictEqual(refused(p), false);
      await merge(p);
      assert.deepStrictEqual(pairs(p, true), ['p3 into p2']);
    });

    await test(`while a merge is being turned round nothing can be merged, and ${fails ? 'a refusal leaves it as it was' : 'then it goes the other way'}`, async () => {
      const p = await open('/app/entities/#p3', namesakes);
      await choose(p, 1);
      await preview(p);
      holdPreviews(p);
      swapButton(p).click();
      await settle();
      assert.deepStrictEqual([mergeButton(p).disabled, swapButton(p).disabled], [true, true]);
      await reply(p, merges(p).at(-1), fails);
      assert.deepStrictEqual([mergeButton(p).disabled, swapButton(p).disabled], [false, false]);
      assert.strictEqual(refused(p), fails);
      await merge(p);
      assert.deepStrictEqual(pairs(p, true), [fails ? 'p3 into p1' : 'p1 into p3']);
    });

    await test(`a merge being turned round whose ${fails ? 'refusal' : 'answer'} comes after the other one of the same name was chosen draws nothing`, async () => {
      const p = await open('/app/entities/#p3', namesakes);
      await choose(p, 1);
      await preview(p);
      holdPreviews(p);
      swapButton(p).click();
      await choose(p, 2);
      await reply(p, merges(p).at(-1), fails);
      noPreview(p);
      assert.strictEqual(refused(p), false);
      assert.strictEqual(p.byId('journal-detail-merge-btn').disabled, false);
    });
  }

  await test('a yes to merge the first, after the other one of the same name was chosen, sends nothing', async () => {
    const p = await open('/app/entities/#p3', namesakes);
    await choose(p, 1);
    await preview(p);
    mergeButton(p).click();
    await settle();
    assert.ok(asking(p));
    await choose(p, 2);
    await answer(p);
    assert.deepStrictEqual(pairs(p, true), []);
    assert.deepStrictEqual(p.j.commits, []);
    await preview(p);
    await merge(p);
    assert.deepStrictEqual(pairs(p, true), ['p3 into p2']);
  });

  await test('a merge that may have been made, asked about again after the other one of the same name was chosen: a yes sends nothing', async () => {
    const p = await open('/app/entities/#p3', namesakes);
    await choose(p, 1);
    await preview(p);
    p.j.next = { commit: false, reply: noAnswer };
    await merge(p);
    p.j.next = null;
    p.holds.push((call) => /\/history/.test(call.url));
    await merge(p);
    await choose(p, 2);
    p.holds.length = 0;
    for (const call of p.calls.filter((one) => /\/history/.test(one.url) && !one.settled)) await reply(p, call);
    assert.ok(asking(p), 'the change is asked about again');
    await answer(p);
    assert.deepStrictEqual([pairs(p, true), p.j.commits], [['p3 into p1'], []]);
  });

  await test('a merge that may have been made, asked about again on another page: a yes sends nothing', async () => {
    for (const address of ['/app/entities/', '/app/entities/?facet=work#p2', '/app/entities/#p2']) {
      const p = await open('/app/entities/#p3', namesakes);
      await choose(p, 1);
      await preview(p);
      p.j.next = { commit: false, reply: noAnswer };
      await merge(p);
      p.j.next = null;
      p.holds.push((call) => /\/history/.test(call.url));
      await merge(p);
      await goTo(p, address);
      p.holds.length = 0;
      for (const call of p.calls.filter((one) => /\/history/.test(one.url) && !one.settled)) await reply(p, call);
      assert.ok(asking(p), address);
      await answer(p);
      assert.deepStrictEqual([pairs(p, true), p.j.commits], [['p3 into p1'], []], address);
    }
  });

  await test('while a merge is being turned round, the end of another one doesn\'t let it be made', async () => {
    const p = await open('/app/entities/#p3', namesakes);
    await choose(p, 1);
    await preview(p);
    p.holds.push((call) => call.body?.commit === true);
    await merge(p);
    await choose(p, 2);
    await preview(p);
    holdPreviews(p);
    swapButton(p).click();
    await settle();
    merges(p).find((call) => call.body.commit).answer({ error: 'x' }, 500);
    await settle();
    assert.deepStrictEqual([mergeButton(p).disabled, swapButton(p).disabled], [true, true]);
    await reply(p, merges(p).at(-1));
    assert.deepStrictEqual([mergeButton(p).disabled, swapButton(p).disabled], [false, false]);
  });

  await test('a voice sample removed while the owner is asked about a merge: its counts are out of date, and a yes sends nothing', async () => {
    const p = await open('/app/entities/#p3', (j) => {
      namesakes(j);
      j.entities.get('p3').has_voiceprint = true;
      j.voices = [{ key: 's1', day: '20261112', stream: 'mic', stream_layout: 'named', segment_key: '120000_300', source: 'audio', sentence_id: 7 }];
    });
    p.byId('journal-tab-voice').click();
    await settle();
    await choose(p, 1);
    await preview(p);
    p.holds.push((call) => /\/voice-samples\/remove/.test(call.url));
    const row = p.byId('journal-panel-voice').querySelector('.voice-sample-row');
    row.querySelectorAll('button').find((b) => b.textContent === copy.ENT_VOICE_REMOVE).click();
    row.querySelector('.voice-sample-confirm-remove').click();
    await settle();
    mergeButton(p).click();
    await settle();
    await reply(p, p.calls.find((call) => /\/voice-samples\/remove/.test(call.url)));
    noPreview(p);
    await answer(p);
    assert.deepStrictEqual(pairs(p, true), []);
    assert.strictEqual(p.byId('journal-detail-merge-btn').disabled, false, 'the one chosen is still there to read again');
  });

  await test('a merge preview read again is gone until it is there', async () => {
    const p = await open('/app/entities/#p3', namesakes);
    await choose(p, 1);
    await preview(p);
    holdPreviews(p);
    await preview(p);
    noPreview(p);
    await reply(p, merges(p).at(-1));
    await merge(p);
    assert.deepStrictEqual(pairs(p, true), ['p3 into p1']);
  });

  await test('a merge preview asked for on a page the owner left draws nothing there when they are back', async () => {
    for (const by of ['/app/entities/#p2', '/app/entities/?facet=work#p3', '/app/entities/']) {
      const p = await open('/app/entities/#p3', namesakes);
      holdPreviews(p);
      await choose(p, 1);
      await preview(p);
      const [first] = merges(p);
      for (const address of [by, '/app/entities/#p3']) {
        p.window.history.pushState(p.window.history.state, '', address);
        p.window.fire({ type: 'popstate' });
        await settle();
        if (address.endsWith('#p2')) assert.strictEqual(p.byId('journal-detail-merge-btn').disabled, true, 'nobody is chosen there');
      }
      await reply(p, first);
      noPreview(p, by);
      assert.strictEqual(p.byId('journal-detail-merge-btn').disabled, true, 'nobody is chosen');
    }
  });

  await test('a suggested merge replaces the one chosen by name', async () => {
    const p = await open('/app/entities/#p3', (j) => {
      namesakes(j);
      j.get[`${ONE}/p3`] = () => ({ entity: j.entities.get('p3'), open_merge_suggestions: [{ other_id: 'p2', other_dir: 'p2', other_name: 'Alex Reed', bases: [], facets: [] }] });
    });
    await choose(p, 1);
    await preview(p);
    holdPreviews(p);
    p.byId('journal-detail-suggestions').querySelector('button').click();
    await settle();
    noPreview(p, 'the one chosen by name is gone while the suggested one is read');
    await reply(p, merges(p).at(-1));
    await merge(p);
    assert.deepStrictEqual(pairs(p, true), ['p3 into p2']);
  });

  // ---- the photo of a person

  const face = (n) => ({ key: { day: '20261103', segment_key: `09000${n}_300`, frame_id: n, face_idx: 0 }, crop_url: `/crop/${n}`, source: 'box', day: '20261103', category: 'meeting', quality: 1 });
  const withFaces = (j) => {
    j.entities.set('p1', j.person('p1', { photo_state: 'possible' }));
    j.faces.set('p1', { state: 'possible', faces: [face(1), face(2)], default: null, looks: 2, last_action: null });
  };
  const faceButtons = (p, action) => p.byId('journal-detail-photo').querySelectorAll('button').filter((b) => b.dataset.facesAction === action);
  const faceLine = (p, kind) => p.byId('journal-detail-photo').querySelectorAll('p').find((line) => line.dataset.facesLine === kind);
  const FACES = {
    'choosing a photo': { press: (p) => faceButtons(p, 'choose')[0].click(), commit: 'choose', done: 'journal.window.entities.faces.done.chosen' },
    'turning a face down': { press: (p) => faceButtons(p, 'reject')[0].click(), commit: 'reject', done: 'journal.window.entities.faces.done.rejected' },
    'saying none of these': { press: (p) => faceButtons(p, 'dismiss')[0].click(), commit: 'dismiss', done: 'journal.window.entities.faces.done.dismissed' },
  };

  for (const [name, change] of Object.entries(FACES)) {
    for (const [how, reply] of Object.entries(LOST)) {
      await test(`${name}, ${how}: told as done, once, and its undo goes back to where it was`, async () => {
        const p = await open('/app/entities/#p1', withFaces);
        p.j.next = { reply };
        change.press(p);
        await settle();
        assert.ok(faceLine(p, 'status').textContent.startsWith(p.window.JournalI18n.render(change.done, [['entity_name', 'Person p1']])));
        assert.ok(!faceLine(p, 'error'));
        assert.deepStrictEqual(p.j.commits, [change.commit]);
        assert.strictEqual(p.j.sent.length, 1);
        p.j.next = null;
        faceButtons(p, 'undo')[0].click();
        await settle();
        assert.strictEqual(p.j.faces.get('p1').state, 'possible');
        assert.strictEqual(faceButtons(p, 'choose').length, 2);
      });
    }

    await test(`${name}, not made: the faces are read again and the same press asks before it goes again`, async () => {
      const p = await open('/app/entities/#p1', withFaces);
      p.j.next = { commit: false, reply: refusal(500, 'faces_read_failed') };
      change.press(p);
      await settle();
      assert.ok(faceLine(p, 'error').textContent.startsWith(unconfirmed(p)));
      assert.strictEqual(faceButtons(p, 'retry').length, 0, 'nothing on offer sends it again');
      faceButtons(p, 'refresh')[0].click();
      await settle();
      assert.ok(!faceLine(p, 'error'));
      p.j.next = null;
      change.press(p);
      await settle();
      assert.ok(asking(p));
      assert.strictEqual(p.j.sent.length, 1);
      await answer(p);
      assert.deepStrictEqual(p.j.commits, [change.commit]);
    });
  }

  await test('faces that change by themselves are not taken for the owner\'s choice', async () => {
    const [first, second] = [face(1), face(2)];
    for (const [name, now] of Object.entries({
      'choosing a photo': { state: 'confirmed', faces: [first, second], default: first.key },
      'turning a face down': { state: 'possible', faces: [second], default: null },
      'saying none of these': { state: 'dismissed', faces: [first, second], default: null },
    })) {
      const p = await open('/app/entities/#p1', withFaces);
      p.j.next = { commit: false, reply: noAnswer };
      p.j.faces.set('p1', { ...now, looks: 2, last_action: null });
      FACES[name].press(p);
      await settle();
      assert.ok(faceLine(p, 'error')?.textContent.startsWith(unconfirmed(p)), name);
    }
  });

  await test('undoing a photo that was changed elsewhere meanwhile: not told as undone', async () => {
    const p = await open('/app/entities/#p1', withFaces);
    FACES['choosing a photo'].press(p);
    await settle();
    p.j.next = { commit: false, reply: noAnswer };
    p.j.faces.set('p1', { ...p.j.faces.get('p1'), last_action: 'another' });
    faceButtons(p, 'undo')[0].click();
    await settle();
    assert.ok(faceLine(p, 'error').textContent.startsWith(unconfirmed(p)));
  });

  await test('a photo that isn\'t saved, with another person open: a notice names whose, and that person\'s faces stay', async () => {
    const p = await open('/app/entities/#p1', (j) => {
      withFaces(j);
      j.entities.set('p2', j.person('p2', { photo_state: 'possible' }));
      j.faces.set('p2', { state: 'possible', faces: [face(3)], default: null, looks: 1, last_action: null });
    });
    p.holds.push((call) => call.method !== 'GET');
    FACES['choosing a photo'].press(p);
    await settle();
    p.window.history.pushState(p.window.history.state, '', '/app/entities/#p2');
    p.window.fire({ type: 'popstate' });
    await settle();
    p.writes().at(-1).answer({ error: 'Entity request refused' }, 500);
    await settle();
    assert.deepStrictEqual([p.notices.at(-1).title, p.notices.at(-1).message], [unconfirmed(p), 'Person p1']);
    assert.ok(!faceLine(p, 'error'));
    assert.strictEqual(faceButtons(p, 'choose').length, 1);
  });

  await test('undoing a photo, commit then 500: told as undone, with one request', async () => {
    const p = await open('/app/entities/#p1', withFaces);
    FACES['choosing a photo'].press(p);
    await settle();
    p.j.sent.length = 0;
    p.j.next = { reply: refusal(500, 'faces_read_failed') };
    faceButtons(p, 'undo')[0].click();
    await settle();
    assert.strictEqual(faceLine(p, 'status').textContent, p.window.JournalI18n.render('journal.window.entities.copy.faces.undone'));
    assert.strictEqual(p.j.sent.length, 1);
    assert.deepStrictEqual(p.j.commits, ['choose', 'undo']);
  });

  await test('faces already drawn stay when a read of them is lost', async () => {
    const p = await open('/app/entities/#p1', withFaces);
    p.j.next = { commit: false, reply: refusal(409, 'face_action_changed') };
    FACES['choosing a photo'].press(p);
    await settle();
    p.j.get[`${ONE}/p1/faces`] = noAnswer;
    p.link(false);
    faceButtons(p, 'refresh')[0].click();
    await pass(p, 60000);
    assert.strictEqual(faceButtons(p, 'choose').length, 2);
    assert.strictEqual(faceLine(p, 'error').dataset.facesError, 'ENT_FACES_LOAD_FAILED');
  });

  // ---- everything else an entity's page and a facet's page change
  //
  // `press` makes the change `commit`; `saved` says what the page shows once it
  // is made; `failed` is where the page says that it isn't. `item` is what a
  // notice calls it when the owner has moved on. One with `again` may go again
  // on a second press; the others ask first. `already` is the refusal that can
  // also mean it was made before.

  const ONLY = (p, selector, root = p.doc) => root.querySelector(selector);
  const noteRow = (p) => ONLY(p, '.observation-item', p.byId('journal-detail-moments'));
  const noteDo = (p, action) => {
    if (noteRow(p).querySelector('.note-action-tray').hidden) noteRow(p).querySelector('.note-menu-btn').click();
    noteRow(p).querySelector(`[data-note-action="${action}"]`).click();
  };
  const withNote = (j) => { j.notes = [{ id: 1, entity: 'p1', facet: 'work', content: 'runs planning' }]; };
  const facetsBox = (p) => p.byId('journal-detail-facets');
  const facetDo = (p, action) => ONLY(p, `[data-facet-action="${action}"]`, facetsBox(p)).click();
  const facetNamed = (p, id, facet) => p.j.entities.get(id).facets.find((one) => one.name === facet);
  const lineOf = (id) => (p) => (p.byId(id).style.display === 'none' ? '' : p.byId(id).textContent);
  const lastNotice = (p) => p.notices.at(-1)?.title || '';
  const openDelete = async (p) => {
    p.byId('journal-detail-delete-btn').click();
    await settle();
  };
  const submit = (p, id) => p.doc.dispatch(p.byId(id), { type: 'submit', preventDefault() {} });

  const withPairs = (...of) => (j) => {
    j.pairs = of;
    of.forEach(({ pair: ids }) => ids.forEach((id) => j.entities.set(id, j.person(id))));
  };
  const pair = (n) => ({ pair: [`s${n}`, `t${n}`], names: [`S${n}`, `T${n}`], rows: [{ facet: 'work', source_slug: `s${n}`, target_slug: `t${n}` }] });
  const pairStatus = async (p, action) => {
    const panel = p.byId('journal-dups-panel');
    panel.querySelectorAll('.journal-dup-row input').forEach((box) => {
      box.checked = true;
      p.doc.dispatch(box, { type: 'change' });
    });
    panel.querySelector(`[data-action="${action}"]`).click();
    await settle();
    if (action === 'dup-merge') panel.querySelector('[data-action="dup-merge-confirm"]').click();
    for (let i = 0; i < 20; i += 1) await pass(p, 1000);
    return panel.querySelector('[data-tidy-state="dup-status"]').textContent;
  };
  const say = (p, id, t) => p.window.JournalI18n.render(`journal.window.entities.${id}`, t ? [['total_quantity', p.window.JournalI18n.cardinalQuantity(t)], ['total', String(t)]] : []);

  const CHANGES = {
    'renaming an entity': {
      at: '/app/entities/#p1', commit: 'identity p1', refuse: [400, 'invalid_entity_type'], again: true, item: 'New Name',
      press: (p) => {
        p.byId('journal-detail-edit-name').value = 'New Name';
        submit(p, 'journal-detail-edit-form');
      },
      saved: (p) => p.byId('journal-detail-name').textContent === 'New Name' && p.byId('journal-detail-save-btn').classList.contains('saved'),
      failed: lineOf('journal-detail-edit-error'),
      kept: (p) => p.byId('journal-detail-edit-name').value === 'New Name' && !p.byId('journal-detail-save-btn').disabled,
    },
    'restoring a version': {
      at: '/app/entities/#p1', commit: 'restore p1', refuse: [400, 'invalid_request_value'], item: 'Person p1',
      // It was restored once before, which proves nothing about this time.
      prepare: (j) => j.history.set('p1', [
        { kind: 'restore', operation: { restored_version_id: 'v1' }, ts: '2026-11-12T11:00:00Z' },
        { kind: 'edit', version_id: 'v1', restore_available: true, ts: '2026-11-12T10:00:00Z' },
      ]),
      press: async (p) => {
        p.byId('journal-tab-manage').click();
        await settle();
        p.byId('journal-panel-manage').querySelectorAll('button').find((b) => b.textContent === copy.ENT_TRUST_RESTORE_ACTION).click();
        await settle();
        await answer(p);
      },
      saved: (p) => p.byId('journal-detail-history').querySelectorAll('.entity-trust-row').length === 3 && p.visible('journal-panel-manage'),
      failed: lineOf('journal-detail-trust-error'),
    },
    'hiding an entity': {
      at: '/app/entities/#p1', commit: 'block p1', refuse: [409, 'entity_record_damaged'], item: 'Person p1',
      press: (p) => p.byId('journal-detail-block-btn').click(),
      saved: (p) => p.visible('journal-entities-view') && lastNotice(p) === p.window.JournalI18n.render('journal.window.entities.hide.done.count', [['hidden_quantity', p.window.JournalI18n.cardinalQuantity(1)], ['hidden', '1']]),
      failed: lineOf('block-action-error'),
      kept: (p) => !p.byId('journal-detail-block-btn').disabled,
    },
    'unhiding an entity': {
      at: '/app/entities/#p1', commit: 'unblock p1', already: [400, 'entity_operation_failed'], refuse: [400, 'invalid_request_value'], item: 'Person p1',
      prepare: (j) => { j.entities.get('p1').blocked = true; },
      press: (p) => p.byId('journal-detail-block-btn').click(),
      saved: (p) => lastNotice(p) === p.window.JournalI18n.render('journal.window.entities.unhide.done', [['entity_name', 'Person p1']]),
      failed: lineOf('block-action-error'),
      kept: (p) => !p.byId('journal-detail-block-btn').disabled && !p.byId('journal-hero-unhide-btn').disabled,
    },
    'a facet\'s context on the entity\'s page': {
      at: '/app/entities/#p1', commit: 'describe p1 work', refuse: [400, 'missing_request_body'], again: true, item: 'lead',
      press: (p) => {
        if (!ONLY(p, '.facet-rel-inline-edit', facetsBox(p))) facetDo(p, 'context');
        ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p)).value = 'lead';
        ONLY(p, '.facet-rel-inline-edit .btn-primary', facetsBox(p)).click();
      },
      saved: (p) => !ONLY(p, '.facet-rel-inline-edit', facetsBox(p)) && /lead/.test(facetsBox(p).textContent),
      failed: (p) => ONLY(p, '.facet-rel-inline-edit .error-message', facetsBox(p)).textContent,
      kept: (p) => ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p)).value === 'lead' && !ONLY(p, '.facet-rel-inline-edit .btn-primary', facetsBox(p)).disabled,
    },
    'adding an entity to a facet': {
      at: '/app/entities/#p1', commit: 'attach Person p1 home', refuse: [400, 'invalid_entity_type'], item: 'neighbour',
      press: (p) => {
        if (ONLY(p, '.facet-add-composer', facetsBox(p)).hidden) facetDo(p, 'add-toggle');
        ONLY(p, '.facet-add-composer input', facetsBox(p)).value = 'neighbour';
        facetDo(p, 'add-submit');
      },
      saved: (p) => /neighbour/.test(facetsBox(p).textContent),
      failed: (p) => ONLY(p, '.facet-add-composer .error-message', facetsBox(p)).textContent,
      kept: (p) => ONLY(p, '.facet-add-composer input', facetsBox(p)).value === 'neighbour' && !ONLY(p, '[data-facet-action="add-submit"]', facetsBox(p)).disabled,
    },
    'keeping an entity out of a facet': {
      at: '/app/entities/#p1', commit: 'detach p1 work', item: 'Person p1',
      press: (p) => facetDo(p, 'keep-out'),
      saved: (p) => Boolean(ONLY(p, '.facet-kept-out-chip', facetsBox(p))) && p.notices.length === 1,
      failed: lastNotice,
      kept: (p) => !ONLY(p, '[data-facet-action="keep-out"]', facetsBox(p)).disabled,
    },
    'adding an entity back to a facet': {
      at: '/app/entities/#p1', commit: 'attach Person p1 work', refuse: [400, 'entity_blocked'], item: 'Person p1',
      prepare: (j) => { facetNamed({ j }, 'p1', 'work').detached = true; },
      press: (p) => facetDo(p, 'add-back'),
      saved: (p) => !ONLY(p, '.facet-kept-out-chip', facetsBox(p)),
      failed: lastNotice,
      kept: (p) => !ONLY(p, '[data-facet-action="add-back"]', facetsBox(p)).disabled,
    },
    'moving an entity to another facet': {
      at: '/app/entities/#p1', commit: 'move p1 work home',
      press: async (p) => {
        facetDo(p, 'move');
        p.byId('facetMoveModalConfirm').click();
      },
      saved: (p) => facetsBox(p).querySelector('.facet-kept-out-chip')?.dataset.facetName === 'work' && p.notices.length === 1,
      failed: (p) => p.notices.at(-1)?.message || '',
    },
    'adding a note': {
      at: '/app/entities/#p1', commit: 'note work', refuse: [400, 'missing_required_field'], item: 'met in spring',
      press: (p) => {
        if (p.byId('journal-notes-composer').hidden) p.byId('journal-add-note-btn').click();
        p.byId('journal-notes-composer').querySelector('textarea').value = 'met in spring';
        p.byId('journal-notes-composer').querySelector('.btn-primary').click();
      },
      saved: (p) => p.byId('journal-notes-composer').hidden && /met in spring/.test(noteRow(p)?.textContent),
      failed: (p) => p.byId('journal-notes-composer').querySelector('.error-message').textContent,
      kept: (p) => p.byId('journal-notes-composer').querySelector('textarea').value === 'met in spring' && !p.byId('journal-notes-composer').querySelector('.btn-primary').disabled,
    },
    'editing a note': {
      at: '/app/entities/#p1', commit: 'edit work 1', refuse: [400, 'missing_required_field'], again: true, item: 'runs reviews', prepare: withNote,
      press: (p) => {
        if (!noteRow(p).querySelector('textarea')) noteDo(p, 'edit');
        noteRow(p).querySelector('textarea').value = 'runs reviews';
        noteRow(p).querySelector('.btn-primary').click();
      },
      saved: (p) => /runs reviews/.test(noteRow(p).textContent) && !noteRow(p).querySelector('textarea'),
      failed: (p) => noteRow(p).querySelector('.error-message').textContent,
      kept: (p) => noteRow(p).querySelector('textarea').value === 'runs reviews' && !noteRow(p).querySelector('.btn-primary').disabled,
    },
    'moving a note': {
      at: '/app/entities/#p1', commit: 'move work 1', refuse: [400, 'entity_blocked'], item: 'runs planning', prepare: withNote,
      press: (p) => {
        if (!noteRow(p).querySelector('.note-move-panel')) noteDo(p, 'move');
        noteRow(p).querySelector('.note-move-panel .btn-primary').click();
      },
      saved: (p) => /home/.test(noteRow(p).textContent) && !noteRow(p).querySelector('.note-move-panel'),
      failed: (p) => noteRow(p).querySelector('.error-message').textContent,
      kept: (p) => !noteRow(p).querySelector('.note-move-panel .btn-primary').disabled,
    },
    'hiding a note': {
      at: '/app/entities/#p1', commit: 'hide work 1', refuse: [400, 'missing_required_field'], again: true, item: 'runs planning', prepare: withNote,
      press: (p) => noteDo(p, 'hide'),
      saved: (p) => !noteRow(p) && Boolean(p.byId('journal-hidden-notes').querySelector('[data-note-action="restore"]')) && p.notices.length === 1,
      failed: lastNotice,
      kept: (p) => !noteRow(p).querySelector('[data-note-action="hide"]').disabled,
    },
    'showing a hidden note again': {
      at: '/app/entities/#p1', commit: 'unhide work 1', refuse: [400, 'missing_required_field'], again: true, item: 'runs planning',
      prepare: (j) => { j.notes = [{ id: 1, entity: 'p1', facet: 'work', content: 'runs planning', hidden: true }]; },
      press: (p) => p.byId('journal-hidden-notes').querySelector('[data-note-action="restore"]').click(),
      saved: (p) => /runs planning/.test(noteRow(p)?.textContent),
      failed: lastNotice,
      kept: (p) => !p.byId('journal-hidden-notes').querySelector('[data-note-action="restore"]').disabled,
    },
    'saying a LinkedIn connection is someone else': {
      at: '/app/entities/#p1', commit: 'linkedin p1 true', again: true, item: 'Person p1',
      press: (p) => p.byId('journal-detail-linkedin').querySelector('button').click(),
      saved: (p) => p.byId('journal-detail-linkedin').textContent.includes(p.window.JournalI18n.render('journal.window.entities.linkedin.removed')),
      failed: (p) => p.byId('journal-detail-linkedin').querySelector('.error-message').textContent,
      kept: (p) => !p.byId('journal-detail-linkedin').querySelector('button').disabled,
    },
    'removing a voice sample': {
      at: '/app/entities/?tab=voice#p1', commit: 'voice p1 s1', refuse: [400, 'invalid_request'], item: 'Person p1',
      prepare: (j) => {
        j.entities.get('p1').has_voiceprint = true;
        j.voices = [{ key: 's1', day: '20261112', stream: 'mic', stream_layout: 'named', segment_key: '120000_300', source: 'audio', sentence_id: 7 }];
      },
      press: (p) => {
        const row = p.byId('journal-panel-voice').querySelector('.voice-sample-row');
        if (row.querySelector('.voice-sample-confirm').hidden) row.querySelectorAll('button').find((b) => b.textContent === copy.ENT_VOICE_REMOVE).click();
        row.querySelector('.voice-sample-confirm-remove').click();
      },
      saved: (p) => !p.byId('journal-panel-voice').querySelector('.voice-sample-row'),
      failed: (p) => p.byId('journal-panel-voice').querySelector('.voice-sample-row .error-message').textContent,
      kept: (p) => !p.byId('journal-panel-voice').querySelector('.voice-sample-confirm-remove').disabled,
    },
    'deleting an entity': {
      at: '/app/entities/#p1', commit: 'delete p1',
      press: async (p) => {
        await openDelete(p);
        p.byId('entityDeleteModalConfirm').click();
      },
      saved: (p) => p.visible('journal-entities-view') && p.notices.length === 1,
      failed: lastNotice,
      unsettled: (p) => p.window.JournalI18n.render('journal.window.entities.title.your.journal.didn.t.answer'),
    },
    'a description on a facet\'s page': {
      at: '/app/entities/?facet=work#p1', commit: 'describe p1 work', refuse: [400, 'missing_request_body'], again: true, item: 'lead',
      press: (p) => {
        const box = p.byId('detail-description-container');
        if (!box.querySelector('textarea')) box.querySelector('.entity-desc-display').click();
        box.querySelector('textarea').value = 'lead';
        box.querySelector('.btn-primary').click();
      },
      saved: (p) => p.byId('detail-description-container').querySelector('.entity-desc-display')?.textContent === 'lead',
      failed: lineOf('description-save-error'),
      kept: (p) => p.byId('detail-description-container').querySelector('textarea').value === 'lead' && !p.byId('detail-description-container').querySelector('.btn-primary').disabled,
    },
    'detaching an entity from a facet': {
      at: '/app/entities/?facet=work#p1', then: '/app/entities/?facet=work', commit: 'detach p1 work', item: 'Person p1',
      press: (p) => {
        p.byId('detail-detach-btn').click();
        p.byId('confirmDetachBtn').click();
      },
      saved: (p) => p.visible('entities-list-view') && p.notices.length === 1,
      failed: lineOf('detach-action-error'),
    },
    'attaching an entity to a facet': {
      at: '/app/entities/?facet=home#p1', commit: 'attach Person p1 home', refuse: [400, 'invalid_entity_type'], item: 'Person p1',
      press: (p) => p.byId('attach-entity-btn').click(),
      saved: (p) => !p.visible('attach-entity-btn') && p.visible('detail-detach-btn'),
      failed: (p) => p.byId('attach-error').textContent,
      kept: (p) => !p.byId('attach-entity-btn').disabled,
    },
    'attaching an entity again': {
      at: '/app/entities/?facet=work#p1', commit: 'attach Person p1 work', refuse: [400, 'invalid_entity_type'], item: 'Person p1',
      prepare: (j) => { facetNamed({ j }, 'p1', 'work').detached = true; },
      press: (p) => p.byId('detail-detach-btn').click(),
      saved: (p) => facetNamed(p, 'p1', 'work').detached === false && !p.byId('detail-detach-btn').disabled && !p.visible('detach-action-error'),
      failed: lineOf('detach-action-error'),
      kept: (p) => !p.byId('detail-detach-btn').disabled,
    },
    'starring a name found in a facet': {
      at: '/app/entities/?facet=work', commit: 'attach Ada work', refuse: [400, 'invalid_entity_type'], item: 'Ada', next: '/app/entities/',
      press: (p) => p.byId('all-entities-tbody').querySelector('.star-button').click(),
      saved: (p) => p.reads(`${API}/work`).length > 1 && !p.visible('detected-action-error'),
      failed: lineOf('detected-action-error'),
    },
    'hiding a name found in a facet': {
      at: '/app/entities/?facet=work', commit: 'hide Ada', refuse: [400, 'missing_required_field'], again: true, item: 'Ada', next: '/app/entities/',
      press: (p) => p.byId('all-entities-tbody').querySelector('.ent-hide-btn').click(),
      saved: (p) => !p.byId('all-entities-tbody').querySelector('.ent-hide-btn') && p.notices.length === 1,
      failed: lineOf('detected-action-error'),
      kept: (p) => !p.byId('all-entities-tbody').querySelector('.ent-hide-btn').disabled,
    },
    'unhiding a name found in a facet': {
      at: '/app/entities/?facet=work', commit: 'unhide Bo', refuse: [400, 'missing_required_field'], again: true, item: 'Bo', next: '/app/entities/',
      press: (p) => {
        if (!p.byId('detected-hidden-tbody').querySelector('.ent-unhide-btn')) p.byId('detected-hidden-toggle').click();
        p.byId('detected-hidden-tbody').querySelector('.ent-unhide-btn').click();
      },
      saved: (p) => p.byId('all-entities-tbody').querySelectorAll('.ent-hide-btn').length === 2,
      failed: lineOf('detected-action-error'),
      kept: (p) => !p.byId('detected-hidden-tbody').querySelector('.ent-unhide-btn').disabled,
    },
  };

  // What an entity's or a list's page lets the owner press and fill in.
  const VIEWS = ['journal-entity-detail-view', 'entity-detail-view', 'journal-entities-view'];
  const controls = (p) => VIEWS.filter((id) => p.visible(id)).flatMap((id) => p.byId(id).querySelectorAll('button, input, select, textarea, fieldset'))
    .map((node) => [node.id || node.className, node.disabled === true, node.tagName === 'BUTTON' ? node.textContent.trim() : ''].join(' '));
  // Answers a request that was held back, as the journal does.
  const answered = async (p, call, no) => {
    if (no) call.answer({ error: 'no', reason_code: no[1] }, no[0]);
    else call.answer(p.j.answers(call.url, { method: call.method, body: call.body ? JSON.stringify(call.body) : undefined }));
    await settle();
  };
  // Presses something, and holds back its answer.
  const pressed = async (p, press) => {
    p.holds.push((call) => call.method !== 'GET');
    await press();
    await settle();
    p.holds.length = 0;
    return p.writes().at(-1);
  };

  for (const [name, change] of Object.entries(CHANGES)) {
    const start = async (next) => {
      const p = await open(change.at, change.prepare);
      p.j.next = next;
      return p;
    };
    const press = async (p) => {
      await change.press(p);
      await settle();
    };

    const made = change.already ? { 'refused because it was made before': refusal(...change.already) } : {};
    for (const [how, reply] of Object.entries({ answered: null, ...LOST, ...made })) {
      await test(`${name}, ${how}: shown as made, with one request`, async () => {
        const p = await start(reply && { reply });
        await press(p);
        assert.deepStrictEqual(p.j.commits, [change.commit]);
        assert.strictEqual(p.j.sent.length, 1);
        assert.strictEqual(change.saved(p), true);
        assert.ok(!p.notices.some((notice) => [notice.title, notice.message].includes(unconfirmed(p))));
      });
    }

    await test(`${name}, not made and not answered: nobody can tell, what was typed stays, and the next press ${change.again ? 'sends it' : 'asks first'}`, async () => {
      const p = await start({ commit: false, reply: noAnswer });
      await press(p);
      assert.strictEqual(change.failed(p), change.unsettled ? change.unsettled(p) : unconfirmed(p));
      assert.strictEqual(p.j.sent.length, 1);
      assert.strictEqual(change.kept ? change.kept(p) : true, true);
      p.j.next = null;
      await press(p);
      assert.strictEqual(p.j.sent.length, change.again ? 2 : 1);
      assert.strictEqual(asking(p), !change.again);
      if (!change.again) await answer(p);
      assert.deepStrictEqual(p.j.commits, [change.commit]);
    });

    // The browser can send one press twice by itself, and what comes back is then
    // the second one's answer.
    await test(`${name}, answered for a second copy: shown as made if it was, and never as refused`, async () => {
      for (const code of [[404, 'entity_not_found'], [409, 'entity_already_exists'], [503, 'entity_busy']]) {
        const p = await start({ reply: refusal(...code) });
        await press(p);
        assert.strictEqual(change.saved(p), true);
        assert.deepStrictEqual([p.j.commits, p.j.sent.length], [[change.commit], 1]);
      }
      const p = await start({ commit: false, reply: refusal(503, 'entity_busy') });
      await press(p);
      assert.strictEqual(change.failed(p), change.unsettled ? change.unsettled(p) : unconfirmed(p));
    });

    if (change.refuse) {
      await test(`${name}, refused: the journal's reason, and nothing changed`, async () => {
        const p = await start({ commit: false, reply: refusal(...change.refuse) });
        await press(p);
        assert.strictEqual(change.failed(p), `no: ${change.refuse[1]}`);
        assert.strictEqual(change.kept ? change.kept(p) : true, true);
        p.j.next = null;
        await press(p);
        assert.ok(!asking(p));
        assert.deepStrictEqual(p.j.commits, [change.commit]);
      });
    }

    if (change.item) {
      await test(`${name}, and the owner moves on before it fails: a notice names it, the page they are on is left alone`, async () => {
        const p = await start(null);
        p.holds.push((call) => call.method !== 'GET');
        await press(p);
        const sent = p.writes().at(-1);
        p.holds.length = 0;
        const { hash } = p.location;
        p.window.history.pushState(p.window.history.state, '', change.next || p.location.pathname + p.location.search + (hash === '#p2' ? '#p3' : '#p2'));
        p.window.fire({ type: 'popstate' });
        await settle();
        const text = () => VIEWS.map((id) => (p.visible(id) ? p.byId(id).textContent : ''));
        const drawn = text();
        const fresh = controls(await open(p.location.pathname + p.location.search + p.location.hash, change.prepare));
        assert.deepStrictEqual(controls(p), fresh, 'the page has its own controls, none of them waiting');
        sent.answer({ error: 'Entity request refused' }, 500);
        await settle();
        assert.deepStrictEqual([p.notices.at(-1).title, p.notices.at(-1).message], [unconfirmed(p), change.item]);
        assert.deepStrictEqual(text(), drawn);
        assert.deepStrictEqual(controls(p), fresh);
      });
    }
  }

  // The read a change makes right before it goes.
  const firstRead = async (p, press) => {
    const known = p.calls.length;
    p.holds.push((call) => call.method === 'GET');
    await press();
    await settle();
    p.holds.length = 0;
    return p.calls.slice(known).find((call) => !call.settled);
  };
  for (const [name, told] of [
    ['adding a note', (p) => CHANGES['adding a note'].saved(p)],
    ['moving an entity to another facet', (p) => p.notices.filter((notice) => notice.icon === 'arrow-right').length === 1],
  ]) {
    await test(`${name}: the read before it is answered behind a lock, and nothing is sent there`, async () => {
      const p = await open(CHANGES[name].at, CHANGES[name].prepare);
      const first = await firstRead(p, () => CHANGES[name].press(p));
      p.lock();
      await settle();
      await answered(p, first);
      assert.deepStrictEqual([p.j.sent, p.writes().length], [[], 0]);
      p.unlock();
      for (let i = 0; i < 3; i += 1) await pass(p);
      assert.deepStrictEqual([p.j.sent, p.writes().length], [[], 0]);
    });

    await test(`${name}, nobody could speak for it, and sent again it doesn't get that far: it is still told once a return shows it`, async () => {
      const p = await open(CHANGES[name].at, CHANGES[name].prepare);
      p.j.next = { late: true, reply: noAnswer };
      await CHANGES[name].press(p);
      await settle();
      assert.strictEqual(CHANGES[name].failed(p), unconfirmed(p));
      p.j.next = null;
      await CHANGES[name].press(p);
      await settle();
      assert.ok(asking(p));
      // The first look asks whether it was made after all, the next is for this one.
      p.holds.push((call) => call.method === 'GET');
      await answer(p);
      const known = p.calls.length;
      for (const call of p.calls.filter((one) => !one.settled)) await answered(p, call);
      const next = p.calls.slice(known);
      assert.ok(next.length > 0);
      p.holds.length = 0;
      next.forEach((call) => {
        p.j.get[new URL(call.url, 'http://j').pathname] = noAnswer;
        call.fail(noAnswer());
      });
      for (let i = 0; i < 20 && CHANGES[name].failed(p) !== notSent(p); i += 1) await pass(p, 1000);
      assert.deepStrictEqual([CHANGES[name].failed(p), p.j.sent.length], [notSent(p), 1]);
      p.j.late.shift()();
      await linkBack(p);
      assert.strictEqual(told(p), true);
      assert.strictEqual(p.j.sent.length, 1);
    });
  }

  // What another window or the journal itself did meanwhile looks like the
  // change, and isn't it.
  for (const [name, [change, meanwhile]] of Object.entries({
    'a note that is gone from here and nowhere else': ['moving a note', (j) => { j.notes = []; }],
    'an entity that left its facet for no other': ['moving an entity to another facet', (j) => { j.entities.get('p1').facets[0].detached = true; }],
    'hidden names that can\'t be read': ['unhiding a name found in a facet', (j) => {
      j.get[`${API}/work`] = () => json(200, { attached: [], detected: j.detected, hidden: [], hidden_unreadable: true });
    }],
  })) {
    await test(`${change}, not made: ${name} doesn't prove it`, async () => {
      const p = await open(CHANGES[change].at, CHANGES[change].prepare);
      p.j.next = { commit: false, reply: noAnswer };
      meanwhile(p.j);
      await CHANGES[change].press(p);
      await settle();
      assert.strictEqual(CHANGES[change].failed(p), unconfirmed(p));
    });
  }

  // The page can be older than what is there when the owner presses.
  const RESTORED = { kind: 'restore', operation: { restored_version_id: 'v1' }, ts: '2026-11-12T11:00:00Z' };
  const facets = (p, id, ...links) => { p.j.entities.get(id).facets = links; };
  for (const [name, { change, drawn = () => {}, before, meanwhile = () => {} }] of Object.entries({
    'the version was restored in another window after the page was drawn': {
      change: 'restoring a version',
      drawn: async (p) => { p.byId('journal-tab-manage').click(); await settle(); },
      before: (p) => p.j.history.set('p1', [RESTORED, ...p.j.history.get('p1')]),
    },
    'the same words are there as a note already': {
      change: 'adding a note',
      before: (p) => { p.j.notes = [{ id: 1, entity: 'p1', facet: 'work', content: 'met in spring' }]; },
    },
    'it was in both facets, and is taken out of the first elsewhere': {
      change: 'moving an entity to another facet',
      before: (p) => facets(p, 'p1', p.j.facetOf('work'), p.j.facetOf('home')),
      meanwhile: (p) => facets(p, 'p1', p.j.facetOf('work', { detached: true }), p.j.facetOf('home')),
    },
  })) {
    await test(`${change}, not made: ${name}, which doesn't prove it`, async () => {
      const p = await open(CHANGES[change].at, CHANGES[change].prepare);
      await drawn(p);
      before(p);
      p.j.next = { commit: false, reply: () => { meanwhile(p); return noAnswer(); } };
      await CHANGES[change].press(p);
      await settle();
      assert.strictEqual(CHANGES[change].failed(p), unconfirmed(p));
    });

    await test(`${change}, and what is there can't be read first: nothing is sent, and it says so, also once the owner has left`, async () => {
      for (const away of [false, true]) {
        const p = await open(CHANGES[change].at, CHANGES[change].prepare);
        await drawn(p);
        const known = p.calls.length;
        p.holds.push((call) => call.method === 'GET');
        await CHANGES[change].press(p);
        await settle();
        const first = p.calls.slice(known).find((call) => !call.settled);
        assert.ok(first && p.j.sent.length === 0, 'it is read before anything goes');
        if (away) p.leave();
        first.fail(noAnswer());
        // An inline line hides itself after a while.
        for (let i = 0; i < 20 && !(away ? p.notices.length : CHANGES[change].failed(p)); i += 1) {
          await pass(p, 1000);
          p.calls.slice(known).filter((call) => !call.settled).forEach((call) => call.fail(noAnswer()));
        }
        assert.strictEqual(p.j.sent.length, 0);
        if (away) assert.deepStrictEqual(p.notices.map((notice) => notice.title), [notSent(p)]);
        else assert.strictEqual(CHANGES[change].failed(p), notSent(p));
        if (CHANGES[change].kept && !away) assert.ok(CHANGES[change].kept(p));
      }
    });

    await test(`${change}, a lock while what is there is read, over again before the answer: nothing goes, and it says so`, async () => {
      const p = await open(CHANGES[change].at, CHANGES[change].prepare);
      await drawn(p);
      const known = p.calls.length;
      p.holds.push((call) => call.method === 'GET');
      await CHANGES[change].press(p);
      await settle();
      const reading = p.calls.slice(known).filter((call) => !call.settled);
      assert.ok(reading.length > 0 && p.j.sent.length === 0, 'it is read before anything goes');
      p.lock();
      p.unlock();
      p.holds.length = 0;
      reading.forEach((call) => call.answer(p.j.answers(call.url, {})));
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
      assert.deepStrictEqual([p.j.sent, CHANGES[change].failed(p)], [[], notSent(p)]);
      if (CHANGES[change].kept) assert.ok(CHANGES[change].kept(p));
    });
  }

  await test('a change pressed right before the view is left, with what is there still being read: it doesn\'t go, and a notice says so', async () => {
    const p = await open('/app/entities/#p1');
    p.holds.push((call) => call.method === 'GET');
    CHANGES['adding a note'].press(p);
    await settle();
    const first = p.calls.at(-1);
    p.leave();
    p.holds.length = 0;
    first.answer({ total: 0, all_count: 0, offset: 0, limit: 200, has_more: false, items: [], hidden_items: [], hidden_count: 0 });
    await settle();
    assert.deepStrictEqual([p.j.commits, p.notices.map((notice) => notice.title)], [[], [notSent(p)]]);
  });

  // ---- an entity whose folder isn't named for its id
  //
  // The folder p1 holds the id q1, and the folder p9 holds the id p1. Whatever
  // the owner does on p1's page is about p1.

  const crossed = (prepare = () => {}) => (j) => {
    prepare(j);
    const p1 = j.entities.get('p1');
    j.entities.set('p9', { ...structuredClone(p1), id: 'p9', entity_id: 'p1', name: 'Person p9' });
    p1.entity_id = 'q1';
    j.notes.push(...j.notes.map((one) => ({ ...one, entity: 'p9' })));
    if (j.history.has('p1')) j.history.set('p9', structuredClone(j.history.get('p1')));
    if (j.faces.has('p1')) j.faces.set('p9', structuredClone(j.faces.get('p1')));
  };
  const other = (j) => structuredClone([j.entities.get('p9'), j.notes.filter((one) => one.entity === 'p9'), j.history.get('p9'), j.faces.get('p9')]);
  const onTheirPage = Object.entries(CHANGES).filter(([, change]) => /\/entities\/(\?tab=\w+)?#p1$/.test(change.at));
  // A facet's routes take the id alone, and are only sent one that is theirs.
  const inFacets = onTheirPage.filter(([, change]) => /^(describe|detach|move|note|edit|hide|unhide) /.test(change.commit));
  const checked = onTheirPage.filter((one) => !inFacets.includes(one));

  assert.deepStrictEqual([onTheirPage.length, checked.length], [17, 9]);
  for (const [name, change] of onTheirPage) {
    await test(`${name}, where the folder's name is another's id: that one is left alone`, async () => {
      const p = await open(change.at, crossed(change.prepare));
      const before = other(p.j);
      await change.press(p);
      await settle();
      assert.deepStrictEqual(p.j.commits, [change.commit]);
      assert.strictEqual(change.saved(p), true);
      assert.deepStrictEqual(other(p.j), before);
    });
  }

  for (const [name, change] of checked) {
    await test(`${name}, when its id has gone to another folder since the page was read: the journal's words, and nothing changes`, async () => {
      const p = await open(change.at, crossed(change.prepare));
      if (change.commit.startsWith('restore')) p.byId('journal-tab-manage').click();
      await settle();
      p.j.entities.get('p1').entity_id = 'q2';
      p.j.entities.get('p9').entity_id = 'q1';
      const before = structuredClone([p.j.entities, p.j.history]);
      await change.press(p);
      await settle();
      // Restoring reads the history first, and that is refused already.
      assert.deepStrictEqual([p.j.commits, p.j.sent.length], [[], name === 'restoring a version' ? 0 : 1]);
      const said = name === 'deleting an entity' ? p.notices.at(-1).message : change.failed(p);
      assert.strictEqual(said, CHANGED);
      assert.ok(!change.kept || change.kept(p));
      assert.deepStrictEqual([p.j.entities, p.j.history], before);
      assert.ok(!p.notices.some((notice) => [notice.title, notice.message].some((text) => [unconfirmed(p), notSent(p)].includes(text))));
    });
  }

  // The saved state is read from the folder, and that can be someone else's by then.
  for (const [name, theirs] of Object.entries({
    'attaching an entity to a facet': { facets: [{ name: 'home', title: 'Home', color: '#2f6fdd', observation_count: 0, description: '', detached: false }] },
    'detaching an entity from a facet': { facets: [] },
    'renaming an entity': { name: 'New Name' },
  })) {
    await test(`${name}, unanswered, with someone else in the folder who is as it would be: not taken for done`, async () => {
      const change = CHANGES[name];
      const p = await open(change.at, change.prepare);
      p.j.next = { commit: false, reply: noAnswer };
      p.j.entities.set('p1', { ...p.j.entities.get('p1'), entity_id: 'q9', ...theirs });
      await change.press(p);
      for (let i = 0; i < 4 && !change.failed(p); i += 1) await pass(p, 1000);
      assert.deepStrictEqual([change.failed(p), p.j.commits], [unconfirmed(p), []]);
    });
  }

  // Another folder holds the same id and has it, so this one has none.
  const lost = (prepare = () => {}) => (j) => {
    crossed(prepare)(j);
    j.entities.get('p1').entity_id = null;
  };
  for (const [name, change] of onTheirPage.filter(([, one]) => !/^(voice|linkedin) /.test(one.commit))) {
    await test(`${name}, for one that lost its id to another folder: the journal's words, and nothing changes`, async () => {
      const p = await open(change.at, (j) => {
        lost(change.prepare)(j);
        // Its history is its own to read.
        if (j.history.has('p1')) j.get[`${ONE}/p1/history`] = () => ({ entity_id: 'p1', items: j.history.get('p1') });
      });
      const before = structuredClone([p.j.entities, p.j.notes, p.j.history]);
      await change.press(p);
      await settle();
      assert.deepStrictEqual([p.j.commits, p.j.sent.length], [[], inFacets.some(([one]) => one === name) ? 0 : 1]);
      assert.strictEqual(name === 'deleting an entity' ? p.notices.at(-1).message : change.failed(p), CHANGED);
      assert.ok(!change.kept || change.kept(p));
      assert.deepStrictEqual([p.j.entities, p.j.notes, p.j.history], before);
    });
  }

  await test('one that lost its id has no faces, voice samples or LinkedIn line of the other\'s, also once it is read again', async () => {
    const p = await open('/app/entities/?tab=voice#p1', (j) => {
      withFaces(j);
      CHANGES['removing a voice sample'].prepare(j);
      lost()(j);
      j.entities.get('p1').photo_state = 'none';
    });
    p.lock();
    p.unlock();
    await settle();
    await pass(p, 1000);
    assert.deepStrictEqual(p.calls.filter((call) => /\/(faces|voice-samples|linkedin|photo)\b/.test(call.url)), []);
    assert.strictEqual(p.byId('journal-detail-linkedin').hidden, true);
    assert.strictEqual(p.byId('journal-panel-voice').querySelectorAll('.voice-sample-row').length, 0);
    assert.strictEqual(p.byId('journal-panel-voice').querySelectorAll('button').length, 0, 'nothing says to try again');
    assert.strictEqual(p.byId('journal-detail-photo').hidden, true);
  });

  await test('what an entity\'s page reads and changes says its id and the folder it showed, with the rest of the address kept', async () => {
    const p = await open('/app/entities/?tab=voice#p1', crossed((j) => {
      withFaces(j);
      j.faces.get('p1').state = 'confirmed';
      j.faces.get('p1').last_action = 'token-0';
    }));
    p.byId('journal-tab-manage').click();
    await settle();
    await openDelete(p);
    const urls = p.calls.filter((call) => /\/journal\/entity\/[^/]+\//.test(call.url) && !/\/observations\b/.test(call.url)).map((call) => call.url);
    assert.deepStrictEqual([...new Set(urls)].sort(), [
      `${ONE}/q1/cadence?folder=p1`,
      `${ONE}/q1/delete?folder=p1`,
      `${ONE}/q1/faces?folder=p1`,
      `${ONE}/q1/history?folder=p1`,
      `${ONE}/q1/linkedin?folder=p1`,
      `${ONE}/q1/voice-samples?folder=p1&cursor=0&limit=20&hydrate=1`,
    ]);
    assert.ok(p.byId('journal-detail-photo').querySelector('img').src.endsWith(`${ONE}/q1/photo?folder=p1&v=token-0`));
  });

  for (const [name, change] of Object.entries(FACES)) {
    await test(`${name}, where the folder's name is another's id: that one's faces stay, and once the id has moved nothing changes`, async () => {
      const p = await open('/app/entities/#p1', crossed(withFaces));
      const before = other(p.j);
      p.j.next = { reply: noAnswer };
      change.press(p);
      await settle();
      assert.deepStrictEqual(p.j.commits, [change.commit]);
      assert.deepStrictEqual([other(p.j), p.j.faces.get('p1').last_action], [before, 'token-1']);
      const moved = await open('/app/entities/#p1', crossed(withFaces));
      moved.j.entities.get('p1').entity_id = 'q2';
      change.press(moved);
      await settle();
      assert.deepStrictEqual(moved.j.commits, []);
      assert.ok(faceLine(moved, 'error').textContent.startsWith(copy.ENT_FACES_STALE));
      assert.ok(!faceLine(moved, 'status'));
    });
  }

  await test('hiding an entity, refused, when the folder now holds another that is hidden: not told as hidden', async () => {
    const p = await open('/app/entities/#p1');
    p.j.next = { commit: false, reply: () => {
      p.j.entities.set('p1', { ...p.j.person('p1'), entity_id: 'q5', blocked: true });
      return refusal(400, 'entity_operation_failed')();
    } };
    p.byId('journal-detail-block-btn').click();
    await settle();
    assert.strictEqual(lineOf('block-action-error')(p), 'no: entity_operation_failed');
    assert.strictEqual(p.notices.length, 0);
  });

  await test('a facet\'s page asks for its entity by the id alone, and for one outside the facet by its id and folder', async () => {
    const inside = await open('/app/entities/?facet=work#q1', crossed());
    inside.byId('detail-description-container').querySelector('.entity-desc-display').click();
    inside.byId('detail-description-container').querySelector('textarea').value = 'lead';
    inside.byId('detail-description-container').querySelector('.btn-primary').click();
    await settle();
    assert.deepStrictEqual(inside.j.commits, ['describe p1 work']);
    assert.ok(inside.reads(`${ONE}/q1/linkedin`).every((call) => call.url === `${ONE}/q1/linkedin`));
    // It isn't in this facet, and its folder's name is another's id.
    const outside = await open('/app/entities/?facet=home#p1', crossed());
    assert.deepStrictEqual(outside.reads(`${ONE}/p1/linkedin`).map((call) => call.url), []);
    assert.deepStrictEqual(outside.reads(`${ONE}/q1/linkedin`).map((call) => call.url), [`${ONE}/q1/linkedin?folder=p1`]);
    assert.ok(outside.byId('detail-linkedin').querySelector('button'), 'its own line is shown, and the other one\'s was never asked for');
  });

  await test('a facet\'s page asks for the rest of a person\'s notes by the id, not by a name someone else can have', async () => {
    const note = (id) => ({ id, content: `note ${id}`, observed_at: id, source_day: '20261101' });
    const p = await open('/app/entities/?facet=work#q1', (j) => {
      crossed()(j);
      const { entity_id: id, ...entity } = j.entities.get('p1');
      j.get[`${API}/work/entity/q1`] = () => ({ entity: { ...entity, id }, observations: [note(2)], total: 2, has_more: true });
      j.get[`${API}/work/observations`] = () => ({ items: [note(1), note(2)], total: 2, has_more: false });
    });
    p.q('.entity-observation-show-all').click();
    await settle();
    assert.deepStrictEqual(p.reads(`${API}/work/observations`).map((call) => call.url), [`${API}/work/observations?entity_id=q1&limit=200&after_id=0`]);
  });

  // p3's folder holds the id q3, and p8's holds the id p3.
  const crossedMerge = (j) => {
    crossed()(j);
    j.entities.get('p3').entity_id = 'q3';
    j.entities.set('p8', { ...j.person('p8'), entity_id: 'p3' });
    j.get[`${API}/journal/summary`] = () => ({ items: [...j.entities.values()], total: j.entities.size, offset: 0, entity_total: j.entities.size, folder_counts: {}, facet_counts: {} });
  };
  const BOTH = { source_slug: 'q3', target_slug: 'q1', source_folder: 'p3', target_folder: 'p1' };
  const SWAPPED = { source_slug: 'q1', target_slug: 'q3', source_folder: 'p1', target_folder: 'p3' };
  const mergeBodies = (p) => p.writes().filter((call) => call.url === `${API}/merge`).map((call) => call.body);
  const pickPerson1 = async (p) => {
    p.type('journal-detail-merge-target', 'Person p1');
    await pass(p, 400);
    p.byId('journal-detail-merge-results').querySelectorAll('button').find((b) => /^Person p1(?!\d)/.test(b.textContent.trim())).click();
    p.byId('journal-detail-merge-btn').click();
    await settle();
  };
  const swapMerge = async (p) => {
    p.byId('journal-detail-merge-preview').querySelector('[data-action="swap-merge-direction"]').click();
    await settle();
  };
  for (const [how, reply] of Object.entries({ answered: null, ...LOST })) for (const swapped of [false, true]) {
    await test(`a merge ${swapped ? 'the other way round ' : ''}of two whose folders are named for others' ids, ${how}: those two, and it is told as done`, async () => {
      const p = await open('/app/entities/#p3', crossedMerge);
      await pickPerson1(p);
      if (swapped) await swapMerge(p);
      const others = structuredClone([p.j.entities.get('p9'), p.j.entities.get('p8')]);
      p.j.next = reply && { reply };
      await merge(p);
      assert.deepStrictEqual(mergeBodies(p), swapped ? [BOTH, SWAPPED, { ...SWAPPED, commit: true }] : [BOTH, { ...BOTH, commit: true }]);
      assert.deepStrictEqual(p.j.commits, [swapped ? 'merge p1 p3' : 'merge p3 p1']);
      assert.strictEqual(p.location.hash, swapped ? '#p3' : '#p1');
      assert.strictEqual(p.byId('journal-detail-merge-panel').textContent, copy.ENT_TRUST_MERGE_DONE);
      assert.deepStrictEqual([p.j.entities.get('p9'), p.j.entities.get('p8')], others);
    });
  }

  await test('a merge of two whose folders are named for others\' ids, not made: nobody can tell, whatever the others\' histories say', async () => {
    const p = await open('/app/entities/#p3', crossedMerge);
    p.j.history.set('p9', [{ kind: 'merge', operation: { merge_id: 'em_9', source_id: 'q3' }, merge_state: 'open', ts: '2026-11-12T10:00:00Z' }]);
    await pickPerson1(p);
    p.j.next = { commit: false, reply: noAnswer };
    await merge(p);
    assert.strictEqual(trustError(p), unconfirmed(p));
  });

  await test('a merge from a suggestion names both, and one whose other side is somebody else by now is refused', async () => {
    const p = await open('/app/entities/#p3', (j) => {
      crossedMerge(j);
      j.get[`${ONE}/p3`] = () => ({ entity: j.entities.get('p3'), open_merge_suggestions: [{ other_id: 'q1', other_dir: 'p1', other_name: 'Person p1', bases: [], facets: [] }] });
    });
    p.byId('journal-detail-suggestions').querySelector('button').click();
    await settle();
    assert.deepStrictEqual(mergeBodies(p), [BOTH]);
    p.j.entities.get('p1').entity_id = 'q2';
    p.j.entities.get('p9').entity_id = 'q1';
    await merge(p);
    assert.deepStrictEqual([p.j.commits, trustError(p), mergeButton(p).disabled], [[], CHANGED, false]);
    assert.strictEqual(p.location.hash, '#p3');
    await swapMerge(p);
    assert.strictEqual(trustError(p), CHANGED);
  });

  await test('a pair of duplicates goes by their ids, and one merged without an answer is found under them', async () => {
    const p = await open('/app/entities/?folder=duplicates', (j) => {
      withPairs({ ...pair(1), pair: ['q1', 'q3'], rows: [{ facet: 'work', source_slug: 'q1', target_slug: 'q3' }] })(j);
      ['q1', 'q3'].forEach((id) => j.entities.delete(id));
      crossed()(j);
      j.entities.get('p3').entity_id = 'q3';
    });
    p.j.next = { reply: noAnswer };
    assert.strictEqual(await pairStatus(p, 'dup-merge'), say(p, 'merge.merge.done', 1));
    assert.deepStrictEqual([p.j.commits, p.j.entities.has('p1'), p.j.entities.has('p9')], [['pair q1'], false, true]);
    assert.deepStrictEqual(mergeBodies(p), [{ source_slug: 'q1', target_slug: 'q3' }]);
  });

  // ---- a lock over the page, and the one read after it

  // Every address read between the unlock and `then`, once the page is back.
  const locked = async (p, meanwhile = () => {}) => {
    p.lock();
    await settle();
    await meanwhile();
    await settle();
    const known = p.calls.length;
    p.unlock();
    for (let i = 0; i < 3; i += 1) await pass(p);
    return p.calls.slice(known).filter((call) => call.method === 'GET').map((call) => call.url);
  };
  const readOnce = (urls, main) => {
    assert.deepStrictEqual(urls.filter((url, i) => urls.indexOf(url) !== i), [], 'nothing is read twice');
    assert.ok(urls.includes(main), `${main} is read: ${urls.join(' ')}`);
  };
  const withList = (j) => j.reads.push([/^\/app\/entities\/api\/journal\/summary$/, () => ({
    items: [...j.entities.values()].map((entity) => ({ ...entity, type_bucket: 'people', facets: ['work'], total_observation_count: 2 })),
    total: j.entities.size, offset: 0, entity_total: j.entities.size, folder_counts: { all: j.entities.size, people: j.entities.size, hidden: 0 }, facet_counts: { work: j.entities.size },
  })]);
  // What each page reads for itself.
  const readOf = (at) => {
    const url = new URL(at, 'http://j');
    const facet = url.searchParams.get('facet');
    if (!facet) return url.hash ? `${ONE}/p1` : `${API}/journal/summary?offset=0&limit=50&hidden=exclude`;
    return url.hash ? `${API}/${facet}/entity/p1` : `${API}/${facet}`;
  };
  const shows = (node, text) => node.checkVisibility() && (node.children.length ? node.children.some((child) => shows(child, text)) : node.textContent.includes(text));
  const doubted = (p) => p.notices.some((notice) => `${notice.title} ${notice.message || ''}`.includes(unconfirmed(p))) || shows(p.doc.body, unconfirmed(p));

  for (const [name, change] of Object.entries(CHANGES)) {
    for (const [how, behind] of Object.entries({
      'made, and its answer never comes': () => {},
      'made, and answered behind the lock': (p) => p.writes().at(-1).answer({ success: true }),
    })) {
      await test(`${name}, a lock while it is out, ${how}: nothing is told behind it, then the page is read once and shows it`, async () => {
        const p = await open(change.at, change.prepare);
        p.j.next = { reply: () => undefined };
        await change.press(p);
        await settle();
        const urls = await locked(p, async () => {
          behind(p);
          await settle();
          assert.strictEqual(p.notices.length, 0);
        });
        readOnce(urls, readOf(change.then || change.at));
        assert.strictEqual(change.saved(p), true);
        assert.ok(!doubted(p));
        assert.deepStrictEqual([p.j.commits, p.j.sent.length], [[change.commit], 1]);
      });
    }

    await test(`${name}, a lock while it is out, made only after the unlock: nobody can tell, its late answer tells nothing, and the next return shows it`, async () => {
      const p = await open(change.at, change.prepare);
      p.j.next = { late: true, reply: () => undefined };
      await change.press(p);
      await settle();
      readOnce(await locked(p), readOf(change.at));
      const says = change.unsettled ? change.unsettled(p) : unconfirmed(p);
      assert.strictEqual(change.failed(p), says);
      assert.strictEqual(change.kept ? change.kept(p) : true, true);
      p.j.late.shift()();
      p.writes().at(-1).answer({ success: true });
      await settle();
      assert.strictEqual(change.failed(p), says);
      assert.strictEqual(p.notices.length <= 1, true);
      p.j.next = null;
      readOnce(await locked(p), readOf(change.then || change.at));
      assert.strictEqual(change.saved(p), true);
      assert.ok(!doubted(p));
      assert.strictEqual(p.j.sent.length, 1);
    });
  }

  for (const [at, elsewhere, there, prepare] of [
    ['/app/entities/#p1', (j) => { j.entities.get('p1').name = 'Renamed'; }, (p) => p.byId('journal-detail-name').textContent === 'Renamed' && p.byId('journal-detail-edit-name').value === 'Renamed'],
    ['/app/entities/?facet=work#p1', (j) => { j.entities.get('p1').name = 'Renamed'; }, (p) => p.byId('detail-name').textContent === 'Renamed'],
    ['/app/entities/?facet=work', (j) => { j.detected.push({ name: 'Cy', type: 'Person', count: 1, last_seen: '20261101' }); }, (p) => /Cy/.test(p.byId('all-entities-tbody').textContent)],
    ['/app/entities/', (j) => { j.entities.get('p1').name = 'Renamed'; }, (p) => /Renamed/.test(p.byId('journal-entity-cards-content').textContent), withList],
  ]) {
    await test(`a lock with nothing out, at ${at}: what it shows is read once and is current, and the next press works`, async () => {
      const p = await open(at, prepare);
      assert.strictEqual(there(p), false);
      const urls = await locked(p, () => elsewhere(p.j));
      readOnce(urls, readOf(at));
      assert.strictEqual(there(p), true);
      assert.strictEqual(p.notices.length, 0);
      const next = Object.values(CHANGES).find((change) => change.at === at && !change.prepare);
      if (!next) return;
      await next.press(p);
      await settle();
      assert.deepStrictEqual([p.j.commits, asking(p)], [[next.commit], false]);
    });
  }

  // The page is read again after a save, and on a slow link that takes a while.
  for (const [what, edit, field, kept] of [
    ['a note', (p) => noteDo(p, 'edit'), (p) => noteRow(p).querySelector('textarea'), (p) => p.j.notes[0].content],
    ['what someone is to a facet', (p) => facetDo(p, 'context'), (p) => ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p)), (p) => facetNamed(p, 'p1', 'work').description],
  ]) {
    await test(`${what}, edited and at once edited again: the second edit starts from the first`, async () => {
      const p = await open('/app/entities/#p1', withNote);
      const save = async (text) => {
        field(p).value = text;
        const sent = await pressed(p, () => field(p).parentNode.querySelector('.btn-primary').click());
        p.holds.push((call) => call.method === 'GET');
        await answered(p, sent);
      };
      edit(p);
      await save('first words');
      assert.strictEqual(kept(p), 'first words');
      edit(p);
      field(p).value += ', and more';
      p.holds.length = 0;
      for (const call of p.calls.filter((one) => !one.settled)) await answered(p, call);
      await save(field(p).value);
      assert.strictEqual(kept(p), 'first words, and more');
      p.leave();
    });
  }

  await test('a lock over an entity\'s page: what is half written, the open dialog and the place stay', async () => {
    const p = await open('/app/entities/#p1', withNote);
    p.byId('journal-tab-manage').click();
    await settle();
    p.byId('journal-detail-edit-name').value = 'Half a name';
    p.byId('journal-detail-edit-akas').value = 'Halfy';
    p.byId('journal-add-note-btn').click();
    p.byId('journal-notes-composer').querySelector('textarea').value = 'half a note';
    facetDo(p, 'context');
    ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p)).value = 'half a thought';
    noteDo(p, 'edit');
    noteRow(p).querySelector('textarea').value = 'half an edit';
    await openDelete(p);
    p.window.scrollTo(0, 640);
    readOnce(await locked(p), readOf('/app/entities/#p1'));
    assert.deepStrictEqual([
      p.byId('journal-detail-edit-name').value, p.byId('journal-detail-edit-akas').value,
      p.byId('journal-notes-composer').hidden, p.byId('journal-notes-composer').querySelector('textarea').value,
      ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p)).value, noteRow(p).querySelector('textarea').value,
    ], ['Half a name', 'Halfy', false, 'half a note', 'half a thought', 'half an edit']);
    assert.deepStrictEqual([p.visible('entityDeleteModal'), p.visible('journal-panel-manage'), p.location.hash, p.window.scrollY], [true, true, '#p1', 640]);
    p.byId('entityDeleteModalCancel').click();
    await settle();
    assert.strictEqual(p.visible('entityDeleteModal'), false);
    submit(p, 'journal-detail-edit-form');
    await settle();
    assert.deepStrictEqual(p.j.commits, ['identity p1']);
  });

  await test('a label: the page shows it in place of the type, and only a changed one is sent', async () => {
    const p = await open('/app/entities/#p1', (j) => { j.entities.get('p1').label = 'dog'; });
    const field = p.byId('journal-detail-edit-label');
    const shown = () => p.byId('journal-detail-label').textContent;
    const save = async () => {
      submit(p, 'journal-detail-edit-form');
      await settle();
      return p.calls.filter((call) => call.method === 'PUT').at(-1).body;
    };
    assert.deepStrictEqual([shown(), field.value, field.getAttribute('maxlength')], ['dog', 'dog', '40']);

    p.byId('journal-detail-edit-name').value = 'Pepper';
    assert.strictEqual('label' in await save(), false, 'a save for the name leaves the journal\'s label alone');

    field.value = ' old  cat ';
    assert.strictEqual((await save()).label, 'old cat');
    assert.strictEqual(shown(), 'old cat');

    field.value = '';
    assert.strictEqual((await save()).label, '', 'clearing it is a change too');
    assert.strictEqual(shown(), '');
    p.leave();
  });

  await test('the owner\'s own page has no label and no field for one', async () => {
    const p = await open('/app/entities/#p1', (j) => { Object.assign(j.entities.get('p1'), { label: 'baker', is_principal: true }); });
    assert.strictEqual(p.byId('journal-detail-label').textContent, '');
    assert.strictEqual(p.byId('journal-detail-edit-label-group').hidden, true);
    p.byId('journal-detail-edit-name').value = 'Pepper';
    submit(p, 'journal-detail-edit-form');
    await settle();
    assert.strictEqual('label' in p.calls.filter((call) => call.method === 'PUT').at(-1).body, false);
    p.leave();
  });

  await test('a lock over a facet\'s page of an entity: the half-written description and the open question to detach stay', async () => {
    const p = await open('/app/entities/?facet=work#p1');
    p.byId('detail-description-container').querySelector('.entity-desc-display').click();
    const field = p.byId('detail-description-container').querySelector('textarea');
    field.value = 'half a line';
    p.byId('detail-detach-btn').click();
    readOnce(await locked(p), readOf('/app/entities/?facet=work#p1'));
    assert.strictEqual(p.byId('detail-description-container').querySelector('textarea')?.value, 'half a line');
    assert.strictEqual(p.visible('detachConfirmModal'), true);
    p.byId('confirmDetachBtn').click();
    await settle();
    assert.deepStrictEqual(p.j.commits, ['detach p1 work']);

    const q = await open('/app/entities/?facet=home#p1');
    q.byId('attach-description').value = 'half a reason';
    readOnce(await locked(q), readOf('/app/entities/?facet=home#p1'));
    assert.strictEqual(q.byId('attach-description').value, 'half a reason');
  });

  // ---- detaching, from one entity to the next

  // p1 is in work, and p2 isn't.
  const onlyFirstInWork = (j) => { j.entities.get('p2').facets = [j.facetOf('home')]; };
  const detachAsked = (p) => p.byId('detachConfirmModal').style.display === 'flex';
  const linkWrites = (p) => p.writes().map((call) => `${call.method} ${new URL(call.url, ORIGIN).pathname}`);

  for (const detached of [false, true]) {
    await test(`an entity that isn't in the facet, opened after one that ${detached ? 'was detached' : 'is'}: the first one's button is gone, while it loads and after`, async () => {
      for (const fails of [false, true]) {
        const p = await open('/app/entities/?facet=work#p1', (j) => {
          onlyFirstInWork(j);
          facetNamed({ j }, 'p1', 'work').detached = detached;
        });
        assert.strictEqual(p.visible('detail-detach-btn'), true);
        p.holds.push((call) => call.url === `${API}/work/entity/p2`);
        await goTo(p, '/app/entities/?facet=work#p2');
        const gone = async (when) => {
          assert.strictEqual(p.visible('detail-detach-btn'), false, when);
          p.byId('detail-detach-btn').click();
          await settle();
          assert.strictEqual(detachAsked(p), false, when);
          assert.deepStrictEqual(linkWrites(p), [], when);
        };
        await gone('while it loads');
        await answered(p, p.calls.find((call) => call.url === `${API}/work/entity/p2`), fails && [500, 'entity_operation_failed']);
        await gone(fails ? 'when it could not be read' : 'when it is there');
        assert.strictEqual(p.visible('attach-entity-btn'), !fails);
      }
    });
  }

  await test('an entity opened after another in a facet has none of its badges or its refusal, while it loads and when it can\'t be read', async () => {
    for (const [mark, prepare, badge] of [
      ['you', (one) => { one.is_principal = true; }, 'detail-principal-badge'],
      ['detached', (one) => { one.facets[0].detached = true; }, 'detail-detached-badge'],
    ]) {
      const p = await open('/app/entities/?facet=work#p1', (j) => prepare(j.entities.get('p1')));
      assert.strictEqual(p.visible(badge), true, mark);
      p.j.next = { commit: false, reply: refusal(400, 'invalid_entity_type') };
      p.byId('detail-detach-btn').click();
      if (detachAsked(p)) p.byId('confirmDetachBtn').click();
      await settle();
      if (mark === 'detached') assert.strictEqual(p.visible('detach-action-error'), true);
      p.j.next = null;
      p.holds.push((call) => call.url === `${API}/work/entity/p2`);
      await goTo(p, '/app/entities/?facet=work#p2');
      const clean = () => [p.byId(badge) === null, p.visible('detach-action-error'), p.byId('entity-detail-view').classList.contains('detached')];
      assert.deepStrictEqual(clean(), [true, false, false], `${mark}, while it loads`);
      await answered(p, p.calls.find((call) => call.url === `${API}/work/entity/p2`), [500, 'entity_operation_failed']);
      assert.deepStrictEqual(clean(), [true, false, false], `${mark}, when it could not be read`);
    }
  });

  await test('a refusal to detach one entity, answered after another was opened, isn\'t shown on that one', async () => {
    const p = await open('/app/entities/?facet=work#p1');
    p.holds.push((call) => call.method === 'DELETE');
    p.byId('detail-detach-btn').click();
    p.byId('confirmDetachBtn').click();
    await settle();
    await goTo(p, '/app/entities/?facet=work#p2');
    p.calls.find((call) => call.method === 'DELETE').answer({ error: 'no', reason_code: 'entity_operation_failed' }, 500);
    await settle();
    assert.strictEqual(p.byId('detach-action-error').style.display, 'none');
    assert.strictEqual(p.byId('detail-name').textContent, 'Person p2');
  });

  await test('hiding and deleting an entity are still offered on its own page after it was opened in a facet', async () => {
    for (const [principal, facet] of [[false, 'work'], [false, 'home'], [true, 'work'], [true, 'home']]) {
      const p = await open('/app/entities/#p1', (j) => { j.entities.get('p1').is_principal = principal; });
      const offered = () => {
        p.byId('journal-tab-manage').click();
        return p.visible('journal-lifecycle-section');
      };
      assert.strictEqual(offered(), !principal);
      await goTo(p, `/app/entities/?facet=${facet}#p1`);
      await goTo(p, '/app/entities/#p1');
      assert.strictEqual(offered(), !principal, `${facet} ${principal}`);
      await goTo(p, '/app/entities/#p2');
      assert.strictEqual(offered(), true);
    }
  });

  await test('an entity read again in a facet: detaching goes when the page is refused it, and stays when the read fails', async () => {
    for (const [status, stays] of [[403, false], [500, true]]) {
      const p = await open('/app/entities/?facet=work#p1');
      p.j.get[`${API}/work/entity/p1`] = refusal(status, 'x');
      await locked(p);
      assert.strictEqual(p.visible('detail-detach-btn'), stays, String(status));
      p.byId('detail-detach-btn').click();
      assert.strictEqual(detachAsked(p), stays, String(status));
    }
  });

  await test('a second question to detach, still up when the first answer moves the page out of the facet: a yes sends nothing', async () => {
    const p = await open('/app/entities/?facet=work#p1');
    const box = p.byId('detail-description-container');
    box.querySelector('.entity-desc-display').click();
    box.querySelector('textarea').value = 'half a line';
    p.holds.push((call) => call.method === 'DELETE');
    p.byId('detail-detach-btn').click();
    p.byId('confirmDetachBtn').click();
    await settle();
    p.byId('detail-detach-btn').click();
    await answered(p, p.calls.find((call) => call.method === 'DELETE'));
    assert.deepStrictEqual([p.location.search, detachAsked(p)], ['', true]);
    p.byId('confirmDetachBtn').click();
    await settle();
    assert.deepStrictEqual(linkWrites(p), [`DELETE ${API}/work/entity/p1`]);
  });

  await test('an entity that is in the facet, opened after one that isn\'t: there is nothing to attach while it loads', async () => {
    const p = await open('/app/entities/?facet=work#p2', onlyFirstInWork);
    assert.strictEqual(p.visible('attach-entity-btn'), true);
    p.holds.push((call) => call.url === `${API}/work/entity/p1`);
    await goTo(p, '/app/entities/?facet=work#p1');
    assert.strictEqual(p.visible('attach-entity-btn'), false);
  });

  // Both pages of an entity, with something half written on each.
  const HALF = {
    'an entity\'s page': {
      at: '/app/entities/#p1', url: `${ONE}/p1`, view: 'journal-entity-detail-view', name: 'journal-detail-name',
      write(p) {
        p.byId('journal-tab-manage').click();
        p.byId('journal-detail-edit-name').value = 'Half a name';
        p.byId('journal-add-note-btn').click();
        p.byId('journal-notes-composer').querySelector('textarea').value = 'half a note';
        noteDo(p, 'edit');
        noteRow(p).querySelector('textarea').value = 'half an edit';
      },
      written: (p) => [p.byId('journal-detail-edit-name').value, p.byId('journal-notes-composer').querySelector('textarea')?.value, noteRow(p)?.querySelector('textarea')?.value],
    },
    'a facet\'s page of an entity': {
      at: '/app/entities/?facet=work#p1', url: `${API}/work/entity/p1`, view: 'entity-detail-view', name: 'detail-name',
      write(p) {
        p.byId('detail-description-container').querySelector('.entity-desc-display').click();
        p.byId('detail-description-container').querySelector('textarea').value = 'half a line';
      },
      written: (p) => [p.byId('detail-description-container').querySelector('textarea')?.value],
    },
  };
  for (const [name, { at, url, view, name: heading, write, written }] of Object.entries(HALF)) {
    for (const [how, reply] of Object.entries({
      'a 500': refusal(500, 'entity_operation_failed'),
      'the entity gone': refusal(404, 'entity_not_found'),
    })) {
      await test(`${name}, read on return with ${how}: the page and what is half written stay, also when it is tried again`, async () => {
        const p = await open(at, withNote);
        write(p);
        const typed = written(p);
        assert.ok(typed.every(Boolean), typed.join());
        const retry = () => p.byId(view).querySelector('.surface-state-retry');
        const stays = (when) => {
          assert.deepStrictEqual(written(p), typed, when);
          assert.deepStrictEqual([p.visible(heading), p.byId(heading).textContent], [true, 'Person p1'], when);
        };
        p.j.get[url] = reply;
        await locked(p);
        stays('after the return');
        assert.ok(retry()?.checkVisibility(), 'it says so, and can be tried again');
        retry().focus();
        retry().click();
        await settle();
        stays('tried again, and no');
        assert.ok(p.doc.activeElement === retry() && retry().checkVisibility(), 'it still says so');
        p.j.get = {};
        p.j.entities.get('p1').name = 'Person one';
        retry().click();
        await settle();
        assert.deepStrictEqual(written(p), typed, 'tried again, and read');
        assert.deepStrictEqual([Boolean(retry()), p.byId(heading).textContent, p.doc.activeElement.id], [false, 'Person one', heading]);
      });
    }

    await test(`${name}, access refused on return: the page goes at once`, async () => {
      const p = await open(at, withNote);
      p.j.get[url] = () => json(403, {});
      await locked(p);
      assert.ok(p.loads.length > 0 && p.loads.every((to) => to === `${ORIGIN}/`), p.loads.join());
    });
  }

  await test('a lock over an entity\'s page: the list behind it is current too, before the owner goes back to it', async () => {
    for (const [at, view, list] of [['/app/entities/#p1', 'journal-entity-detail-view', 'journal-entity-cards-content'], ['/app/entities/?facet=work#p1', 'entity-detail-view', 'all-entities-tbody']]) {
      const p = await open(at, withList);
      await locked(p, () => {
        p.j.entities.get('p2').name = 'Renamed';
        p.j.detected.push({ name: 'Renamed too', type: 'Person', count: 1, last_seen: '20261101' });
      });
      p.holds.push((call) => call.method === 'GET');
      p.byId(view).querySelector('[data-entities-action="list"]').click();
      await settle();
      assert.ok(p.byId(list).textContent.includes('Renamed'), at);
    }
  });

  await test('a lock over the lists: what is typed, picked and open stays', async () => {
    const p = await open('/app/entities/?facet=work', (j) => { j.detected.push({ name: 'Cy', type: 'Person', count: 1, last_seen: '20261101' }); });
    p.type('entity-search', 'cy');
    readOnce(await locked(p), readOf('/app/entities/?facet=work'));
    assert.strictEqual(p.byId('entity-search').value, 'cy');
    assert.strictEqual(p.byId('all-entities-tbody').querySelectorAll('.ent-hide-btn').length, 1);

    const q = await open('/app/entities/?folder=duplicates', withPairs(pair(1), pair(2)));
    const boxes = () => q.byId('journal-dups-panel').querySelectorAll('.journal-dup-row input');
    boxes()[1].checked = true;
    q.doc.dispatch(boxes()[1], { type: 'change' });
    q.byId('journal-dups-panel').querySelector('[data-action="dup-merge"]').click();
    await settle();
    readOnce(await locked(q), `${API}/journal/tidy-up?offset=0&limit=50`);
    assert.deepStrictEqual(boxes().map((box) => box.checked), [false, true]);
    q.byId('journal-dups-panel').querySelector('[data-action="dup-merge-confirm"]').click();
    await settle();
    assert.deepStrictEqual(q.j.commits, ['pair s2']);
  });

  await test('a change nobody could speak for from an earlier visit doesn\'t hold up what is read on return', async () => {
    const change = CHANGES['moving a note'];
    const p = await open(change.at, change.prepare);
    p.j.next = { commit: false, reply: noAnswer };
    await change.press(p);
    await settle();
    assert.strictEqual(change.failed(p), unconfirmed(p));
    p.leave();
    p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', change.at);
    p.place();
    await p.mount();
    readOnce(await locked(p), readOf(change.at));
  });

  await test('a lock with a question open: it stays, and the page is read once after it is answered', async () => {
    const p = await open('/app/entities/#p1', CHANGES['restoring a version'].prepare);
    p.byId('journal-tab-manage').click();
    await settle();
    p.byId('journal-panel-manage').querySelectorAll('button').find((b) => b.textContent === copy.ENT_TRUST_RESTORE_ACTION).click();
    await settle();
    assert.deepStrictEqual(await locked(p), [], 'nothing is read under the question');
    assert.ok(asking(p));
    const known = p.calls.length;
    await answer(p, false);
    for (let i = 0; i < 3; i += 1) await pass(p);
    assert.ok(!asking(p));
    readOnce(p.calls.slice(known).filter((call) => call.method === 'GET').map((call) => call.url), readOf('/app/entities/#p1'));
  });

  await test('the page is back while a change is still out: it is read once the change has ended', async () => {
    const p = await open('/app/entities/#p1');
    p.j.next = { late: true, reply: () => undefined };
    CHANGES['a facet\'s context on the entity\'s page'].press(p);
    await settle();
    p.link(false);
    await settle();
    const known = p.calls.length;
    p.link(true);
    for (let i = 0; i < 3; i += 1) await pass(p);
    const reads = () => p.calls.slice(known).filter((call) => call.url === `${ONE}/p1/observations?offset=0&limit=50&include_hidden=true`).length;
    assert.strictEqual(reads(), 0);
    p.writes().at(-1).fail(noAnswer());
    for (let i = 0; i < 3; i += 1) await pass(p);
    assert.strictEqual(reads(), 1);
  });

  // Picks every one on a facet's list, for `button`.
  const picks = (p) => p.byId('entities-list-view').querySelectorAll('input').filter((box) => box.type === 'checkbox');
  const withAll = (p, button) => {
    p.byId('facet-select-btn').click();
    picks(p).forEach((box) => { box.checked = true; p.doc.dispatch(box, { type: 'change' }); });
    p.byId(button).click();
  };
  const listed = (p) => p.byId('journal-entity-cards-content').querySelectorAll('.journal-row');
  // The first of several, and the rest still picked and not sent.
  const firstOnly = (p) => picks(p).filter((box) => box.checked).length === 2 && p.byId('facet-pick-count').textContent === p.window.JournalI18n.render('journal.window.entities.delete.selected.selected', [['selected_quantity', p.window.JournalI18n.cardinalQuantity(2)], ['selected', '2']]) && p.byId('entities-list-view').textContent.includes(notSent(p)) && p.notices.length === 1;

  for (const [name, { at, prepare, press, commits, there, doubt = doubted }] of Object.entries({
    'choosing a photo': {
      at: '/app/entities/#p1', commits: ['choose'], prepare: withFaces,
      press: FACES['choosing a photo'].press,
      there: (p) => faceLine(p, 'status')?.textContent.startsWith(p.window.JournalI18n.render(FACES['choosing a photo'].done, [['entity_name', 'Person p1']])),
    },
    'detaching several from a facet': {
      at: '/app/entities/?facet=work', commits: ['detach p1 work'],
      press: (p) => {
        withAll(p, 'facet-pick-detach');
        p.byId('confirmDetachBtn').click();
      },
      there: firstOnly,
    },
    'moving several to another facet': {
      at: '/app/entities/?facet=work', commits: ['move p1 work home'],
      press: (p) => {
        withAll(p, 'facet-pick-move');
        p.byId('facetMoveModalConfirm').click();
      },
      there: firstOnly,
    },
    'deleting an entity from the list': {
      at: '/app/entities/', commits: ['delete p1'], prepare: withList,
      press: async (p) => {
        p.byId('journal-select-btn').click();
        const box = listed(p)[0].querySelector('input');
        box.checked = true;
        p.doc.dispatch(box, { type: 'change' });
        p.byId('journal-pick-delete').click();
        await settle();
        p.byId('entityDeleteModalConfirm').click();
      },
      there: (p) => listed(p).length === 2 && p.notices.length === 1,
      doubt: (p) => listed(p).length === 3 && p.notices.length === 1,
    },
    'unhiding an entity from its receipt': {
      at: '/app/entities/#p1', commits: ['block p1', 'unblock p1'],
      press: async (p) => {
        const { next } = p.j;
        p.j.next = null;
        p.byId('journal-detail-block-btn').click();
        await settle();
        p.j.next = next;
        p.notices.pop().buttons[0].onClick();
      },
      there: (p) => p.notices.length === 0,
    },
    'merging two people': {
      at: '/app/entities/#p3', commits: ['merge p3 p1'],
      press: async (p) => {
        p.byId('journal-tab-manage').click();
        await readyToMerge(p);
        await merge(p);
      },
      there: (p) => p.location.hash === '#p1' && p.byId('journal-detail-merge-panel').textContent === copy.ENT_TRUST_MERGE_DONE,
    },
    'merging a pair of duplicates': {
      at: '/app/entities/?folder=duplicates', commits: ['pair s1'], prepare: (j) => withPairs(pair(1))(j),
      press: async (p) => {
        const panel = p.byId('journal-dups-panel');
        const box = panel.querySelector('.journal-dup-row input');
        box.checked = true;
        p.doc.dispatch(box, { type: 'change' });
        panel.querySelector('[data-action="dup-merge"]').click();
        await settle();
        panel.querySelector('[data-action="dup-merge-confirm"]').click();
      },
      there: (p) => p.byId('journal-dups-panel').querySelector('[data-tidy-state="dup-status"]').textContent === say(p, 'merge.merge.done', 1),
    },
  })) {
    for (const late of [false, true]) {
      await test(`${name}, a lock while it is out, made ${late ? 'only after the unlock' : 'before it'}: told once a read shows it`, async () => {
        const p = await open(at, prepare);
        p.j.next = { late, reply: () => undefined };
        await press(p);
        await settle();
        await locked(p);
        if (late) {
          assert.ok(doubt(p));
          p.j.late.shift()();
          p.writes().at(-1).answer({ success: true });
          await settle();
          assert.ok(doubt(p));
          p.j.next = null;
          await locked(p);
        }
        for (let i = 0; i < 3; i += 1) await pass(p, 1000);
        assert.strictEqual(there(p), true);
        assert.ok(!doubt(p));
        assert.deepStrictEqual([p.j.commits, p.j.sent.length], [commits, commits.length]);
      });
    }
  }

  // Seen by the page's own read, an unconfirmed change is over: the same press
  // much later is a new one, neither swallowed nor asked about.
  for (const [name, again] of Object.entries({
    'restoring a version': (p) => p,
    'adding a note': (p) => p,
    'keeping an entity out of a facet': (p) => { facetNamed(p, 'p1', 'work').detached = false; },
    'hiding an entity': (p) => { p.j.entities.get('p1').blocked = false; },
  })) {
    await test(`${name}, unconfirmed and then seen by the page's own read: the same press later is a new change`, async () => {
      const change = CHANGES[name];
      const p = await open(change.at, change.prepare);
      p.j.next = { late: true, reply: noAnswer };
      await change.press(p);
      await settle();
      p.j.late.shift()();
      p.j.next = null;
      // Its form still has the words, and leaving with them would ask first.
      p.byId('journal-notes-composer').querySelector('.btn-secondary')?.click();
      const reopen = async () => {
        for (const id of ['p3', 'p1']) {
          p.window.solRouter.viewEntry('push', `/app/entities/#${id}`);
          p.window.fire({ type: 'hashchange' });
          await settle();
        }
        p.byId('journal-tab-manage').click();
        await settle();
      };
      await reopen();
      again(p);
      await reopen();
      await change.press(p);
      await settle();
      assert.ok(!asking(p));
      assert.strictEqual(p.j.commits.filter((commit) => commit === change.commit).length, 2);
    });
  }

  await test('a note kept in two facets, its first copy answered after it was given up on: not told as done for both', async () => {
    const p = await open('/app/entities/#p1', (j) => {
      j.entities.get('p1').facets = [j.facetOf('work'), j.facetOf('home')];
      const copies = [{ id: 1, facet: 'work', content: 'runs planning' }, { id: 2, facet: 'home', content: 'runs planning' }];
      j.notes = [{ ...copies[0], entity: 'p1', copies }, { ...copies[1], entity: 'p1' }];
    });
    p.holds.push((call) => call.method !== 'GET');
    noteDo(p, 'hide');
    await settle();
    await pass(p, 61000);
    assert.strictEqual(lastNotice(p), unconfirmed(p));
    const call = p.writes()[0];
    p.holds.length = 0;
    call.answer(p.j.answers(call.url, { method: 'POST' }));
    await settle();
    assert.deepStrictEqual(p.j.commits.length, 1);
    assert.strictEqual(lastNotice(p), notSent(p), 'the other copy is still as it was');
    assert.ok(noteRow(p), 'and shows');
  });

  // What is read behind a tab or by itself, lost: asked again on return.
  for (const [name, { path, prepare, show = () => {}, lost, there }] of Object.entries({
    'the history': {
      path: `${ONE}/p1/history`, prepare: CHANGES['restoring a version'].prepare, show: (p) => p.byId('journal-tab-manage').click(),
      there: (p) => p.byId('journal-detail-history').querySelectorAll('.entity-trust-row').length === 2,
    },
    'the voice samples': {
      path: `${ONE}/p1/voice-samples`, prepare: CHANGES['removing a voice sample'].prepare, show: (p) => p.byId('journal-tab-voice').click(),
      there: (p) => Boolean(p.byId('journal-panel-voice').querySelector('.voice-sample-row')),
    },
    'the LinkedIn connection': { path: `${ONE}/p1/linkedin`, there: (p) => Boolean(p.byId('journal-detail-linkedin').querySelector('button')) },
    'the faces': { path: `${ONE}/p1/faces`, prepare: withFaces, there: (p) => faceButtons(p, 'choose').length === 2 },
    'the notes': { path: `${ONE}/p1/observations`, prepare: withNote, there: (p) => Boolean(noteRow(p)) },
  })) {
    await test(`${name}, lost: read again on return`, async () => {
      const p = await open('/app/entities/#p1', (j) => { prepare?.(j); j.get[path] = noAnswer; });
      show(p);
      for (let i = 0; i < 8; i += 1) await pass(p, 1000);
      assert.strictEqual(there(p), false);
      p.link(false);
      p.j.get = {};
      p.link(true);
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
      assert.strictEqual(there(p), true);
    });
  }

  await test('an entity opened and a search made while the journal doesn\'t answer: read on return', async () => {
    for (const [at, lost, there] of [
      ['/app/entities/', `${ONE}/p1`, (p) => !p.byId('journal-detail-ready-shell').hidden],
      ['/app/entities/?facet=work', `${API}/work/entity/p1`, (p) => p.byId('detail-name').textContent === 'Person p1'],
    ]) {
      const p = await open(at);
      p.j.get[lost] = noAnswer;
      p.window.solRouter.viewEntry('push', `${at}#p1`);
      p.window.fire({ type: 'hashchange' });
      for (let i = 0; i < 8; i += 1) await pass(p, 1000);
      assert.strictEqual(there(p), false, at);
      await linkBack(p);
      assert.strictEqual(there(p), true, at);
    }
    const p = await open('/app/entities/');
    p.j.get[`${API}/journal/summary`] = noAnswer;
    p.type('journal-entity-card-search', 'person');
    for (let i = 0; i < 9; i += 1) await pass(p, 1000);
    const cards = () => p.byId('journal-entity-cards-content').querySelectorAll('.journal-row').length;
    assert.strictEqual(cards(), 0);
    await linkBack(p);
    assert.ok(cards() > 0);
    assert.strictEqual(p.byId('journal-entity-card-search').value, 'person');
  });

  await test('voice samples stay when the read after a removal is lost', async () => {
    const p = await open(CHANGES['removing a voice sample'].at, (j) => {
      CHANGES['removing a voice sample'].prepare(j);
      j.voices.push({ ...j.voices[0], key: 's2', sentence_id: 8 });
    });
    const rows = () => p.byId('journal-panel-voice').querySelectorAll('.voice-sample-row').length;
    assert.strictEqual(rows(), 2);
    const remove = p.j.writes.find(([pattern]) => /voice-samples/.test(pattern.source));
    const made = remove[1];
    remove[1] = (...args) => { p.j.get[`${ONE}/p1/voice-samples`] = noAnswer; return made(...args); };
    CHANGES['removing a voice sample'].press(p);
    for (let i = 0; i < 8; i += 1) await pass(p, 1000);
    assert.strictEqual(rows(), 1, 'the one removed is gone, the other is still there');
    p.link(false);
    p.j.get = {};
    p.link(true);
    for (let i = 0; i < 3; i += 1) await pass(p, 1000);
    assert.strictEqual(rows(), 1);
    assert.ok(!p.byId('journal-panel-voice').textContent.includes(copy.ENT_VOICE_ERROR));
  });

  await test('adding a note to an entity with hundreds, no answer: found on a later page', async () => {
    const p = await open('/app/entities/#p1', (j) => {
      j.notes = Array.from({ length: 450 }, (_, n) => ({ id: 1000 + n, entity: 'p1', facet: 'work', content: `note ${n}` }));
    });
    p.j.next = { reply: noAnswer };
    CHANGES['adding a note'].press(p);
    await settle();
    assert.deepStrictEqual(p.j.commits, ['note work']);
    assert.ok(p.byId('journal-notes-composer').hidden);
    assert.strictEqual(p.notices.length, 0);
  });

  await test('a note whose editor was closed before it failed: a notice has its words', async () => {
    const p = await open('/app/entities/#p1');
    p.holds.push((call) => call.method !== 'GET');
    CHANGES['adding a note'].press(p);
    await settle();
    p.byId('journal-notes-composer').querySelectorAll('button').find((button) => !button.classList.contains('btn-primary')).click();
    p.writes().at(-1).answer({ error: 'Entity request refused' }, 500);
    await settle();
    assert.deepStrictEqual([p.notices.at(-1).title, p.notices.at(-1).message], [unconfirmed(p), 'met in spring']);
  });

  // ---- what the owner does while a change is out

  const BUTTON = (p) => { const b = p.byId('journal-detail-save-btn'); return [b.textContent, b.disabled, b.classList.contains('saved')]; };
  for (const [how, reply] of Object.entries({
    saved: null,
    'not answered': [{ error: 'x' }, 500],
    refused: [{ error: 'no', reason_code: 'invalid_entity_type' }, 400],
  })) {
    await test(`renaming an entity, ${how}, while others are open: each has a save button that works`, async () => {
      const p = await open('/app/entities/#p1');
      const idle = BUTTON(p);
      const put = await pressed(p, () => CHANGES['renaming an entity'].press(p));
      assert.strictEqual(p.byId('journal-detail-save-btn').disabled, true);
      await goTo(p, '/app/entities/#p2');
      assert.deepStrictEqual(BUTTON(p), idle);
      if (reply) put.answer(...reply);
      else await answered(p, put);
      await settle();
      for (const id of ['p2', 'p3', 'p1']) {
        await goTo(p, `/app/entities/#${id}`);
        assert.deepStrictEqual(BUTTON(p), idle);
        p.byId('journal-detail-edit-name').value = `Another ${id}`;
        submit(p, 'journal-detail-edit-form');
        await settle();
        if (asking(p)) await answer(p);
        assert.strictEqual(p.j.entities.get(id).name, `Another ${id}`);
        assert.strictEqual(p.byId('journal-detail-name').textContent, `Another ${id}`);
      }
    });
  }

  await test('a record that was just saved, and the next one\'s save still out: its button goes on saying so', async () => {
    const p = await open('/app/entities/#p1');
    CHANGES['renaming an entity'].press(p);
    await settle();
    assert.strictEqual(p.byId('journal-detail-save-btn').classList.contains('saved'), true);
    await goTo(p, '/app/entities/#p2');
    await pressed(p, () => CHANGES['renaming an entity'].press(p));
    const saving = BUTTON(p);
    assert.strictEqual(saving[1], true);
    await pass(p, 2000);
    assert.deepStrictEqual(BUTTON(p), saving);
  });

  // The five places where words are written and sent, and what the journal has of them.
  const note = (id) => (p) => p.j.notes.find((one) => one.id === id)?.content;
  const EDITORS = {
    'a new note': {
      at: '/app/entities/#p1',
      box: (p) => p.byId('journal-notes-composer'), open: (p) => p.byId('journal-add-note-btn').click(),
      has: (p) => p.j.notes.at(-1)?.content, both: true,
    },
    'a note\'s words': {
      at: '/app/entities/#p1', prepare: withNote,
      box: (p) => noteRow(p), open: (p) => noteDo(p, 'edit'), has: note(1),
    },
    'a facet\'s context': {
      at: '/app/entities/#p1',
      box: (p) => facetsBox(p), open: (p) => facetDo(p, 'context'), has: (p) => facetNamed(p, 'p1', 'work').description,
      words: '.facet-rel-inline-edit textarea', save: '.facet-rel-inline-edit .btn-primary',
    },
    'a description on a facet\'s page': {
      at: '/app/entities/?facet=work#p1',
      box: (p) => p.byId('detail-description-container'), open: (p) => p.byId('detail-description-container').querySelector('.entity-desc-display').click(),
      has: (p) => facetNamed(p, 'p1', 'work').description,
    },
  };
  const LATER = {
    answered: (p, call) => answered(p, call),
    'its answer lost': async (p, call) => {
      p.j.answers(call.url, { method: call.method, body: JSON.stringify(call.body) });
      call.fail(noAnswer());
      await settle();
    },
    'answered after nobody could tell': async (p, call) => {
      const says = () => p.notices.some((notice) => notice.title === unconfirmed(p))
        || p.doc.body.querySelectorAll('.error-message').some((line) => line.textContent === unconfirmed(p) && !line.hidden && line.style.display !== 'none');
      for (let i = 0; i < 14 && !says(); i += 1) await pass(p, 5000);
      assert.ok(says());
      await answered(p, call);
      assert.ok(!says(), 'and it no longer says so');
    },
  };
  for (const [name, editor] of Object.entries(EDITORS)) {
    const words = (p) => ONLY(p, editor.words || 'textarea', editor.box(p));
    const save = (p) => ONLY(p, editor.save || '.btn-primary', editor.box(p));
    const begin = async () => {
      const p = await open(editor.at, editor.prepare);
      editor.open(p);
      words(p).value = 'the first words';
      return [p, await pressed(p, () => save(p).click())];
    };
    for (const [how, ends] of Object.entries(LATER)) {
      await test(`${name}, ${how}: what is typed while it is out stays, and can be saved too`, async () => {
        const [p, call] = await begin();
        words(p).value = 'the first words, and more';
        await ends(p, call);
        assert.strictEqual(editor.has(p), 'the first words');
        assert.strictEqual(words(p)?.value, 'the first words, and more');
        assert.strictEqual(save(p).disabled, false);
        save(p).click();
        await settle();
        assert.strictEqual(editor.has(p), 'the first words, and more');
        assert.ok(!words(p)?.checkVisibility());
        assert.strictEqual(p.notices.length, 0);
      });

      await test(`${name}, ${how}: another begun in its place stays`, async () => {
        const [p, call] = await begin();
        editor.box(p).querySelectorAll('button').find((button) => button.textContent === p.window.JournalI18n.render('journal.window.entities.visible.text.cancel')).click();
        assert.ok(!words(p)?.checkVisibility());
        editor.open(p);
        words(p).value = 'something else';
        await ends(p, call);
        assert.strictEqual(editor.has(p), 'the first words');
        assert.strictEqual(words(p)?.value, 'something else');
        assert.strictEqual(save(p).disabled, false);
        save(p).click();
        await settle();
        assert.strictEqual(editor.has(p), 'something else');
        if (editor.both) assert.deepStrictEqual(p.j.notes.map((one) => one.content), ['the first words', 'something else']);
      });
    }
  }

  await test('a description whose editor was closed while its save is out: shown once it is saved', async () => {
    const p = await open('/app/entities/?facet=work#p1');
    const box = p.byId('detail-description-container');
    const call = await pressed(p, () => CHANGES['a description on a facet\'s page'].press(p));
    box.querySelectorAll('button').at(-1).click();
    assert.ok(!box.querySelector('textarea'));
    await answered(p, call);
    assert.strictEqual(box.textContent, 'lead');
  });

  await test('two notes, the second sent while the first is out: both go, and each says how it ended', async () => {
    const p = await open('/app/entities/#p1');
    const box = p.byId('journal-notes-composer');
    const write = (text) => {
      p.byId('journal-add-note-btn').click();
      box.querySelector('textarea').value = text;
      box.querySelector('.btn-primary').click();
    };
    const first = await pressed(p, () => write('the first'));
    p.byId('journal-add-note-btn').click();
    write('the second');
    await settle();
    assert.deepStrictEqual([p.j.notes.map((one) => one.content), box.hidden], [['the second'], true]);
    first.answer({ error: 'Entity request refused', reason_code: 'invalid_request_value', detail: 'too long' }, 400);
    await settle();
    assert.deepStrictEqual(p.notices.map((notice) => [notice.title, notice.message]), [['too long', 'the first']]);
  });

  // Once it is in the facet it can't be added again, so the words go on where
  // they can still be saved.
  for (const [how, ends] of Object.entries(LATER)) {
    await test(`adding an entity to a facet, ${how}: what is typed while it is out goes on as the facet's context`, async () => {
      const p = await open('/app/entities/?tab=facets#p1');
      const { press } = CHANGES['adding an entity to a facet'];
      const call = await pressed(p, () => press(p));
      const input = ONLY(p, '.facet-add-composer input', facetsBox(p));
      input.focus();
      input.value = 'neighbour, met at the fair';
      await ends(p, call);
      assert.ok(!ONLY(p, '.facet-add-composer', facetsBox(p))?.checkVisibility());
      const field = ONLY(p, '[data-facet-name="home"] .facet-rel-inline-edit textarea', facetsBox(p));
      assert.strictEqual(field?.value, 'neighbour, met at the fair');
      assert.strictEqual(p.doc.activeElement === field, true);
      assert.strictEqual(facetNamed(p, 'p1', 'home').description, 'neighbour');
      ONLY(p, '[data-facet-name="home"] .facet-rel-inline-edit .btn-primary', facetsBox(p)).click();
      await settle();
      assert.strictEqual(facetNamed(p, 'p1', 'home').description, 'neighbour, met at the fair');
      assert.ok(!ONLY(p, '.facet-rel-inline-edit', facetsBox(p)));
    });
  }

  await test('an entity added to a facet, and nothing more typed: the composer closes and no editor opens', async () => {
    for (const reply of [null, { reply: noAnswer }]) {
      const p = await open('/app/entities/#p1');
      p.j.next = reply;
      CHANGES['adding an entity to a facet'].press(p);
      await settle();
      assert.ok(!ONLY(p, '.facet-add-composer', facetsBox(p))?.checkVisibility());
      assert.ok(!ONLY(p, '.facet-rel-inline-edit', facetsBox(p)));
    }
  });

  await test('an entity added to a facet after all, and the words changed since nobody could tell: they aren\'t taken for saved', async () => {
    const p = await open('/app/entities/#p1');
    p.j.next = { late: true, reply: noAnswer };
    CHANGES['adding an entity to a facet'].press(p);
    await settle();
    assert.strictEqual(CHANGES['adding an entity to a facet'].failed(p), unconfirmed(p));
    p.j.late.pop()();
    p.j.next = { commit: false, reply: refusal(409, 'entity_already_exists') };
    ONLY(p, '.facet-add-composer input', facetsBox(p)).value = 'neighbour and friend';
    facetDo(p, 'add-submit');
    await settle();
    assert.strictEqual(facetNamed(p, 'p1', 'home').description, 'neighbour');
    assert.strictEqual(ONLY(p, '[data-facet-name="home"] .facet-rel-inline-edit textarea', facetsBox(p))?.value, 'neighbour and friend');
  });

  const composer = (p) => ONLY(p, '.facet-add-composer', facetsBox(p));
  const threeFacets = (j) => { j.get['/app/settings/api/facets'] = () => ({ facets: ['work', 'home', 'garden'].map((name) => ({ name, title: name, color: '#2f6fdd' })) }); };
  for (const [how, ends] of Object.entries(LATER)) {
    for (const words of ['neighbour', 'grows beans']) {
      await test(`adding an entity to a facet, ${how}, and another facet picked meanwhile with "${words}": the composer stays, and adds it there too`, async () => {
        const p = await open('/app/entities/?tab=facets#p1', threeFacets);
        facetDo(p, 'add-toggle');
        composer(p).querySelector('select').value = 'home';
        composer(p).querySelector('input').value = 'neighbour';
        const call = await pressed(p, () => facetDo(p, 'add-submit'));
        composer(p).querySelector('select').value = 'garden';
        composer(p).querySelector('input').value = words;
        await ends(p, call);
        assert.deepStrictEqual([composer(p).checkVisibility(), composer(p).querySelector('select').value, composer(p).querySelector('input').value], [true, 'garden', words]);
        p.j.next = null;
        p.j.writes.unshift([/^POST \/app\/entities\/api\/garden$/, (body) => { p.j.commits.push(`garden ${body.description}`); return { success: true }; }]);
        facetDo(p, 'add-submit');
        await settle();
        assert.deepStrictEqual(p.j.commits, ['attach Person p1 home', `garden ${words}`]);
      });
    }
  }

  await test('an entity added to the last facet there was: the editor its words went on in doesn\'t open again with them', async () => {
    const editor = (p) => ONLY(p, '[data-facet-name="home"] .facet-rel-inline-edit', facetsBox(p));
    const typedSince = async () => {
      const p = await open('/app/entities/?tab=facets#p1');
      const call = await pressed(p, () => CHANGES['adding an entity to a facet'].press(p));
      composer(p).querySelector('input').value = 'neighbour, met at the fair';
      await answered(p, call);
      return p;
    };
    const p = await typedSince();
    editor(p).querySelectorAll('button').at(-1).click();
    await locked(p);
    assert.ok(!editor(p), 'cancelled');

    const save = async (q) => {
      editor(q).querySelector('textarea').value = 'colleague';
      editor(q).querySelector('.btn-primary').click();
      await settle();
      assert.deepStrictEqual([facetNamed(q, 'p1', 'home').description, Boolean(editor(q))], ['colleague', false]);
    };
    await save(await typedSince());

    const q = await open('/app/entities/?tab=facets#p1');
    q.j.next = { reply: noAnswer };
    CHANGES['adding an entity to a facet'].press(q);
    await settle();
    q.j.next = null;
    ONLY(q, '[data-facet-name="home"] [data-facet-action="context"]', facetsBox(q)).click();
    await save(q);
    await locked(q);
    assert.ok(!editor(q), 'nothing typed late');
  });

  // The journal's own fold: the first copy that shows names the row. Asked for
  // one facet, it answers with the copy there.
  const folded = (...facets) => (j) => {
    j.notes = facets.map((facet, i) => ({ id: i + 1, facet, entity: 'p1', content: 'runs planning' }));
    j.entities.get('p1').facets = facets.map((facet) => j.facetOf(facet));
    const [notesAt, inFacet] = j.reads.find(([address]) => address.test(`${ONE}/p1/observations`));
    j.reads.unshift([notesAt, (id, query) => {
      if (query.get('facet')) return inFacet(id, query);
      const all = j.notes.map((one) => ({ ...one, facet_title: one.facet, facet_color: '#2f6fdd', source_day: '20261101', edited: false }));
      const live = all.filter((one) => !one.hidden);
      const items = live.slice(0, 1).map((one) => ({ ...one, copies: live.map(({ id, facet, facet_title }) => ({ id, facet, facet_title })) }));
      return { total: items.length, all_count: items.length, offset: 0, limit: 200, has_more: false, items, hidden_items: all.filter((one) => one.hidden), hidden_count: all.length - live.length };
    }]);
  };
  const keepPanel = (p) => noteRow(p)?.querySelector('.note-move-panel');
  const shownIn = (p) => p.j.notes.filter((one) => !one.hidden).map((one) => one.facet);
  await test('keeping a note in one facet, and another picked meanwhile: the panel closes, and the note stays there', async () => {
    const p = await open('/app/entities/#p1', folded('home', 'work'));
    noteDo(p, 'keep');
    const call = await pressed(p, () => keepPanel(p).querySelector('.btn-primary').click());
    keepPanel(p).querySelector('select').value = 'work';
    await answered(p, call);
    assert.ok(!keepPanel(p));
    assert.deepStrictEqual([shownIn(p), Boolean(noteRow(p))], [['home'], true]);
  });

  await test('keeping a note in one facet, made for only some of the others: the panel closes, as its choice is out of date', async () => {
    const p = await open('/app/entities/#p1', folded('home', 'work', 'garden'));
    p.j.writes.unshift([/^POST \/app\/entities\/api\/garden\/entity\/[^/]+\/observations\/\d+\/hide$/, refusal(400, 'missing_required_field')]);
    noteDo(p, 'keep');
    keepPanel(p).querySelector('.btn-primary').click();
    await settle();
    assert.ok(!keepPanel(p));
    assert.deepStrictEqual([shownIn(p), lastNotice(p)], [['home', 'garden'], 'no: missing_required_field']);
  });

  // The words of a note on their way, and everything else its row offers pressed
  // before they have ended.
  const newWords = 'runs the planning';
  const typedOn = (p) => noteRow(p)?.querySelector('textarea')?.value;
  const noteText = (p) => noteRow(p).querySelector('.error-message').textContent;
  const pressAll = async (p) => {
    for (const action of ['edit', 'keep', 'move', 'hide']) noteRow(p).querySelector(`[data-note-action="${action}"]`)?.click();
    await settle();
  };
  const typeWords = (p, text) => {
    if (!noteRow(p).querySelector('textarea')) noteDo(p, 'edit');
    noteRow(p).querySelector('textarea').value = text;
  };
  const saveWords = (p) => pressed(p, () => {
    typeWords(p, newWords);
    noteRow(p).querySelector('.btn-primary').click();
  });
  const NOTE_AT = {
    'in two facets': ['/app/entities/#p1', folded('home', 'work')],
    'that can be moved': [CHANGES['moving a note'].at, CHANGES['moving a note'].prepare],
  };
  for (const [which, [at, prepare]] of Object.entries(NOTE_AT)) {
    const start = async () => {
      const p = await open(at, prepare);
      const call = await saveWords(p);
      const known = p.writes().length;
      await pressAll(p);
      assert.deepStrictEqual([p.writes().length, typedOn(p), Boolean(keepPanel(p)), asking(p)], [known, newWords, false, false]);
      return { p, call };
    };
    const goesOn = async (p) => {
      const known = p.writes().length;
      noteDo(p, 'hide');
      await settle();
      assert.ok(p.writes().length > known, 'its row takes the next press');
    };

    await test(`a note ${which}, its words being saved, and all else pressed: saved in every copy`, async () => {
      const { p, call } = await start();
      await answered(p, call);
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
      assert.deepStrictEqual([p.j.notes.every((one) => one.content === newWords && !one.hidden), typedOn(p)], [true, undefined]);
      await goesOn(p);
    });

    await test(`a note ${which}, its words being saved, all else pressed and more typed: saved, and what was typed since stays`, async () => {
      const { p, call } = await start();
      typeWords(p, 'and more');
      await answered(p, call);
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
      assert.deepStrictEqual([p.j.notes.every((one) => one.content === newWords), typedOn(p), noteRow(p).querySelector('.btn-primary').disabled], [true, 'and more', false]);
    });

    await test(`a note ${which}, its words refused, and all else pressed meanwhile: they are still there, with why`, async () => {
      const { p, call } = await start();
      call.answer({ error: 'Entity request refused', reason_code: 'missing_required_field', detail: 'no: missing_required_field' }, 400);
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
      assert.deepStrictEqual([p.writes().length, typedOn(p), Boolean(noteText(p)), noteRow(p).querySelector('.btn-primary').disabled], [1, newWords, true, false]);
      await goesOn(p);
    });

    await test(`a note ${which}, its words never answered, and all else pressed meanwhile: they are still there, as not sure`, async () => {
      const { p, call } = await start();
      call.fail(new TypeError('Failed to fetch'));
      for (let i = 0; i < 12 && !noteText(p); i += 1) await pass(p, 60000);
      assert.deepStrictEqual([p.writes().length, typedOn(p), noteText(p)], [1, newWords, unconfirmed(p)]);
      assert.ok(!noteRow(p).querySelector('.btn-primary').disabled);
    });

    await test(`a note ${which}, being hidden while words are typed: a save waits for its end, and the words stay when it is refused`, async () => {
      const p = await open(at, prepare);
      typeWords(p, newWords);
      const call = await pressed(p, () => noteDo(p, 'hide'));
      noteRow(p).querySelector('.btn-primary').click();
      await settle();
      assert.deepStrictEqual([p.writes().length, typedOn(p)], [1, newWords]);
      call.answer({ error: 'Entity request refused', reason_code: 'missing_required_field', detail: 'no: missing_required_field' }, 400);
      await settle();
      assert.deepStrictEqual([typedOn(p), noteRow(p).querySelector('.btn-primary').disabled], [newWords, false]);
    });
  }

  await test('a note\'s words saved, more typed and saved while the page is being read again: that press is held until the read ends, and nothing else goes before it', async () => {
    const p = await open(...NOTE_AT['in two facets'].slice(0, 1), CHANGES['moving a note'].prepare);
    const call = await saveWords(p);
    typeWords(p, 'more words');
    p.holds.push((one) => one.method === 'GET');
    await answered(p, call);
    const known = p.writes().length;
    assert.strictEqual(noteRow(p).querySelector('.btn-primary').disabled, true);
    noteRow(p).querySelector('.btn-primary').onclick();
    await settle();
    assert.deepStrictEqual([p.writes().length, typedOn(p)], [known, 'more words']);
    p.holds.length = 0;
    for (let i = 0; i < 3; i += 1) {
      p.calls.filter((one) => one.method === 'GET' && !one.settled).forEach((one) => one.answer(p.j.answers(one.url, {})));
      await pass(p, 1000);
    }
    const second = await pressed(p, () => noteRow(p).querySelector('.btn-primary').click());
    noteRow(p).querySelector('[data-note-action="hide"]').click();
    await settle();
    second.answer({ error: 'Entity request refused', reason_code: 'missing_required_field', detail: 'no: missing_required_field' }, 400);
    await settle();
    assert.deepStrictEqual([typedOn(p), p.writes().filter((one) => one.url.endsWith('/hide')).length], ['more words', 0]);
  });

  // `at` makes the first press's change, whose reply was lost, at one point of the
  // second press, which keeps the note in the other facet.
  const keepIn = (p, facet) => {
    if (!keepPanel(p)) noteDo(p, 'keep');
    const select = keepPanel(p).querySelector('select');
    select.value = facet;
    select.onchange();
    keepPanel(p).querySelector('.btn-primary').click();
  };
  const hides = (p) => p.j.sent.filter((line) => /\/hide\b/.test(line)).map((line) => line.split('/')[4]);
  const lostKeep = async (p, facet) => {
    p.j.next = { late: true, reply: noAnswer };
    keepIn(p, facet);
    await settle();
    for (let i = 0; i < 12 && keepPanel(p).querySelector('.error-message').hidden; i += 1) await pass(p, 60000);
    p.j.next = null;
    assert.strictEqual(keepPanel(p).querySelector('.error-message').textContent, unconfirmed(p));
  };
  await test('while a note is being kept in one facet no words can be typed for it, since its row goes', async () => {
    const p = await open(...NOTE_AT['in two facets']);
    noteDo(p, 'keep');
    const call = await pressed(p, () => keepIn(p, 'work'));
    keepPanel(p).querySelectorAll('button').at(-1).click();
    const edit = () => noteRow(p).querySelector('[data-note-action="edit"]');
    assert.strictEqual(edit().disabled, true);
    await answered(p, call);
    for (let i = 0; i < 3; i += 1) await pass(p, 1000);
    assert.deepStrictEqual([shownIn(p), edit().disabled], [['work'], false]);
  });

  for (const [when, at] of Object.entries({
    'before the second press': (p, land) => land(),
    'between its read and its request': (p, land) => {
      // The journal has read both by then, and both still show.
      const [notesAt, read] = p.j.reads[0];
      let left = 2;
      p.j.reads.unshift([notesAt, (id, query) => {
        const answer = structuredClone(read(id, query));
        if (query.get('facet') && (left -= 1) === 0) land();
        return answer;
      }]);
    },
    'after its request': () => {},
  })) {
    await test(`keeping a note in one facet, unconfirmed, then in another, and the first lands ${when}: it stays in the first`, async () => {
      const p = await open('/app/entities/#p1', folded('home', 'work'));
      await lostKeep(p, 'home');
      const land = () => p.j.late.splice(0).forEach((commit) => commit());
      at(p, land);
      keepIn(p, 'work');
      await settle();
      land();
      assert.deepStrictEqual([shownIn(p), hides(p)], [['home'], ['work']]);
      // What the row offers is what there is, as soon as a read shows it.
      if (keepPanel(p)) keepIn(p, 'work');
      await pass(p, 1000);
      assert.deepStrictEqual([shownIn(p), hides(p), Boolean(keepPanel(p)), Boolean(noteRow(p))], [['home'], ['work'], false, true]);
      assert.strictEqual(noteRow(p).dataset.foldedCopies, undefined);
    });
  }

  await test('keeping a note in one facet, unconfirmed: another isn\'t kept meanwhile, and the same one is, once', async () => {
    const p = await open('/app/entities/#p1', folded('home', 'work'));
    await lostKeep(p, 'home');
    keepIn(p, 'work');
    await settle();
    assert.deepStrictEqual([hides(p), keepPanel(p).querySelector('.error-message').textContent], [['work'], unconfirmed(p)]);
    keepIn(p, 'home');
    await settle();
    assert.deepStrictEqual([shownIn(p), hides(p), Boolean(keepPanel(p))], [['home'], ['work', 'work'], false]);
  });

  await test('keeping a note in one facet while keeping it in another is still out, also from a view that went: it stays in the first', async () => {
    for (const between of [() => {}, async (p) => {
      await goTo(p, '/app/entities/#p2');
      await goTo(p, '/app/entities/#p1');
    }]) {
      const p = await open('/app/entities/#p1', folded('home', 'work'));
      noteDo(p, 'keep');
      const call = await pressed(p, () => keepIn(p, 'home'));
      await between(p);
      noteDo(p, 'keep');
      if (keepPanel(p)) keepIn(p, 'work');
      await settle();
      assert.strictEqual(p.writes().length, 1, 'the other isn\'t taken before the first has ended');
      await answered(p, call);
      assert.deepStrictEqual([shownIn(p), hides(p)], [['home'], ['work']]);
    }
  });

  await test('keeping a note in one facet on a slow save, the panel closed and asked for again meanwhile: it is done, and nothing is left open', async () => {
    const p = await open('/app/entities/#p1', folded('home', 'work'));
    noteDo(p, 'keep');
    const call = await pressed(p, () => keepIn(p, 'home'));
    keepPanel(p).querySelectorAll('button').at(-1).click();
    assert.ok(!keepPanel(p));
    noteDo(p, 'keep');
    await answered(p, call);
    assert.deepStrictEqual([shownIn(p), Boolean(keepPanel(p)), Boolean(noteRow(p))], [['home'], false, true]);
    assert.ok(!noteRow(p).querySelector('[data-note-action="keep"]'));
  });

  for (const [at, facet] of ['home', 'work'].entries()) {
    await test(`keeping a note in one facet, hidden there meanwhile (${facet}): nothing goes, and the row shows what is left`, async () => {
      const p = await open('/app/entities/#p1', folded('home', 'work', 'garden'));
      noteDo(p, 'keep');
      p.j.notes[at].hidden = true;
      keepIn(p, facet);
      await settle();
      assert.deepStrictEqual([shownIn(p).length, hides(p), Boolean(keepPanel(p)), lastNotice(p)], [2, [], false, notSent(p)]);
      assert.strictEqual(noteRow(p).dataset.foldedCopies, '2');
    });
  }

  const saysKept = (p) => p.notices.some((notice) => notice.title.startsWith('kept in'));
  const undoLast = async (p) => {
    await p.notices.at(-1).buttons[0].onClick();
    await settle();
  };
  await test('keeping a note in one of three facets: one press, one request for each of the others, and its undo', async () => {
    const p = await open('/app/entities/#p1', folded('home', 'work', 'garden'));
    keepIn(p, 'work');
    await settle();
    assert.deepStrictEqual([shownIn(p), hides(p), p.notices.map((one) => one.title)], [['work'], ['home', 'garden'], ['kept in work; hidden from home and garden.']]);
    await undoLast(p);
    assert.deepStrictEqual([shownIn(p), p.j.sent.length], [['home', 'work', 'garden'], 4]);
  });

  for (const [first, second] of [['home', 'work'], ['work', 'home']]) {
    for (const keep of [first, second]) {
      await test(`hiding a note in ${first} and ${second}, and keeping it in ${keep} pressed while the second is out: never told as kept`, async () => {
        const p = await open('/app/entities/#p1', folded(first, second));
        p.holds.push((call) => call.url.includes(`/api/${second}/`) && call.url.endsWith('/hide'));
        noteDo(p, 'hide');
        await settle();
        const out = p.writes().at(-1);
        noteDo(p, 'keep');
        if (keepPanel(p)) keepIn(p, keep);
        await settle();
        assert.strictEqual(p.writes().at(-1), out, 'nothing else goes before it has ended');
        p.holds.length = 0;
        await answered(p, out);
        for (let i = 0; i < 3; i += 1) await pass(p, 1000);
        assert.deepStrictEqual([shownIn(p), hides(p), saysKept(p)], [[], [first, second], false]);
        // What the owner asked for first is told, with its undo.
        await undoLast(p);
        assert.strictEqual(shownIn(p).length, 2);
      });
    }

    await test(`keeping a note in ${first}, lost, pressed again and saved, undone, then in ${second}: the lost one can still land, so nothing goes`, async () => {
      const p = await open('/app/entities/#p1', folded('home', 'work'));
      await lostKeep(p, first);
      keepIn(p, first);
      await settle();
      assert.deepStrictEqual([shownIn(p), saysKept(p)], [[first], true]);
      await undoLast(p);
      assert.strictEqual(shownIn(p).length, 2);
      p.notices.length = 0;
      keepIn(p, second);
      await settle();
      p.j.late.pop()();
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
      assert.deepStrictEqual([shownIn(p), hides(p), saysKept(p)], [[first], [second, second], false]);
    });

    await test(`keeping a note in ${first}, lost, and after a reload in ${second}, with a yes to the question: nothing goes`, async () => {
      const storage = new Map();
      const p = await open('/app/entities/#p1', folded('home', 'work'), { storage });
      await lostKeep(p, first);
      const q = await open('/app/entities/#p1', undefined, { journal: p.j, storage });
      for (let i = 0; i < 2; i += 1) {
        keepIn(q, second);
        await settle();
        assert.ok(asking(q));
        await answer(q);
        assert.strictEqual(keepPanel(q).querySelector('.error-message').textContent, unconfirmed(q));
      }
      p.j.late.pop()();
      for (let i = 0; i < 3; i += 1) await pass(q, 1000);
      assert.deepStrictEqual([shownIn(q), hides(q), saysKept(q)], [[first], [second], false]);
      // Hiding it as a whole goes as before.
      noteDo(q, 'hide');
      await settle();
      for (let i = 0; i < 2 && asking(q); i += 1) await answer(q);
      assert.deepStrictEqual(shownIn(q), []);
    });

    // The yes was to another change of the note, and speaks for this one too.
    for (const [what, act] of Object.entries({
      'its words changed': async (q) => {
        noteDo(q, 'edit');
        noteRow(q).querySelector('textarea').value = 'runs the planning';
        noteRow(q).querySelector('.btn-primary').click();
      },
      'the whole row hidden and put back': async (q) => noteDo(q, 'hide'),
    })) {
      await test(`keeping a note in ${first}, lost, a reload, ${what}, then in ${second}: nothing goes`, async () => {
        const storage = new Map();
        const p = await open('/app/entities/#p1', folded('home', 'work'), { storage });
        await lostKeep(p, first);
        const q = await open('/app/entities/#p1', undefined, { journal: p.j, storage });
        await act(q);
        await settle();
        assert.ok(asking(q));
        for (let i = 0; i < 4 && asking(q); i += 1) await answer(q);
        if (!shownIn(q).length) await undoLast(q);
        for (let i = 0; i < 4 && asking(q); i += 1) await answer(q);
        assert.strictEqual(shownIn(q).length, 2);
        const known = hides(q).length;
        q.notices.length = 0;
        keepIn(q, second);
        await settle();
        for (let i = 0; i < 2 && asking(q); i += 1) await answer(q);
        p.j.late.pop()();
        for (let i = 0; i < 3; i += 1) await pass(q, 1000);
        assert.deepStrictEqual([shownIn(q), hides(q).length, saysKept(q)], [[first], known, false]);
      });
    }
  }

  await test('keeping a note in one of three facets, lost, then in another: what went is told with its undo, and one copy stays', async () => {
    const p = await open('/app/entities/#p1', folded('home', 'work', 'garden'));
    await lostKeep(p, 'home');
    keepIn(p, 'garden');
    await settle();
    assert.ok(asking(p));
    await answer(p);
    p.j.late.pop()();
    assert.deepStrictEqual([shownIn(p), hides(p), p.notices.map((one) => one.title)], [['garden'], ['work', 'home'], ['note hidden from home.', unconfirmed(p)]]);
    await p.notices[0].buttons[0].onClick();
    await settle();
    assert.deepStrictEqual(shownIn(p), ['home', 'garden']);
  });

  // Another tab or device hides the kept copy after the last read before the
  // request: the page can't stop that, and says only what it hid.
  for (const [how, meanwhile] of Object.entries({
    'hidden there by another tab meanwhile': (p) => { p.j.notes[0].hidden = true; },
    'and no read answers after it': (p) => { p.j.get[`${ONE}/p1/observations`] = noAnswer; },
  })) {
    await test(`keeping a note in one facet, ${how}: told as hidden, not as kept, with its undo`, async () => {
      const p = await open('/app/entities/#p1', folded('home', 'garden', 'work'));
      p.j.notes[1].hidden = true;
      const call = await pressed(p, () => keepIn(p, 'home'));
      meanwhile(p);
      await answered(p, call);
      for (let i = 0; i < 8; i += 1) await pass(p, 10000);
      assert.deepStrictEqual([hides(p), p.notices.map((one) => one.title), Boolean(keepPanel(p))], [['work'], ['note hidden from work.'], false]);
      p.j.get = {};
      p.j.sent.length = 0;
      await undoLast(p);
      assert.deepStrictEqual(p.j.sent.map((line) => line.split('/')[4] + line.split('/').at(-1)), ['workunhide']);
    });
  }

  await test('keeping a note in one facet, one of the others hidden meanwhile: only the one that shows is hidden', async () => {
    const p = await open('/app/entities/#p1', folded('home', 'garden', 'work'));
    noteDo(p, 'keep');
    p.j.notes[1].hidden = true;
    keepIn(p, 'home');
    await settle();
    assert.deepStrictEqual([shownIn(p), hides(p), Boolean(keepPanel(p))], [['home'], ['work'], false]);
  });

  await test('attaching on a facet\'s page: what is typed while it is out goes on as the description', async () => {
    const p = await open('/app/entities/?facet=home#p1');
    p.byId('attach-description').value = 'neighbour';
    const call = await pressed(p, () => p.byId('attach-entity-btn').click());
    p.byId('attach-description').value = 'neighbour, met at the fair';
    await answered(p, call);
    const box = p.byId('detail-description-container');
    assert.strictEqual(box.querySelector('textarea')?.value, 'neighbour, met at the fair');
    box.querySelector('.btn-primary').click();
    await settle();
    assert.strictEqual(facetNamed(p, 'p1', 'home').description, 'neighbour, met at the fair');
    assert.ok(!box.querySelector('textarea'));

    const q = await open('/app/entities/?facet=home#p1');
    q.byId('attach-description').value = 'neighbour';
    q.byId('attach-entity-btn').click();
    await settle();
    assert.deepStrictEqual([q.byId('detail-description-container').textContent, Boolean(q.byId('detail-description-container').querySelector('textarea'))], ['neighbour', false]);
  });

  // ---- what the owner ticks while a change of others is out

  const tick = (p, box, on = true) => { box.checked = on; p.doc.dispatch(box, { type: 'change' }); };
  const TICKED = {
    'deleting one from the list': {
      at: '/app/entities/', count: 1, prepare: withList, boxes: (p) => listed(p).map((row) => row.querySelector('input')), select: 'journal-select-btn',
      press: async (p) => { p.byId('journal-pick-delete').click(); await settle(); p.byId('entityDeleteModalConfirm').click(); },
    },
    'deleting several from the list': {
      at: '/app/entities/', count: 2, prepare: withList, boxes: (p) => listed(p).map((row) => row.querySelector('input')), select: 'journal-select-btn',
      press: async (p) => { p.byId('journal-pick-delete').click(); await settle(); p.byId('entityDeleteModalConfirm').click(); },
      // The journal's own answer for a set that stays.
      no: [{ done: [], failed: ['p1', 'p2'].map((id) => ({ id, folder: id, reason: 'busy' })) }, 200],
    },
    'detaching several from a facet': {
      at: '/app/entities/?facet=work', count: 2, boxes: (p) => picks(p).filter((box) => box.classList.contains('entity-card-pick')), select: 'facet-select-btn',
      press: async (p) => { p.byId('facet-pick-detach').click(); p.byId('confirmDetachBtn').click(); },
    },
    'moving several to another facet': {
      at: '/app/entities/?facet=work', count: 2, boxes: (p) => picks(p).filter((box) => box.classList.contains('entity-card-pick')), select: 'facet-select-btn',
      press: async (p) => { p.byId('facet-pick-move').click(); p.byId('facetMoveModalConfirm').click(); },
    },
  };
  for (const [name, { at, prepare, boxes, select, press, count, no = [{ error: 'x' }, 500] }] of Object.entries(TICKED)) {
    const started = async () => {
      const p = await open(at, prepare);
      p.byId(select).click();
      for (let i = 0; i < count; i += 1) tick(p, boxes(p)[i]);
      const call = await pressed(p, () => press(p));
      tick(p, boxes(p)[2]);
      return [p, call];
    };
    const ticked = (p) => boxes(p).map((box) => Boolean(box?.checked));

    await test(`${name}, and another one ticked before the answer: that one stays ticked, the others are let go`, async () => {
      const [p, call] = await started();
      await answered(p, call);
      assert.deepStrictEqual(ticked(p), [...Array(boxes(p).length - 1).fill(false), true]);
      assert.strictEqual(p.byId(select).hidden, true, 'the owner is still picking');
    });

    await test(`${name}, not made, and another one ticked before the answer: all are ticked`, async () => {
      const [p, call] = await started();
      call.answer(...no);
      await settle();
      assert.deepStrictEqual(ticked(p), [true, count > 1, true]);
    });

    await test(`${name}, not made, and the owner has let them go and ticked another before the answer: only that one is ticked`, async () => {
      const [p, call] = await started();
      p.byId(select.replace('select-btn', 'pick-done-some')).click();
      p.byId(select).click();
      tick(p, boxes(p)[2]);
      call.answer(...no);
      await settle();
      assert.deepStrictEqual(ticked(p), [false, false, true]);
    });
  }

  await test('several that couldn\'t be deleted aren\'t picked in another folder the owner has opened since', async () => {
    const { at, prepare, boxes, press, no } = TICKED['deleting several from the list'];
    const p = await open(at, prepare);
    p.byId('journal-select-btn').click();
    [0, 1].forEach((i) => tick(p, boxes(p)[i]));
    const call = await pressed(p, () => press(p));
    await goTo(p, '/app/entities/?folder=hidden');
    call.answer(...no);
    await settle();
    assert.deepStrictEqual([p.location.search, p.byId('journal-pick-bar').hidden], ['?folder=hidden', true]);
  });

  await test('two erased one after the other, one also from the backups: each receipt has its own choice', async () => {
    for (const first of [true, false]) {
      const p = await open('/app/entities/#p1');
      let chosen = first;
      p.window.BackupErase = { attach() {}, detach() {}, chosenIn: () => chosen, receiptIn: () => (chosen ? 'and the backups' : '') };
      const erase = (id) => pressed(p, async () => {
        await goTo(p, `/app/entities/#${id}`);
        await openDelete(p);
        p.byId('entityDeleteModalErase').click();
        p.byId('entityDeleteModalEraseConfirm').click();
      });
      const one = await erase('p1');
      chosen = !first;
      const two = await erase('p2');
      assert.deepStrictEqual([one.body.backups, two.body.backups], [first, !first]);
      for (const [call, backups] of [[one, first], [two, !first]]) {
        await answered(p, call);
        assert.strictEqual(p.notices.at(-1).message, backups ? 'and the backups' : undefined);
      }
    }
  });

  await test('attaching an entity again while its description is being written: that stays', async () => {
    const p = await open(CHANGES['attaching an entity again'].at, CHANGES['attaching an entity again'].prepare);
    const box = p.byId('detail-description-container');
    box.querySelector('.entity-desc-display').click();
    box.querySelector('textarea').value = 'half a line';
    p.byId('detail-detach-btn').click();
    await settle();
    assert.strictEqual(CHANGES['attaching an entity again'].saved(p), true);
    assert.strictEqual(box.querySelector('textarea')?.value, 'half a line');
    assert.ok(!p.byId('entity-detail-view').classList.contains('detached'));
  });

  await test('a note in two facets, its new words saved in one: the save button works again', async () => {
    const p = await open('/app/entities/#p1', (j) => {
      const copies = [{ id: 1, facet: 'work', content: 'runs planning' }, { id: 2, facet: 'home', content: 'runs planning' }];
      j.notes = [{ ...copies[0], entity: 'p1', copies }, { ...copies[1], entity: 'p1' }];
    });
    noteDo(p, 'edit');
    noteRow(p).querySelector('textarea').value = 'runs reviews';
    p.holds.push((call) => call.method === 'PATCH' && /\/home\//.test(call.url));
    noteRow(p).querySelector('.btn-primary').click();
    await settle();
    p.writes().at(-1).answer({ error: 'x' }, 500);
    await settle();
    assert.deepStrictEqual(p.j.notes.map((one) => one.content), ['runs reviews', 'runs planning']);
    assert.strictEqual(noteRow(p).querySelector('textarea')?.value, 'runs reviews');
    assert.strictEqual(noteRow(p).querySelector('.btn-primary').disabled, false);
  });

  await test('words for a facet the entity was added to in another window go on as its context', async () => {
    const p = await open('/app/entities/#p1');
    facetDo(p, 'add-toggle');
    ONLY(p, '.facet-add-composer input', facetsBox(p)).value = 'half a reason';
    await locked(p, () => facets(p, 'p1', p.j.facetOf('work'), p.j.facetOf('home')));
    assert.strictEqual(ONLY(p, '[data-facet-name="home"] .facet-rel-inline-edit textarea', facetsBox(p))?.value, 'half a reason');
  });

  await test('a change the page may no longer make is told in the page\'s words, not the server\'s', async () => {
    const p = await open('/app/entities/#p1');
    p.j.next = { commit: false, reply: refusal(503, 'local_access_closed') };
    CHANGES['renaming an entity'].press(p);
    await settle();
    assert.strictEqual(CHANGES['renaming an entity'].failed(p), p.window.JournalI18n.render('journal.window.entities.visible.text.failed.to.save.changes'));
  });

  // ---- a change's own notice can be pressed later, from anywhere

  const RECEIPTS = {
    'unhiding an entity': { change: 'hiding an entity', commit: 'unblock p1' },
    'adding an entity back': { change: 'keeping an entity out of a facet', commit: 'attach Person p1 work' },
    'showing a note again': { change: 'hiding a note', commit: 'unhide work 1' },
  };
  for (const [name, { change, commit }] of Object.entries(RECEIPTS)) {
    for (const away of [false, true]) {
      await test(`${name} from its receipt${away ? ', once the view has gone' : ''}: made once when the reply is lost, and a notice when it isn't made`, async () => {
        for (const made of [true, false]) {
          const p = await open(CHANGES[change].at, CHANGES[change].prepare);
          await CHANGES[change].press(p);
          await settle();
          const receipt = p.notices.at(-1);
          if (away) p.leave();
          p.j.next = made ? { reply: noAnswer } : { commit: false, reply: noAnswer };
          await receipt.buttons[0].onClick();
          await settle();
          assert.strictEqual(p.j.sent.length, 2);
          assert.deepStrictEqual(p.j.commits.slice(1), made ? [commit] : []);
          assert.strictEqual(p.notices.length, made ? 1 : 2);
          if (!made) assert.deepStrictEqual([p.notices[1].title, p.notices[1].message], [unconfirmed(p), 'Person p1']);
        }
      });
    }
  }

  await test('recovering from a receipt without an answer says it may be back, and asks before it goes again', async () => {
    const p = await open('/app/entities/#p1');
    await CHANGES['deleting an entity'].press(p);
    await settle();
    const [recover] = p.notices.at(-1).buttons;
    p.j.next = { reply: noAnswer };
    await recover.onClick();
    await settle();
    assert.strictEqual(p.notices.at(-1).message, p.window.JournalI18n.render('journal.window.entities.message.it.may.already.be.back.in'));
    recover.onClick();
    await settle();
    assert.ok(asking(p));
    assert.deepStrictEqual(p.j.commits, ['delete p1', 'recover t-p1']);
  });

  // The browser may send a request twice by itself. The second then finds it done.
  await test('an answer to a second copy of a change is not taken for a failure', async () => {
    const f = await open('/app/entities/#p1', withFaces);
    f.j.next = { reply: refusal(404, 'face_not_found') };
    FACES['turning a face down'].press(f);
    await settle();
    assert.ok(faceLine(f, 'status') && !faceLine(f, 'error'));

    const voice = CHANGES['removing a voice sample'];
    for (const made of [true, false]) {
      const v = await open(voice.at, voice.prepare);
      v.j.next = { commit: made, reply: () => ({ removed: 0 }) };
      voice.press(v);
      await settle();
      assert.strictEqual(voice.saved(v), made);
      if (!made) assert.strictEqual(voice.failed(v), copy.ENT_VOICE_CHANGED);
    }

    for (const [left, says] of [[[], 'it.may.already.be.back.in'], [[{ id: 't-p1' }], 'it.s.still.in.the.trash']]) {
      const p = await open('/app/entities/#p1');
      await CHANGES['deleting an entity'].press(p);
      await settle();
      const [recover] = p.notices.at(-1).buttons;
      p.j.next = { reply: () => ({ done: [], failed: [{ id: 't-p1', reason: 'gone' }] }) };
      p.j.get['/app/settings/api/trash'] = () => ({ items: left, stopped: [] });
      await recover.onClick();
      await settle();
      assert.strictEqual(p.notices.at(-1).message, p.window.JournalI18n.render(`journal.window.entities.message.${says}`));
    }
  });

  await test('the trash opens as a move of the page, not a page load', async () => {
    const p = await open('/app/entities/#p1');
    await CHANGES['deleting an entity'].press(p);
    await settle();
    const moves = [];
    p.window.solRouter = { ...p.window.solRouter, navigate: (url) => { moves.push(url); return true; } };
    p.notices.at(-1).buttons[1].onClick();
    assert.deepStrictEqual(moves, ['/app/settings#trash']);
    assert.strictEqual(p.loads.length, 0);
  });

  // ---- several at once

  await test('deleting an entity whose answer is lost says it may be in the trash, never that it went there', async () => {
    for (const elsewhere of [false, true]) {
      const p = await open('/app/entities/#p1');
      await openDelete(p);
      // Merged away in another window, it is just as gone.
      if (elsewhere) p.j.entities.delete('p1');
      p.j.next = { commit: !elsewhere, reply: noAnswer };
      p.byId('entityDeleteModalConfirm').click();
      await settle();
      assert.strictEqual(p.j.sent.length, 1);
      assert.strictEqual(p.notices.at(-1).message, p.window.JournalI18n.render('journal.window.entities.message.it.may.already.be.in.the'));
      assert.ok(p.visible('journal-entities-view'), 'gone, whatever took it');
    }
  });

  await test('erasing an entity whose answer is lost says it may be erased, never that it went to the trash', async () => {
    const p = await open('/app/entities/#p1');
    await openDelete(p);
    p.byId('entityDeleteModalErase').click();
    await settle();
    p.j.next = { reply: noAnswer };
    p.byId('entityDeleteModalEraseConfirm').click();
    await settle();
    assert.deepStrictEqual(p.j.commits, ['erase p1']);
    assert.strictEqual(p.notices.at(-1).message, p.window.JournalI18n.render('journal.window.entities.message.it.may.already.be.erased.reload'));
    assert.ok(p.visible('journal-entities-view'));
  });

  await test('moving several to another facet stops at the first that has no answer, and the rest stay picked', async () => {
    const p = await open('/app/entities/?facet=work');
    p.byId('facet-select-toggle')?.click();
    const picks = () => p.byId('entities-list-view').querySelectorAll('input').filter((box) => box.type === 'checkbox');
    if (!picks().length) p.byId('entities-list-view').querySelectorAll('button').find((b) => b.textContent === copy.ENT_PICK_START || /select/i.test(b.textContent)).click();
    picks().forEach((box) => { box.checked = true; p.doc.dispatch(box, { type: 'change' }); });
    p.byId('entities-list-view').querySelectorAll('button').find((b) => b.dataset.facetPick === 'move' || /move/i.test(b.textContent)).click();
    p.holds.push((call) => call.body?.entity_id === 'p2');
    p.byId('facetMoveModalConfirm').click();
    await settle();
    p.holds.length = 0;
    p.writes().at(-1).fail(noAnswer());
    await settle();
    assert.deepStrictEqual(p.j.commits, ['move p1 work home']);
    assert.strictEqual(p.writes().length, 2, 'the third is not sent');
    assert.strictEqual(picks().filter((box) => box.checked).length, 2);
    assert.ok(p.byId('entities-list-view').textContent.includes(unconfirmed(p)));
  });

  // Three facets, and three people picked in one of them.
  const withClub = (j) => { j.get['/app/settings/api/facets'] = () => ({ facets: ['work', 'home', 'club'].map((name) => ({ name, title: name, color: '#2f6fdd' })) }); };
  const cardPick = (p, at, on) => {
    const box = picks(p).filter((one) => one.classList.contains('entity-card-pick'))[at];
    box.checked = on;
    p.doc.dispatch(box, { type: 'change' });
  };
  const facetsNow = (p) => ['p1', 'p2', 'p3'].map((id) => p.j.entities.get(id).facets.filter((one) => !one.detached).map((one) => one.name).join('+'));
  const moveTo = async (p, facet) => {
    p.byId('facetMoveDestSelect').value = facet;
    p.byId('facetMoveModalConfirm').click();
    await settle();
  };
  const threeOut = async (method) => {
    const p = await open('/app/entities/?facet=work', withClub);
    const out = [];
    p.holds.push((call) => call.method === method && !out.length && out.push(call));
    p.byId('facet-select-btn').click();
    [0, 1, 2].forEach((at) => cardPick(p, at, true));
    return [p, out];
  };
  const NO_MOVE = { error: 'x', reason_code: 'invalid_request_value', detail: 'no: invalid_request_value' };

  for (const from of ['on the list', 'on its own page']) {
    for (const [how, end] of Object.entries({ answered: (p, call) => answered(p, call), refused: (p, call) => call.answer(NO_MOVE, 400) })) {
      await test(`moving three to a facet, and the first, still out, moved elsewhere ${from}, then ${how}: the other two go where they were asked to, and are told`, async () => {
        const [p, out] = await threeOut('POST');
        p.byId('facet-pick-move').click();
        await moveTo(p, 'home');
        if (from === 'on the list') {
          cardPick(p, 1, false);
          cardPick(p, 2, false);
          p.byId('facet-pick-move').click();
        } else {
          await goTo(p, '/app/entities/#p1');
          facetDo(p, 'move');
        }
        await moveTo(p, 'club');
        p.holds.length = 0;
        await end(p, out[0]);
        for (let i = 0; i < 6; i += 1) await pass(p, 1000);
        assert.deepStrictEqual(facetsNow(p).slice(1), ['home', 'home']);
        assert.strictEqual(p.writes().length, 4);
        const many = p.window.JournalI18n.render('journal.window.settings.clues.banner.moved.many', [['count', '2'], ['to_facet', 'home'], ['from_facet', 'work']]);
        assert.strictEqual(p.notices.filter((one) => one.title === many).length, 1);
      });
    }
  }

  await test('keeping three out of a facet, and the first added back while its answer is out: the other two are kept out, and told', async () => {
    const [p, out] = await threeOut('DELETE');
    p.byId('facet-pick-detach').click();
    p.byId('confirmDetachBtn').click();
    await settle();
    const reply = p.j.answers(out[0].url, { method: 'DELETE' });
    await goTo(p, '/app/entities/#p1');
    facetDo(p, 'add-back');
    await settle();
    p.holds.length = 0;
    out[0].answer(reply);
    for (let i = 0; i < 6; i += 1) await pass(p, 1000);
    assert.deepStrictEqual(facetsNow(p), ['work', '', '']);
    assert.strictEqual(p.notices.filter((one) => one.title === p.window.JournalI18n.render('journal.window.entities.facet.detach.set.done', [['total_quantity', p.window.JournalI18n.cardinalQuantity(2)], ['total', '2'], ['facet_name', 'work']])).length, 1);
  });

  const RUNS = {
    'moving three to a facet': ['Person p2 and Person p3', async () => {
      const [p, out] = await threeOut('POST');
      p.byId('facet-pick-move').click();
      await moveTo(p, 'home');
      return [p, out];
    }],
    'keeping three out of a facet': ['Person p2 and Person p3', async () => {
      const [p, out] = await threeOut('DELETE');
      p.byId('facet-pick-detach').click();
      p.byId('confirmDetachBtn').click();
      await settle();
      return [p, out];
    }],
    'new words for a note in two facets': [newWords, async () => {
      const p = await open('/app/entities/#p1', folded('home', 'work'));
      return [p, [await saveWords(p)]];
    }],
  };
  for (const [press, start] of Object.entries({
    'new words': (p) => saveWords(p),
    'keeping it in one facet': (p) => pressed(p, () => { noteDo(p, 'keep'); keepIn(p, 'home'); }),
    'hiding it': (p) => pressed(p, () => noteDo(p, 'hide')),
  })) {
    await test(`a note, ${press}, and the view left while the page is read again after it: on the return its row takes presses`, async () => {
      const p = await open('/app/entities/#p1', folded('home', 'work', 'garden'));
      const call = await start(p);
      const page = (one) => one.method === 'GET' && /\/journal\/entity\/p1$/.test(one.url);
      p.holds.push(page);
      await answered(p, call);
      for (let i = 0; i < 3; i += 1) await settle();
      assert.ok(p.calls.some((one) => page(one) && !one.settled), 'the page is being read');
      assert.strictEqual(noteRow(p).querySelector('[data-note-action="hide"]').disabled, true);
      p.leave();
      p.calls.filter((one) => !one.settled).forEach((one) => one.fail(new TypeError('aborted')));
      p.holds.length = 0;
      await settle();
      // One that was hidden shows again once that is undone.
      if (press === 'hiding it') p.j.notes.forEach((one) => { one.hidden = false; });
      p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', '/app/entities/#p1');
      p.place();
      await p.mount();
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
      assert.deepStrictEqual(['edit', 'hide'].map((one) => noteRow(p).querySelector(`[data-note-action="${one}"]`).disabled), [false, false]);
    });
  }

  // As the journal folds them: the copies with the same words are one row, and a
  // filter by facet shows that facet's alone.
  const foldedByWords = (...facets) => (j) => {
    folded(...facets)(j);
    const [notesAt, inFacet] = j.reads[0];
    j.reads.unshift([notesAt, (id, query) => {
      const counts = { all_count: 2, facet_counts: facets.map((facet) => ({ facet, title: facet, count: 1 })) };
      if (query.get('facet')) return { ...inFacet(id, query), ...counts };
      const items = [];
      j.notes.forEach((one) => {
        const copy = { id: one.id, facet: one.facet, facet_title: one.facet };
        const same = items.find((item) => item.content === one.content);
        if (same) same.copies.push(copy);
        else items.push({ ...one, facet_title: one.facet, source_day: '20261101', edited: false, copies: [copy] });
      });
      return { total: items.length, ...counts, offset: 0, limit: 200, has_more: false, items, hidden_items: [], hidden_count: 0 };
    }]);
  };
  // The first copy can be saved before the second asks. That stays said and
  // done, however the question ends, and is never sent again.
  const TWO_COPIES = {
    'and a yes: each copy goes once': [async (p) => { answerQuestion(p, true); }, true],
    'and no yes: that copy is left as it is': [async (p) => { answerQuestion(p, null); }],
    'and the words are changed at the question: that copy is left as it is': [async (p) => {
      typeWords(p, 'typed meanwhile');
      answerQuestion(p, true);
    }],
    'and the words are changed during the read after the yes: that copy is left as it is': [async (p, hold) => {
      const read = await hold(() => answerQuestion(p, true));
      typeWords(p, 'typed meanwhile');
      await answered(p, read);
    }],
    'and the read after the yes fails: that copy is left as it is': [async (p, hold) => {
      const read = await hold(() => answerQuestion(p, true));
      read.answer({ error: 'x', reason_code: 'entity_operation_failed' }, 500);
    }],
  };
  for (const order of [['home', 'work'], ['work', 'home']]) {
    for (const facet of order) {
      for (const [how, [end, all]] of Object.entries(TWO_COPIES)) {
        await test(`a note in ${order.join(' and ')}, over what an earlier visit saved in ${facet}, ${how}`, async () => {
          const p = await open('/app/entities/#p1', foldedByWords(...order));
          const turns = async () => { for (let i = 0; i < 4; i += 1) await pass(p, 500); };
          p.q(`[data-filter-facet="${facet}"]`).click();
          await turns();
          const call = await saveWords(p);
          p.leave();
          await settle();
          p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', '/app/entities/#p1');
          p.place();
          await p.mount();
          await turns();
          typeWords(p, 'runs reviews');
          const [save, field] = [noteRow(p).querySelector('.btn-primary'), noteRow(p).querySelector('textarea')];
          const known = p.writes().length;
          await answered(p, call);
          await turns();
          save.click();
          await turns();
          assert.ok(asking(p));
          await end(p, async (press) => {
            const before = p.calls.length;
            p.holds.push((one) => one.method === 'GET' && /\/observations$/.test(new URL(one.url, 'http://x').pathname));
            press();
            await settle();
            const [read] = p.calls.slice(before).filter((one) => !one.settled);
            assert.ok(read);
            p.holds.length = 0;
            return read;
          });
          await turns();
          const sent = p.writes().slice(known).map((one) => /api\/([a-z]+)\/entity/.exec(one.url)[1]);
          const first = order.slice(0, order.indexOf(facet));
          assert.deepStrictEqual(sent, all ? order : first);
          assert.strictEqual(asking(p), false);
          assert.deepStrictEqual(p.j.notes.map((one) => one.content), order.map((one) => {
            if (all || first.includes(one)) return 'runs reviews';
            return one === facet ? newWords : 'runs planning';
          }));
          if (all) return;
          assert.strictEqual(field.isConnected, true);
          assert.strictEqual(field.value, /words are changed/.test(how) ? 'typed meanwhile' : 'runs reviews');
          const told = first.length ? lastNotice(p) : field.closest('.observation-item').querySelector('.error-message').textContent;
          assert.match(told, /wasn't saved/);
          const shown = p.byId('journal-detail-moments').textContent;
          p.j.notes.forEach((one) => assert.ok(shown.includes(one.content), `the page shows what ${one.facet} has`));
        });
      }
    }
  }

  await test('a note in two facets, its save given up on behind one from before a lock: keeping it in one facet still goes', async () => {
    const p = await open('/app/entities/#p1', foldedByWords('home', 'work'));
    const turns = async (n = 4) => { for (let i = 0; i < n; i += 1) await pass(p, 1000); };
    p.q('[data-filter-facet="home"]').click();
    await turns();
    const call = await saveWords(p);
    p.leave();
    await settle();
    p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', '/app/entities/#p1');
    p.place();
    await p.mount();
    p.lock();
    await settle();
    p.unlock();
    await turns();
    typeWords(p, 'runs reviews');
    noteRow(p).querySelector('.btn-primary').click();
    await turns();
    answerQuestion(p, true);
    await turns(60);
    assert.match(noteText(p), /wasn't saved/);
    call.answer({ error: 'x', reason_code: 'missing_required_field' }, 400);
    await turns();
    noteDo(p, 'keep');
    keepPanel(p).querySelector('.btn-primary').click();
    await turns();
    assert.deepStrictEqual(p.notices.map((one) => one.title).filter((title) => /couldn't confirm/.test(title)), []);
    assert.strictEqual(shownIn(p).length, 1);
    assert.deepStrictEqual(p.j.notes.map((one) => one.content), ['runs planning', 'runs planning']);
  });

  // A field filled before a change from an earlier visit was made puts back what
  // that change took away. So its answer has the page read again, and a press on
  // what was open already is asked about first.
  const contextField = (p) => ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p));
  const described = (p) => p.byId('detail-description-container');
  const REPLACED = {
    'the words of a note': {
      prepare: (j) => { j.notes = [{ id: 1, entity: 'p1', facet: 'work', content: 'runs planning' }]; },
      write: (p, text) => { typeWords(p, text); },
      press: (p) => noteRow(p).querySelector('.btn-primary').click(),
      first: 'runs the planning', then: 'runs planning twice',
      shows: (p) => noteRow(p).textContent.includes('runs the planning'),
      holds: (p) => noteRow(p).querySelector('textarea')?.value,
      box: (p) => noteRow(p).querySelector('.error-message')?.textContent || '',
      has: (p) => p.j.notes[0].content,
      set: (p, text) => { p.j.notes[0].content = text; },
      open: (p) => noteDo(p, 'edit'),
      read: /\/journal\/entity\/p1\/observations$/,
      refuse: [400, 'missing_required_field'],
    },
    'an entity\'s name': {
      prepare: () => {},
      write: (p, text) => { p.byId('journal-detail-edit-name').value = text; },
      press: (p) => submit(p, 'journal-detail-edit-form'),
      first: 'Person One', then: 'Person 1',
      shows: (p) => p.byId('journal-detail-name').textContent === 'Person One',
      holds: (p) => p.byId('journal-detail-edit-name').value,
      box: lineOf('journal-detail-edit-error'),
      has: (p) => p.j.entities.get('p1').name,
      set: (p, text) => { p.j.entities.get('p1').name = text; },
      refuse: [400, 'invalid_entity_type'],
      read: /\/journal\/entity\/p1$/,
    },
    'a facet\'s context': {
      prepare: () => {},
      write: (p, text) => {
        if (!contextField(p)) facetDo(p, 'context');
        contextField(p).value = text;
      },
      press: (p) => ONLY(p, '.facet-rel-inline-edit .btn-primary', facetsBox(p)).click(),
      first: 'leads the team', then: 'lead',
      shows: (p) => facetsBox(p).textContent.includes('leads the team'),
      holds: (p) => contextField(p)?.value,
      box: (p) => facetsBox(p).querySelector('.facet-rel-inline-edit .error-message')?.textContent || '',
      has: (p) => facetNamed(p, 'p1', 'work').description,
      set: (p, text) => { facetNamed(p, 'p1', 'work').description = text; },
      refuse: [400, 'missing_request_body'],
      open: (p) => facetDo(p, 'context'),
      read: /\/journal\/entity\/p1$/,
    },
    'a description on a facet\'s page': {
      at: '/app/entities/?facet=work#p1',
      prepare: () => {},
      write: (p, text) => {
        if (!described(p).querySelector('textarea')) described(p).querySelector('.entity-desc-display').click();
        described(p).querySelector('textarea').value = text;
      },
      press: (p) => described(p).querySelector('.btn-primary').click(),
      first: 'leads the team', then: 'lead',
      shows: (p) => described(p).querySelector('.entity-desc-display')?.textContent === 'leads the team',
      holds: (p) => described(p).querySelector('textarea')?.value,
      // It hides again by itself.
      box: (p) => p.byId('description-save-error').textContent,
      // Its editor stands where the words are shown.
      look: (p) => described(p).querySelector('.btn-secondary').click(),
      has: (p) => facetNamed(p, 'p1', 'work').description,
      set: (p, text) => { facetNamed(p, 'p1', 'work').description = text; },
      refuse: [400, 'missing_request_body'],
      open: (p) => described(p).querySelector('.entity-desc-display').click(),
      read: /\/journal\/entity\/p1$/,
    },
  };
  // A field the owner never touched is sent along with the one they changed.
  for (const by of ['the view', 'another entity']) {
    for (const order of ['before the press', 'after the press']) {
      for (const [first, field, then, both] of [
        ['a new name', 'journal-detail-edit-type', 'Company', { name: 'Person One', type: 'Company', aka: [] }],
        ['another type', 'journal-detail-edit-name', 'Person One', { name: 'Person One', type: 'Company', aka: [] }],
        ['another other name', 'journal-detail-edit-name', 'Person One', { name: 'Person One', type: 'Person', aka: ['Pia'] }],
      ]) {
        await test(`${first} saved from here before ${by} was left, ${order} that changes only another field: it is never undone`, async () => {
          const wait = async (p) => { for (let i = 0; i < 4; i += 1) await pass(p, 500); };
          const p = await open('/app/entities/#p1');
          p.j.entities.get('p1').aka = [];
          const call = await pressed(p, () => {
            if (first === 'a new name') p.byId('journal-detail-edit-name').value = 'Person One';
            else if (first === 'another type') p.byId('journal-detail-edit-type').value = 'Company';
            else p.byId('journal-detail-edit-akas').value = 'Pia';
            submit(p, 'journal-detail-edit-form');
          });
          if (by === 'the view') {
            p.leave();
            await settle();
            p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', '/app/entities/#p1');
            p.place();
            await p.mount();
          } else {
            await goTo(p, '/app/entities/#p2');
            await goTo(p, '/app/entities/#p1');
          }
          await wait(p);
          p.byId(field).value = then;
          if (order === 'after the press') submit(p, 'journal-detail-edit-form');
          await settle();
          await answered(p, call);
          await wait(p);
          const now = () => (({ name, type, aka }) => ({ name, type, aka: aka || [] }))(p.j.entities.get('p1'));
          for (let i = 0; i < 3 && JSON.stringify(now()) !== JSON.stringify(both); i += 1) {
            if (asking(p)) answerQuestion(p, null);
            await wait(p);
            submit(p, 'journal-detail-edit-form');
            await wait(p);
          }
          assert.deepStrictEqual(now(), both);
          const sent = p.writes().slice(1).map((one) => ({ name: one.body.name, type: one.body.type, aka: one.body.aka }));
          assert.deepStrictEqual(sent, [both], 'no other value ever went');
        });
      }
    }
  }

  for (const [name, form] of Object.entries(REPLACED)) {
    const wait = async (p, n = 4) => { for (let i = 0; i < n; i += 1) await pass(p, 500); };
    const { at = '/app/entities/#p1' } = form;
    // The journal has neither the note nor the entity any more.
    const forgetIt = (p) => { if (p.j.notes.length) p.j.notes = []; else p.j.entities.delete('p1'); };
    const reopen = (p) => { if (form.holds(p) === undefined) form.open(p); };
    const visit = async (p) => {
      p.leave();
      await settle();
      p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', at);
      p.place();
      await p.mount();
      await wait(p);
    };
    // To another entity and back, without leaving the view.
    const roundTrip = async (p) => {
      await goTo(p, at.replace('#p1', '#p2'));
      await wait(p);
      await goTo(p, at);
      await wait(p);
    };
    // Changed, left before the answer, and opened again, with the new text typed unless told.
    const back = async ({ typed = true, by = visit } = {}) => {
      const p = await open(at, form.prepare);
      const call = await pressed(p, () => { form.write(p, form.first); form.press(p); });
      await by(p);
      assert.strictEqual(form.shows(p), false);
      if (typed) form.write(p, form.then);
      return [p, call, p.writes().length];
    };
    const land = async (p, call) => { await answered(p, call); await wait(p); };
    const again = async (p) => { form.press(p); await wait(p); };
    const kept = (p, known) => {
      assert.strictEqual(p.writes().length, known, 'nothing is sent');
      assert.strictEqual(form.has(p), form.first);
      assert.strictEqual(form.holds(p), form.then, 'what was typed stays');
    };

    await test(`${name}, saved after its view had gone and come back: it is shown, and the fields start from it`, async () => {
      const [p, call, known] = await back({ typed: false });
      await land(p, call);
      assert.strictEqual(form.shows(p), true);
      reopen(p);
      assert.strictEqual(form.holds(p), form.first);
      form.write(p, form.then);
      await again(p);
      assert.strictEqual(asking(p), false);
      assert.strictEqual(p.writes().length, known + 1);
      assert.strictEqual(form.has(p), form.then);
      // Compared once, it is over: the next save has nothing to read first.
      reopen(p);
      form.write(p, 'the third');
      p.holds.push((one) => one.method === 'GET');
      form.press(p);
      await settle();
      assert.strictEqual(p.writes().length, known + 2);
    });

    await test(`${name}, answered before its view was left: an earlier visit's save is over, and the next has nothing to read first`, async () => {
      const p = await open(at, form.prepare);
      const call = await pressed(p, () => { form.write(p, form.first); form.press(p); });
      await land(p, call);
      await visit(p);
      reopen(p);
      form.write(p, form.then);
      const known = p.writes().length;
      p.holds.push((one) => one.method === 'GET');
      form.press(p);
      await settle();
      assert.strictEqual(p.writes().length, known + 1);
    });

    await test(`${name}, saved by an earlier visit while the view is being built again: it is shown`, async () => {
      const p = await open(at, form.prepare);
      const call = await pressed(p, () => { form.write(p, form.first); form.press(p); });
      p.leave();
      await settle();
      p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', at);
      p.place();
      const before = p.calls.length;
      const state = (one) => one.method === 'GET' && one.url.endsWith('/app/entities/api/state');
      p.holds.push(state);
      const built = p.mount();
      await settle();
      const [held] = p.calls.slice(before).filter(state);
      assert.ok(held && !held.settled, 'the view waits for its first read');
      await answered(p, call);
      p.holds.length = 0;
      await answered(p, held);
      await built;
      await wait(p);
      assert.strictEqual(form.shows(p), true);
    });

    for (const order of ['before the press', 'after the press']) {
      await test(`${name}, typed anew over what was saved from here before another entity was opened, ${order}: asked first, then sent once`, async () => {
        const [p, call, known] = await back({ by: roundTrip });
        if (order === 'after the press') await again(p);
        assert.strictEqual(p.writes().length, known);
        await land(p, call);
        // A note takes no press while a change to it is out.
        if (!asking(p)) await again(p);
        assert.ok(asking(p));
        kept(p, known);
        answerQuestion(p, true);
        await wait(p);
        assert.strictEqual(p.writes().length, known + 1);
        assert.strictEqual(form.has(p), form.then);
      });
      for (const yes of [true, false]) {
        await test(`${name}, typed anew over what an earlier visit saved ${order}: asked first, ${yes ? 'then sent once' : 'and not sent'}`, async () => {
          const [p, call, known] = await back();
          if (order === 'before the press') {
            await land(p, call);
            assert.strictEqual(form.holds(p), form.then, 'the page read again leaves what is typed');
            await again(p);
          } else {
            await again(p);
            assert.strictEqual(p.writes().length, known, 'it waits for the one before it');
            await land(p, call);
          }
          kept(p, known);
          assert.match(p.q('.convey-question').textContent, /journal\.window\.shared\.write\.again\.question|an earlier change here/);
          answerQuestion(p, yes ? true : null);
          await wait(p);
          if (yes) {
            assert.strictEqual(p.writes().length, known + 1);
            assert.strictEqual(form.has(p), form.then);
            return;
          }
          kept(p, known);
          assert.notStrictEqual(form.box(p), '');
          form.look?.(p);
          assert.strictEqual(form.shows(p), true, 'the page shows what the journal has');
        });
      }
    }

    await test(`${name}, over what an earlier visit saved, and changed once more while the question is open: asked again`, async () => {
      const [p, call, known] = await back();
      await land(p, call);
      await again(p);
      const now = form.has(p);
      form.set(p, 'by someone else');
      assert.notStrictEqual(form.has(p), now);
      answerQuestion(p, true);
      await wait(p);
      assert.strictEqual(p.writes().length, known, 'the yes was for the other one');
      assert.ok(asking(p));
      answerQuestion(p, true);
      await wait(p);
      assert.strictEqual(p.writes().length, known + 1);
      assert.strictEqual(form.has(p), form.then);
    });

    for (const [end, act] of Object.entries({
      'the PIN is needed': async (p) => { p.lock(); await settle(); p.unlock(); await settle(); if (asking(p)) answerQuestion(p, true); },
      'the text is changed': async (p) => { form.write(p, `${form.then}, or so`); answerQuestion(p, true); },
      'the view is left': async (p) => { p.leave(); },
    })) {
      await test(`${name}, over what an earlier visit saved, and ${end} at the question: nothing is sent`, async () => {
        const [p, call, known] = await back();
        await land(p, call);
        await again(p);
        assert.ok(asking(p));
        await act(p);
        await wait(p);
        assert.strictEqual(p.writes().length, known);
        assert.strictEqual(form.has(p), form.first);
      });
    }

    for (const [end, fails] of Object.entries({
      'fails': (one) => one.answer({ error: 'x', reason_code: 'entity_operation_failed' }, 500),
      'gets no answer': (one) => one.fail(noAnswer()),
      'says nothing of it': (one) => one.answer({}),
    })) await test(`${name}, over what an earlier visit saved, when reading that ${end}: nothing is sent`, async () => {
      const [p, call, known] = await back();
      await land(p, call);
      const before = p.calls.length;
      p.holds.push((one) => one.method === 'GET' && form.read.test(new URL(one.url, ORIGIN).pathname));
      form.press(p);
      await settle();
      const reads = p.calls.slice(before).filter((one) => !one.settled);
      assert.ok(reads.length, 'it is read first');
      // The shell asks again by itself for a read that got no answer.
      for (let i = 0; i < 12; i += 1) {
        p.calls.slice(before).filter((one) => !one.settled).forEach(fails);
        await pass(p, 1000);
      }
      p.holds.length = 0;
      await wait(p);
      kept(p, known);
      assert.strictEqual(asking(p), false);
      assert.notStrictEqual(form.box(p), '');
    });

    await test(`${name}, over what an earlier visit saved, when the journal no longer has it: nothing is sent`, async () => {
      const [p, call, known] = await back();
      await land(p, call);
      forgetIt(p);
      form.press(p);
      await wait(p, 1);
      assert.strictEqual(p.writes().length, known);
      assert.strictEqual(asking(p), false);
    });

    await test(`${name}, after an earlier visit's was refused: sent without a question`, async () => {
      const [p, call, known] = await back();
      call.answer(refusal(400, name.startsWith('the words') ? 'missing_required_field' : 'invalid_entity_type')());
      await wait(p);
      await again(p);
      assert.strictEqual(asking(p), false);
      assert.strictEqual(p.writes().length, known + 1);
      assert.strictEqual(form.has(p), form.then);
    });

    // What the journal does with a change whose reply was lost, whenever it gets to it.
    const landsLate = (p, call) => { p.j.answers(call.url, { method: call.method, body: JSON.stringify(call.body) }); };
    const anew = async (p, text) => {
      reopen(p);
      form.write(p, text);
      await again(p);
    };
    for (const when of ['before any question', 'after the yes']) {
      await test(`${name}, over what an earlier visit saved, and the text is changed during the read ${when}: nothing is sent`, async () => {
        const [p, call, known] = await back();
        await land(p, call);
        const after = when === 'after the yes';
        if (after) await again(p);
        assert.strictEqual(asking(p), after);
        const before = p.calls.length;
        p.holds.push((one) => one.method === 'GET' && form.read.test(new URL(one.url, 'http://x').pathname));
        if (after) answerQuestion(p, true); else form.press(p);
        await settle();
        const [read] = p.calls.slice(before).filter((one) => !one.settled);
        assert.ok(read);
        p.holds.length = 0;
        form.write(p, 'typed meanwhile');
        await answered(p, read);
        await wait(p);
        assert.strictEqual(asking(p), false);
        assert.strictEqual(p.writes().length, known, 'nothing is sent');
        assert.strictEqual(form.has(p), form.first);
        assert.strictEqual(form.holds(p), 'typed meanwhile');
      });
    }

    // The entity is open all along. A lock leaves nothing to say what was sent.
    for (const typed of ['before the lock', 'after the unlock']) {
      for (const ends of ['lands', 'is refused', 'never ends', 'lands, with more typed meanwhile']) {
        await test(`${name}, typed anew ${typed} with the first save still out, which ${ends}: a yes never goes before it`, async () => {
          const p = await open(at, form.prepare);
          const old = form.has(p);
          const call = await pressed(p, () => { form.write(p, form.first); form.press(p); });
          if (typed === 'before the lock') form.write(p, form.then);
          p.lock();
          await settle();
          p.unlock();
          await settle();
          await wait(p);
          if (typed !== 'before the lock') { reopen(p); form.write(p, form.then); }
          const known = p.writes().length;
          await again(p);
          assert.ok(asking(p));
          answerQuestion(p, true);
          await wait(p);
          assert.deepStrictEqual([p.writes().length, form.has(p)], [known, old], 'nothing goes yet');
          if (/meanwhile/.test(ends)) form.write(p, 'more still');
          if (ends === 'never ends') {
            await wait(p, 64);
            assert.match(form.box(p), /wasn't saved/);
            assert.deepStrictEqual([p.writes().length, form.has(p), form.holds(p)], [known, old, form.then]);
            return;
          }
          await answered(p, call, ends === 'is refused' ? form.refuse : undefined);
          await wait(p);
          assert.deepStrictEqual([p.writes().length, form.has(p)], [known + 1, form.then], 'once, and last');
          if (/meanwhile/.test(ends)) assert.strictEqual(form.holds(p), 'more still');
          await wait(p, 20);
          assert.deepStrictEqual([p.writes().length, form.has(p)], [known + 1, form.then]);
        });
      }
    }

    // After a lock nobody but the owner can say what was sent before it.
    const afterLock = async () => {
      const [p, call, known] = await back();
      p.lock();
      await settle();
      p.unlock();
      await settle();
      await wait(p);
      reopen(p);
      form.write(p, form.then);
      await again(p);
      assert.ok(asking(p) && !call.settled);
      return [p, call, known];
    };
    const unsent = (p, known, text = form.then) => {
      assert.strictEqual(p.writes().length, known, 'nothing is sent');
      assert.strictEqual(asking(p), false);
      assert.strictEqual(form.holds(p), text, 'what was typed stays');
    };
    await test(`${name}, over what an earlier visit sent before a lock: a yes waits for that one, then goes once`, async () => {
      const [p, call, known] = await afterLock();
      answerQuestion(p, true);
      await wait(p);
      unsent(p, known);
      await land(p, call);
      assert.strictEqual(asking(p), false);
      assert.strictEqual(p.writes().length, known + 1);
      assert.strictEqual(form.has(p), form.then);
    });

    await test(`${name}, over what an earlier visit sent before a lock, and that one stays out: a yes sends nothing`, async () => {
      const [p, call, known] = await afterLock();
      answerQuestion(p, true);
      for (let i = 0; i < 90; i += 1) await pass(p, 1000);
      unsent(p, known);
      assert.match(form.box(p), /wasn't saved/);
      await land(p, call);
      unsent(p, known);
      assert.strictEqual(form.has(p), form.first);
      await again(p);
      assert.ok(asking(p), 'the same press can still be made');
    });

    for (const [end, meanwhile] of Object.entries({
      'what is there can\'t be read': (p) => {
        p.holds.push((one) => one.method === 'GET' && form.read.test(new URL(one.url, 'http://x').pathname));
        return async () => {
          const reads = p.calls.filter((one) => !one.settled && one.method === 'GET');
          assert.ok(reads.length);
          reads.forEach((one) => one.answer({ error: 'x', reason_code: 'entity_operation_failed' }, 500));
          await wait(p);
        };
      },
      'the text is changed at the question': (p) => { form.write(p, 'typed meanwhile'); },
      'the journal no longer has it': (p) => { p.gone = true; },
    })) {
      await test(`${name}, over what an earlier visit sent before a lock, and ${end}: a yes sends nothing`, async () => {
        const [p, call, known] = await afterLock();
        const rest = meanwhile(p);
        const typed = form.holds(p);
        answerQuestion(p, true);
        await wait(p);
        if (p.gone) {
          call.answer(p.j.answers(call.url, { method: call.method, body: JSON.stringify(call.body) }));
          forgetIt(p);
          await wait(p, 1);
          assert.strictEqual(p.writes().length, known, 'nothing is sent');
          return;
        }
        await land(p, call);
        await rest?.();
        unsent(p, known, typed);
        assert.strictEqual(form.has(p), form.first);
        assert.match(form.box(p), /wasn't saved/);
      });
    }

    for (const yes of [true, false]) await test(`${name}, lost before its view was left, and landing after the next was drawn: asked first, ${yes ? 'then sent once' : 'and shown without a yes'}`, async () => {
      const p = await open(at, form.prepare);
      const call = await pressed(p, () => { form.write(p, form.first); form.press(p); });
      call.fail(noAnswer());
      await wait(p, 40);
      assert.match(form.box(p), /couldn't confirm/);
      await visit(p);
      reopen(p);
      form.write(p, form.then);
      const known = p.writes().length;
      landsLate(p, call);
      await again(p);
      assert.ok(asking(p));
      kept(p, known);
      answerQuestion(p, yes ? true : null);
      await wait(p);
      if (!yes) {
        kept(p, known);
        form.look?.(p);
        assert.strictEqual(form.shows(p), true, 'the page shows what was in the way');
        return;
      }
      assert.strictEqual(p.writes().length, known + 1);
      assert.strictEqual(form.has(p), form.then);
    });

    await test(`${name}, one never answered, and one from the next visit that was: the first is still asked about`, async () => {
      const [p, call] = await back();
      call.fail(noAnswer());
      await wait(p);
      await again(p);
      const second = await pressed(p, async () => { answerQuestion(p, true); await wait(p); });
      assert.strictEqual(second.settled, false);
      await visit(p);
      await land(p, second);
      const save = async (text) => {
        reopen(p);
        form.write(p, text);
        await again(p);
      };
      await save('the third');
      if (asking(p)) answerQuestion(p, true);
      await wait(p);
      assert.strictEqual(form.has(p), 'the third');
      reopen(p);
      form.write(p, 'the fourth');
      landsLate(p, call);
      const known = p.writes().length;
      await again(p);
      assert.ok(asking(p));
      assert.deepStrictEqual([p.writes().length, form.has(p)], [known, form.first]);
    });

    await test(`${name}, after an earlier visit's got no answer, and the text is changed at the question: nothing is sent`, async () => {
      const [p, call, known] = await back();
      call.fail(noAnswer());
      await wait(p);
      await again(p);
      assert.ok(asking(p));
      form.write(p, 'typed meanwhile');
      answerQuestion(p, true);
      await wait(p);
      unsent(p, known, 'typed meanwhile');
    });

    await test(`${name}, after an earlier visit's got no answer, and it lands while the question is open: one yes is enough`, async () => {
      const [p, call, known] = await back();
      call.fail(noAnswer());
      await wait(p);
      await again(p);
      assert.ok(asking(p));
      landsLate(p, call);
      answerQuestion(p, true);
      await wait(p);
      assert.strictEqual(asking(p), false);
      assert.strictEqual(p.writes().length, known + 1);
      assert.strictEqual(form.has(p), form.then);
    });

    await test(`${name}, after an earlier visit's got no answer, and it lands two saves later: the next one is asked about it`, async () => {
      const [p, call, known] = await back();
      call.fail(noAnswer());
      await wait(p);
      await again(p);
      answerQuestion(p, true);
      await wait(p);
      await anew(p, 'the third');
      assert.strictEqual(asking(p), false);
      assert.deepStrictEqual([p.writes().length, form.has(p)], [known + 2, 'the third']);
      landsLate(p, call);
      assert.strictEqual(form.has(p), form.first);
      await anew(p, 'the fourth');
      assert.ok(asking(p));
      assert.deepStrictEqual([p.writes().length, form.has(p)], [known + 2, form.first]);
    });

    await test(`${name}, after an earlier visit's got no answer and isn't there: it can still land, so it is asked, once`, async () => {
      const [p, call, known] = await back();
      call.fail(noAnswer());
      await wait(p);
      await again(p);
      assert.ok(asking(p));
      assert.strictEqual(p.writes().length, known);
      answerQuestion(p, true);
      await wait(p);
      assert.strictEqual(asking(p), false);
      assert.strictEqual(p.writes().length, known + 1);
      assert.strictEqual(form.has(p), form.then);
    });
  }

  await test('another note than the one an earlier visit changed: sent at once, and nothing is read for it', async () => {
    const p = await open('/app/entities/#p1', (j) => {
      j.notes = [1, 2].map((id) => ({ id, entity: 'p1', facet: 'work', content: `note ${id}` }));
    });
    const row = (n) => p.byId('journal-detail-moments').querySelectorAll('.observation-item')[n];
    const write = (n, text) => {
      row(n).querySelector('.note-menu-btn').click();
      row(n).querySelector('[data-note-action="edit"]').click();
      row(n).querySelector('textarea').value = text;
      row(n).querySelector('.btn-primary').click();
    };
    const call = await pressed(p, () => write(0, 'note one'));
    p.leave();
    await settle();
    p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', '/app/entities/#p1');
    p.place();
    await p.mount();
    for (let i = 0; i < 4; i += 1) await pass(p, 500);
    const before = p.calls.length;
    const sent = await pressed(p, () => write(1, 'note two'));
    assert.deepStrictEqual(p.calls.slice(before).map((one) => one.method), ['PATCH']);
    assert.match(sent.url, /observations\/2$/);
    assert.strictEqual(asking(p), false);
    await answered(p, sent);
    await answered(p, call);
    assert.deepStrictEqual(p.j.notes.map((one) => one.content), ['note one', 'note two']);
  });

  for (const [name, [item, start]] of Object.entries(RUNS)) {
    await test(`${name}, and the view left while the first is out: what never went is told, by name`, async () => {
      const [p, out] = await start();
      p.leave();
      p.holds.length = 0;
      await answered(p, out[0]);
      for (let i = 0; i < 6; i += 1) await pass(p, 1000);
      assert.deepStrictEqual([p.writes().length, p.notices.map((one) => [one.title, one.message])], [1, [[notSent(p), item]]]);
    });

    await test(`${name}, and access ends while the first is out: nothing more goes`, async () => {
      const [p] = await start();
      p.window.SolWrites.dropAll();
      p.holds.length = 0;
      for (let i = 0; i < 6; i += 1) await pass(p, 1000);
      assert.deepStrictEqual([p.writes().length, p.notices.length], [1, 0]);
    });
  }

  await test('deleting several whose answer is lost: sent once, the list says which are left, and nothing says they are still there', async () => {
    const p = await open('/app/entities/', withList);
    p.byId('journal-select-btn').click();
    const rows = () => p.byId('journal-entity-cards-content').querySelectorAll('.journal-row');
    rows().slice(0, 2).forEach((row) => {
      const box = row.querySelector('input');
      box.checked = true;
      p.doc.dispatch(box, { type: 'change' });
    });
    p.byId('journal-pick-delete').click();
    await settle();
    p.j.next = { reply: noAnswer };
    p.byId('entityDeleteModalConfirm').click();
    await settle();
    assert.deepStrictEqual(p.j.commits, ['delete p1,p2']);
    assert.strictEqual(p.j.sent.length, 1);
    assert.strictEqual(rows().length, 1);
    assert.strictEqual(p.notices.at(-1).message, p.window.JournalI18n.render('journal.window.entities.message.they.may.already.be.in.the'));
  });

  for (const made of [true, false]) {
    await test(`merging a pair of duplicates without an answer, ${made ? 'made: it is counted as merged' : 'not made: nobody can tell, and it asks before it goes again'}`, async () => {
      const p = await open('/app/entities/?folder=duplicates', withPairs(pair(1)));
      const merge = async () => {
        const box = p.byId('journal-dups-panel').querySelector('.journal-dup-row input');
        box.checked = true;
        p.doc.dispatch(box, { type: 'change' });
        p.byId('journal-dups-panel').querySelector('[data-action="dup-merge"]').click();
        await settle();
        p.byId('journal-dups-panel').querySelector('[data-action="dup-merge-confirm"]').click();
        for (let i = 0; i < 4; i += 1) await pass(p, 1000);
      };
      p.j.next = { commit: made, reply: noAnswer };
      await merge();
      const status = p.byId('journal-dups-panel').querySelector('[data-tidy-state="dup-status"]').textContent;
      assert.strictEqual(status.includes(unconfirmed(p)), !made);
      assert.strictEqual(p.j.sent.length, 1);
      if (made) return;
      p.j.next = null;
      await merge();
      assert.ok(asking(p));
      await answer(p);
      assert.deepStrictEqual(p.j.commits, ['pair s1']);
    });
  }

  await test('merging a pair of duplicates that was not made, and the pair left the list another way: not counted as merged', async () => {
    const p = await open('/app/entities/?folder=duplicates', withPairs(pair(1), pair(2)));
    const panel = p.byId('journal-dups-panel');
    const box = panel.querySelector('.journal-dup-row input');
    box.checked = true;
    p.doc.dispatch(box, { type: 'change' });
    panel.querySelector('[data-action="dup-merge"]').click();
    await settle();
    p.j.next = { commit: false, reply: noAnswer };
    p.j.pairs = [pair(2)];
    panel.querySelector('[data-action="dup-merge-confirm"]').click();
    for (let i = 0; i < 4; i += 1) await pass(p, 1000);
    assert.strictEqual(panel.querySelector('[data-tidy-state="dup-status"]').textContent, unconfirmed(p));
  });

  await test('a pair the journal says went wrong is told as merged only when it was', async () => {
    const made = await open('/app/entities/?folder=duplicates', (j) => { withPairs(pair(1))(j); j.pairUnnoted = true; });
    assert.strictEqual(await pairStatus(made, 'dup-merge'), say(made, 'merge.merge.done', 1));
    const not = await open('/app/entities/?folder=duplicates', (j) => { withPairs(pair(1))(j); j.pairNotFound = true; });
    assert.strictEqual(await pairStatus(not, 'dup-merge'), say(not, 'window.explanation.couldn.t.merge.it.it.s'));
  });

  await test('keeping pairs separate says so only on the journal\'s word', async () => {
    const kept = await open('/app/entities/?folder=duplicates', withPairs(pair(1), pair(2)));
    assert.strictEqual(await pairStatus(kept, 'dup-keep'), say(kept, 'merge.keep.done', 2));
    // Merged in another window meanwhile, it is off the list too.
    const lost = await open('/app/entities/?folder=duplicates', withPairs(pair(1)));
    lost.j.next = { commit: false, reply: () => { lost.j.pairs = []; return noAnswer(); } };
    assert.strictEqual(await pairStatus(lost, 'dup-keep'), unconfirmed(lost));
  });

  const ACCEPT = '/app/curation/api/entity/accept-batch';
  const KEEP = '/app/curation/api/entity/dismiss-batch';
  const BUSY = { results: [{ status: 'error', error: 'busy' }], accepted: 0, failed: 1 };
  const ACCEPTED = { results: [{ status: 'accepted' }], accepted: 1, failed: 0 };
  const dupPanel = (p) => p.byId('journal-dups-panel');
  const dupStatus = (p) => dupPanel(p).querySelector('[data-tidy-state="dup-status"]')?.textContent || '';
  const dupChecked = (p) => dupPanel(p).querySelectorAll('.journal-dup-row input').map((box) => box.checked);
  const tickDup = (p, index, value = true) => {
    const box = dupPanel(p).querySelectorAll('.journal-dup-row input')[index];
    box.checked = value;
    p.doc.dispatch(box, { type: 'change' });
  };
  const acceptCalls = (p) => p.calls.filter((call) => call.url === ACCEPT);
  const historyCalls = (p) => p.calls.filter((call) => /\/history$/.test(call.url));
  const startDupMerge = async (p, indices = [0]) => {
    indices.forEach((index) => tickDup(p, index, true));
    dupPanel(p).querySelector('[data-action="dup-merge"]').click();
    await settle();
    dupPanel(p).querySelector('[data-action="dup-merge-confirm"]').click();
    await settle();
  };
  const waitDupUnconfirmed = async (p) => {
    for (let i = 0; i < 12 && !dupStatus(p).includes(unconfirmed(p)); i += 1) await pass(p, 60000);
    assert.ok(dupStatus(p).includes(unconfirmed(p)), `expected unconfirmed, got: ${dupStatus(p)}`);
  };
  const heldMerge = async (pairs, indices = [0], late = true) => {
    const p = await open('/app/entities/?folder=duplicates', withPairs(...pairs));
    p.holds.push((call) => call.url === ACCEPT);
    await startDupMerge(p, indices);
    const write = acceptCalls(p).at(-1);
    if (late) await waitDupUnconfirmed(p);
    return { p, write };
  };
  const commitPair = (j, n) => {
    const [source, target] = [`s${n}`, `t${n}`];
    j.commits.push(`pair ${source}`);
    j.pairs = j.pairs.filter((one) => one.pair[0] !== source);
    j.entities.delete(source);
    j.history.set(target, [
      { kind: 'merge', operation: { merge_id: `em_late_${n}`, source_id: source, target_id: target }, merge_state: 'open', ts: '2026-11-12T10:00:00Z' },
      ...(j.history.get(target) || []),
    ]);
  };

  await test('delayed HTTP 200 merge item error reports failure, keeps selection, and retry succeeds', async () => {
    const { p, write } = await heldMerge([pair(1)]);
    p.holds.length = 0;
    write.answer(BUSY);
    await settle();
    assert.strictEqual(dupStatus(p), say(p, 'window.explanation.couldn.t.merge.it.it.s'));
    assert.deepStrictEqual(dupChecked(p), [true]);
    assert.strictEqual(p.j.commits.length, 0);
    dupPanel(p).querySelector('[data-action="dup-merge"]').click();
    await settle();
    dupPanel(p).querySelector('[data-action="dup-merge-confirm"]').click();
    for (let i = 0; i < 4; i += 1) await pass(p, 200);
    assert.strictEqual(asking(p), false);
    assert.strictEqual(acceptCalls(p).length, 2);
    assert.strictEqual(dupStatus(p), say(p, 'merge.merge.done', 1));
    assert.deepStrictEqual(dupChecked(p), []);
    assert.deepStrictEqual(p.j.commits, ['pair s1']);
  });

  await test('delayed HTTP 200 merge item error after a real commit checks history and reports merged', async () => {
    const { p, write } = await heldMerge([pair(1), pair(2)]);
    commitPair(p.j, 1);
    const histBefore = historyCalls(p).length;
    p.holds.length = 0;
    write.answer(BUSY);
    await settle();
    assert.ok(historyCalls(p).length > histBefore);
    assert.strictEqual(dupStatus(p), say(p, 'merge.merge.done', 1));
    assert.deepStrictEqual(dupChecked(p), [false]);
  });

  await test('immediate and late already_accepted, unexpected HTTP 200 bodies, and unavailable history resolve consistently', async () => {
    for (const late of [false, true]) {
      // already_accepted needs no history check.
      {
        const { p, write } = await heldMerge([pair(1)], [0], late);
        commitPair(p.j, 1);
        const histBefore = historyCalls(p).length;
        p.holds.length = 0;
        write.answer({ results: [{ status: 'already_accepted' }], accepted: 1, failed: 0 });
        await settle();
        assert.strictEqual(historyCalls(p).length, histBefore);
        assert.strictEqual(dupStatus(p), say(p, 'merge.merge.done', 1));
        assert.deepStrictEqual(dupChecked(p), []);
      }
      // null / empty-results bodies check history and fail when unmerged.
      for (const body of [null, { results: [] }]) {
        const { p, write } = await heldMerge([pair(1)], [0], late);
        const histBefore = historyCalls(p).length;
        p.holds.length = 0;
        write.answer(body);
        await settle();
        assert.ok(historyCalls(p).length > histBefore);
        assert.strictEqual(dupStatus(p), say(p, 'window.explanation.couldn.t.merge.it.it.s'));
        assert.deepStrictEqual(dupChecked(p), [true]);
      }
      // Unavailable history stays unconfirmed without clearing selection or triggering extra late retries.
      {
        const { p, write } = await heldMerge([pair(1)], [0], late);
        p.j.get[`${ONE}/s1/history`] = refusal(500, 'entity_operation_failed');
        const tidyBefore = p.reads(`${API}/journal/tidy-up`).length;
        p.holds.length = 0;
        write.answer(BUSY);
        await settle();
        assert.strictEqual(dupStatus(p), unconfirmed(p));
        assert.deepStrictEqual(dupChecked(p), [true]);
        if (late) assert.strictEqual(p.reads(`${API}/journal/tidy-up`).length, tidyBefore);
      }
    }
  });

  await test('late merge answers preserve newer selections and handle open merge-confirm dialogs', async () => {
    for (const outcome of ['merged', 'failed', 'unconfirmed']) {
      const { p, write } = await heldMerge([pair(1), pair(2)]);
      tickDup(p, 1, true);
      if (outcome === 'merged') commitPair(p.j, 1);
      if (outcome === 'unconfirmed') p.j.get[`${ONE}/s1/history`] = refusal(500, 'entity_operation_failed');
      p.holds.length = 0;
      write.answer(outcome === 'merged' ? ACCEPTED : BUSY);
      await settle();
      assert.strictEqual(
        dupStatus(p),
        outcome === 'merged' ? say(p, 'merge.merge.done', 1) : outcome === 'failed' ? say(p, 'window.explanation.couldn.t.merge.it.it.s') : unconfirmed(p),
      );
      assert.deepStrictEqual(dupChecked(p), outcome === 'merged' ? [true] : [true, true]);
    }
    for (const overlaps of [true, false]) {
      const { p, write } = await heldMerge([pair(1), pair(2)]);
      if (!overlaps) { tickDup(p, 0, false); tickDup(p, 1, true); }
      dupPanel(p).querySelector('[data-action="dup-merge"]').click();
      await settle();
      assert.ok(dupPanel(p).querySelector('[data-tidy-state="merge-confirm"]'));
      commitPair(p.j, 1);
      p.holds.length = 0;
      write.answer(ACCEPTED);
      await settle();
      assert.strictEqual(Boolean(dupPanel(p).querySelector('[data-tidy-state="merge-confirm"]')), !overlaps);
      assert.strictEqual(dupStatus(p), say(p, 'merge.merge.done', 1));
    }
  });

  await test('late merge overlaps in-flight finishDuplicateReport and handles failed rereads and askAfterRest', async () => {
    // 1. Late answer during in-flight initial finishDuplicateReport forces a fresh reread and supersedes stale status.
    for (const body of [ACCEPTED, BUSY]) {
      const p = await open('/app/entities/?folder=duplicates', withPairs(pair(1)));
      p.holds.push((call) => call.url === ACCEPT || call.url.includes('/tidy-up'));
      await startDupMerge(p, [0]);
      const write = acceptCalls(p).at(-1);
      for (let i = 0; i < 12 && !p.reads(`${API}/journal/tidy-up`).some((c) => !c.settled); i += 1) await pass(p, 60000);
      const initialRead = p.reads(`${API}/journal/tidy-up`).find((c) => !c.settled);
      const isMerged = body === ACCEPTED;
      if (isMerged) commitPair(p.j, 1);
      write.answer(body);
      await settle();
      const forcedRead = p.reads(`${API}/journal/tidy-up`).filter((c) => !c.settled && c !== initialRead).at(-1);
      assert.ok(forcedRead);
      forcedRead.answer(p.j.answers(forcedRead.url, { method: 'GET' }));
      await settle();
      initialRead.answer({ id_shaped: { count: 0, members: [], items: [] }, duplicates: { count: 1, members: [pair(1)], items: [pair(1)] }, damage: { count: 0, paths: [] } });
      await settle();
      assert.strictEqual(dupStatus(p), isMerged ? say(p, 'merge.merge.done', 1) : say(p, 'window.explanation.couldn.t.merge.it.it.s'));
      assert.deepStrictEqual(dupChecked(p), isMerged ? [] : [true]);
    }

    // 2. Failed again:true reread clears pendingReport on 1-pair and updates it on 2-pair for Try again.
    for (const [pairs, indices, expectsRetry] of [[[pair(1)], [0], false], [[pair(1), pair(2)], [0, 1], true]]) {
      const { p, write } = await heldMerge(pairs, indices, false);
      p.j.get[`${API}/journal/tidy-up`] = refusal(500, 'entity_operation_failed');
      for (let i = 0; i < 12 && !dupPanel(p).querySelector('[data-tidy-state="load-error"]'); i += 1) await pass(p, 60000);
      p.holds.length = 0;
      write.answer(BUSY);
      for (let i = 0; i < 6; i += 1) await pass(p, 1000);
      const retryBtn = dupPanel(p).querySelector('[data-tidy-state="load-error"] button');
      assert.strictEqual(Boolean(retryBtn), expectsRetry);
      if (!expectsRetry) {
        assert.strictEqual(dupStatus(p), say(p, 'window.explanation.couldn.t.merge.it.it.s'));
        assert.deepStrictEqual(dupChecked(p), [true]);
      } else {
        p.j.get = {};
        retryBtn.click();
        await settle();
        assert.strictEqual(dupStatus(p), say(p, 'window.explanation.couldn.t.merge.them.they.re'));
        assert.deepStrictEqual(dupChecked(p), [true, true]);
      }
    }

    // 2b. Clicking Try again while an again:true reread is in flight replays the updated late report, not frozen unconfirmed.
    {
      const { p, write } = await heldMerge([pair(1)], [0], false);
      p.j.get[`${API}/journal/tidy-up`] = refusal(500, 'entity_operation_failed');
      for (let i = 0; i < 12 && !dupPanel(p).querySelector('[data-tidy-state="load-error"]'); i += 1) await pass(p, 60000);
      p.j.get = {};
      p.holds.push((call) => call.url.includes('/tidy-up'));
      write.answer(BUSY);
      await settle();
      const heldAgainRead = p.reads(`${API}/journal/tidy-up`).filter((c) => !c.settled).at(-1);
      assert.ok(heldAgainRead);
      const retryBtn = dupPanel(p).querySelector('[data-tidy-state="load-error"] button');
      assert.ok(retryBtn);
      p.holds.length = 0;
      retryBtn.click();
      await settle();
      heldAgainRead.answer(p.j.answers(heldAgainRead.url, { method: 'GET' }));
      await settle();
      assert.strictEqual(dupStatus(p), say(p, 'window.explanation.couldn.t.merge.it.it.s'));
      assert.deepStrictEqual(dupChecked(p), [true]);
    }

    // 3. Synchronous askAfterRest entityDoubtRead settles while told === false with zero redundant history checks and one finishDuplicateReport.
    {
      const { p } = await heldMerge([pair(1)], [0], false);
      p.link(false);
      commitPair(p.j, 1);
      const tidyBefore = p.reads(`${API}/journal/tidy-up`).length;
      const histBefore = historyCalls(p).length;
      for (let i = 0; i < 6; i += 1) await pass(p, 60000);
      assert.strictEqual(dupStatus(p), say(p, 'merge.merge.done', 1));
      assert.strictEqual(p.reads(`${API}/journal/tidy-up`).length - tidyBefore, 1);
      assert.strictEqual(historyCalls(p).length - histBefore, 2);
    }

    // 4. Async late item error overlapping suspended askAfterRest settles (or stays unconfirmed on history error) after told flips true.
    for (const histFails of [false, true]) {
      const { p, write } = await heldMerge([pair(1)], [0], false);
      p.link(false);
      p.holds.push((call) => /\/history$/.test(call.url));
      for (let i = 0; i < 8 && !historyCalls(p).some((c) => !c.settled); i += 1) await pass(p, 60000);
      const askHist = historyCalls(p).filter((c) => !c.settled);
      assert.ok(askHist.length > 0 && !dupStatus(p).includes(unconfirmed(p)));
      write.answer(BUSY);
      await settle();
      const lateHist = historyCalls(p).filter((c) => !c.settled && !askHist.includes(c));
      assert.ok(lateHist.length > 0);
      p.holds.length = 0;
      p.link(true);
      askHist.forEach((c) => c.answer(p.j.answers(c.url, { method: 'GET' })));
      for (let i = 0; i < 3; i += 1) await pass(p, 200);
      assert.strictEqual(dupStatus(p), unconfirmed(p));
      const tidyAfterAsk = p.reads(`${API}/journal/tidy-up`).length;
      lateHist.forEach((c) => (histFails
        ? c.answer({ error: 'Entity request refused', reason_code: 'entity_operation_failed' }, 500)
        : c.answer(p.j.answers(c.url, { method: 'GET' }))));
      await settle();
      assert.strictEqual(dupStatus(p), histFails ? unconfirmed(p) : say(p, 'window.explanation.couldn.t.merge.it.it.s'));
      assert.deepStrictEqual(dupChecked(p), [true]);
      if (histFails) assert.strictEqual(p.reads(`${API}/journal/tidy-up`).length, tidyAfterAsk);
    }
  });

  await test('stale views and newer duplicate runs are not overwritten by older late answers', async () => {
    // 1. Disposed view while late merge awaits history check or finishDuplicateReport reread.
    {
      const { p, write } = await heldMerge([pair(1)]);
      p.holds.push((call) => /\/history$/.test(call.url));
      const tidyBefore = p.reads(`${API}/journal/tidy-up`).length;
      write.answer(BUSY);
      await settle();
      const held = historyCalls(p).filter((c) => !c.settled);
      p.leave();
      await settle();
      p.holds.length = 0;
      held.forEach((c) => c.answer(p.j.answers(c.url, { method: 'GET' })));
      await settle();
      assert.strictEqual(p.reads(`${API}/journal/tidy-up`).length, tidyBefore);
    }
    {
      const { p, write } = await heldMerge([pair(1)]);
      p.holds.push((call) => call.url.includes('/tidy-up'));
      write.answer(BUSY);
      await settle();
      const heldTidy = p.reads(`${API}/journal/tidy-up`).filter((c) => !c.settled).at(-1);
      const detached = dupPanel(p);
      const statusBefore = dupStatus(p);
      const summaryBefore = p.reads(`${API}/journal/summary`).length;
      p.leave();
      await settle();
      p.holds.length = 0;
      heldTidy.answer(p.j.answers(heldTidy.url, { method: 'GET' }));
      await settle();
      assert.strictEqual(detached.querySelector('[data-tidy-state="dup-status"]')?.textContent, statusBefore);
      assert.strictEqual(p.reads(`${API}/journal/summary`).length, summaryBefore);
    }

    // 2. Newer duplicate runs: older late merge (settled or failed) never overwrites Run 2's distinct status.
    {
      // Run 1 merge (held) -> Run 2 keep-separate (merge.keep.done) -> Run 1 settles merged quietly without clobbering keep.done.
      const { p, write } = await heldMerge([pair(1), pair(2)]);
      tickDup(p, 0, false);
      p.holds.length = 0;
      tickDup(p, 1, true);
      dupPanel(p).querySelector('[data-action="dup-keep"]').click();
      for (let i = 0; i < 4; i += 1) await pass(p, 200);
      assert.strictEqual(dupStatus(p), say(p, 'merge.keep.done', 1));
      tickDup(p, 0, true);
      commitPair(p.j, 1);
      const tidyBefore = p.reads(`${API}/journal/tidy-up`).length;
      write.answer(ACCEPTED);
      await settle();
      assert.strictEqual(dupStatus(p), say(p, 'merge.keep.done', 1));
      assert.deepStrictEqual(dupChecked(p), []);
      assert.ok(p.reads(`${API}/journal/tidy-up`).length > tidyBefore);
    }
    {
      // Run 1 merge (held) -> Run 2 merge (merge.merge.done) -> Run 1 late error leaves Run 2's status intact and pair 1 ticked.
      const { p, write } = await heldMerge([pair(1), pair(2)]);
      tickDup(p, 0, false);
      p.holds.length = 0;
      await startDupMerge(p, [1]);
      for (let i = 0; i < 4; i += 1) await pass(p, 200);
      assert.strictEqual(dupStatus(p), say(p, 'merge.merge.done', 1));
      tickDup(p, 0, true);
      write.answer(BUSY);
      await settle();
      assert.strictEqual(dupStatus(p), say(p, 'merge.merge.done', 1));
      assert.deepStrictEqual(dupChecked(p), [true]);
    }

    // 3. Newer keep-separate run: older late keep-separate error does not clobber Run 2's status.
    {
      const p = await open('/app/entities/?folder=duplicates', withPairs(pair(1), pair(2)));
      p.holds.push((call) => call.url === KEEP);
      tickDup(p, 0, true);
      dupPanel(p).querySelector('[data-action="dup-keep"]').click();
      await settle();
      const oldKeep = p.calls.filter((call) => call.url === KEEP).at(-1);
      await waitDupUnconfirmed(p);
      tickDup(p, 0, false);
      p.holds.length = 0;
      tickDup(p, 1, true);
      dupPanel(p).querySelector('[data-action="dup-keep"]').click();
      for (let i = 0; i < 4; i += 1) await pass(p, 200);
      assert.strictEqual(dupStatus(p), say(p, 'merge.keep.done', 1));
      tickDup(p, 0, true);
      oldKeep.answer({ results: [{ status: 'error', error: 'busy' }] });
      await settle();
      assert.strictEqual(dupStatus(p), say(p, 'merge.keep.done', 1));
      assert.deepStrictEqual(dupChecked(p), [true]);
    }
  });

  // ---- tidy-up: many in one press, a batch at a time

  const sentTo = (p, path) => p.j.sent.filter((line) => line.startsWith(`POST ${path} `)).map((line) => JSON.parse(line.slice(line.indexOf('{'))));
  const BLOCK = `${API}/journal/block`;
  const UNBLOCK = `${API}/journal/unblock`;
  // Names that look like an ID, hidden and put back by operation as the journal does.
  const withIds = (count) => (j) => {
    const left = Array.from({ length: count }, (_, i) => `id${i}`);
    j.hiddenBy = new Map();
    j.reads.unshift([/^\/app\/entities\/api\/journal\/tidy-up$/, () => ({
      id_shaped: { count: left.length, actionable: true, members: [...left], items: left.slice(0, 50).map((id) => ({ id, name: id })) }, duplicates: { count: 0, members: [], items: [] }, damage: { count: 0, paths: [] },
    })]);
    j.writes.unshift([/^POST \/app\/entities\/api\/journal\/block$/, ({ operation, ids }) => {
      ids.forEach((id) => { if (left.includes(id)) left.splice(left.indexOf(id), 1); j.hiddenBy.set(id, operation); });
      return { hidden: ids, already_hidden: [], missing: [], unreadable: [] };
    }], [/^POST \/app\/entities\/api\/journal\/unblock$/, ({ operation, limit }) => {
      const mine = [...j.hiddenBy].filter(([, by]) => by === operation).map(([id]) => id);
      const back = mine.slice(0, limit);
      back.forEach((id) => { j.hiddenBy.delete(id); left.push(id); });
      return { restored: back.map((id) => ({ id })), failed: [], skipped: [], remaining: mine.length - back.length };
    }]);
  };
  const toast = (p) => p.byId('journal-tidy-toast');
  const toastDo = (p, action) => toast(p).querySelector(`[data-action="${action}"]`).click();
  const toastText = (p) => toast(p).querySelector('.journal-tidy-toast-text').textContent;
  const TIDY = {
    'hiding many': {
      path: BLOCK, open: () => open('/app/entities/?folder=ids', withIds(60)),
      async press(p) {
        p.byId('journal-ids-panel').querySelector('[data-action="ids-select-all"]').click();
        p.byId('journal-ids-panel').querySelector('[data-action="tidy-hide"]').click();
      },
      says: toastText, stopped: () => 'hiding stopped partway. undo puts back everything it hid.', again: (p) => toastDo(p, 'retry-hide'), partly: (p) => toastText(p).startsWith('hiding stopped'),
      done: (p) => assert.deepStrictEqual([p.j.hiddenBy.size, toastText(p).startsWith('hid 60')], [60, true]), batches: 2,
    },
    'putting many back': {
      path: UNBLOCK,
      async open() {
        const p = await open('/app/entities/?folder=ids', withIds(60));
        await TIDY['hiding many'].press(p);
        for (let i = 0; i < 3; i += 1) await pass(p, 200);
        return p;
      },
      press: async (p) => toastDo(p, 'undo'),
      says: toastText, stopped: unconfirmed, again: (p) => toastDo(p, 'retry-undo'), partly: (p) => toastText(p).startsWith('undo stopped after putting back 50 of 60'),
      done: (p) => assert.deepStrictEqual([p.j.hiddenBy.size, toastText(p)], [0, 'put back 60 entities.']), batches: 2,
    },
    'keeping many separate': {
      path: KEEP, open: () => open('/app/entities/?folder=duplicates', withPairs(...Array.from({ length: 60 }, (_, i) => pair(i + 1)))),
      async press(p) {
        p.byId('journal-dups-panel').querySelectorAll('.journal-dup-row input').forEach((box) => { box.checked = true; p.doc.dispatch(box, { type: 'change' }); });
        p.byId('journal-dups-panel').querySelector('[data-action="dup-keep"]').click();
      },
      says: (p) => p.byId('journal-dups-panel').textContent, stopped: unconfirmed, again(p) { return this.press(p); }, partly: (p) => /kept 50 of 60/.test(p.byId('journal-dups-panel').textContent) && p.byId('journal-dups-panel').textContent.includes(notSent(p)),
      done: (p) => assert.deepStrictEqual([p.j.pairs.length, p.byId('journal-dups-panel').textContent.includes(unconfirmed(p))], [0, false]), batches: 2,
    },
  };
  for (const [name, tidy] of Object.entries(TIDY)) {
    for (const [how, next] of Object.entries({ 'made, and the answer lost': { reply: noAnswer }, 'not made, and no answer': { commit: false, reply: noAnswer }, 'a 500': { commit: false, reply: refusal(500, 'entity_operation_failed') } })) {
      await test(`${name}, ${how}: sent once, not told as failed, and the owner can go on with it`, async () => {
        const p = await tidy.open();
        const sent = () => sentTo(p, tidy.path);
        p.j.next = next;
        await tidy.press(p);
        for (let i = 0; i < 6; i += 1) await pass(p, 2000);
        assert.strictEqual(sent().length, 1);
        assert.ok(tidy.says(p).includes(tidy.stopped(p)), tidy.says(p));
        assert.ok(!/still under hidden|still listed/.test(tidy.says(p)), tidy.says(p));
        p.j.next = null;
        await tidy.again(p);
        for (let i = 0; i < 4; i += 1) await pass(p, 200);
        assert.ok(!asking(p));
        tidy.done(p);
        assert.strictEqual(new Set(sent().map((body) => body.operation)).size, 1, 'one operation');
      });
    }

    await test(`${name}, a lock while the first batch is out: nothing more goes, behind it or after it`, async () => {
      const p = await tidy.open();
      const call = await pressed(p, () => tidy.press(p));
      p.lock();
      call.answer(p.j.answers(call.url, { method: call.method, body: JSON.stringify(call.body) }));
      const known = p.writes().length;
      for (let i = 0; i < 6; i += 1) await pass(p, 1000);
      assert.strictEqual(p.writes().length, known, 'behind the lock');
      p.unlock();
      for (let i = 0; i < 6; i += 1) await pass(p, 1000);
      assert.strictEqual(p.writes().length, known, 'after it');
      assert.ok(tidy.says(p).includes(tidy.stopped(p)), tidy.says(p));
    });

    await test(`${name}, a lock between two batches, over again before the next: it doesn't go`, async () => {
      const p = await tidy.open();
      await tidy.press(p);
      await settle();
      assert.strictEqual(sentTo(p, tidy.path).length, 1);
      p.lock();
      p.unlock();
      for (let i = 0; i < 6; i += 1) await pass(p, 1000);
      assert.strictEqual(sentTo(p, tidy.path).length, 1);
      assert.ok(tidy.partly(p), tidy.says(p));
    });

    await test(`${name}, answered after nobody could tell: counted, and nothing more goes by itself`, async () => {
      const p = await tidy.open();
      const call = await pressed(p, () => tidy.press(p));
      for (let i = 0; i < 12 && !tidy.says(p).includes(tidy.stopped(p)); i += 1) await pass(p, 60000);
      assert.ok(tidy.says(p).includes(tidy.stopped(p)), tidy.says(p));
      const known = p.writes().length;
      await answered(p, call);
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
      assert.strictEqual(p.writes().length, known);
      assert.ok(name === 'hiding many' || !tidy.says(p).includes(unconfirmed(p)), tidy.says(p));
    });
  }

  await test('putting 170 back, the first answer lost: all of them are counted, once none is left', async () => {
    const p = await open('/app/entities/?folder=ids', withIds(170));
    await TIDY['hiding many'].press(p);
    for (let i = 0; i < 8; i += 1) await pass(p, 200);
    p.j.next = { reply: noAnswer };
    toastDo(p, 'undo');
    await settle();
    p.j.next = null;
    for (let i = 0; i < 4; i += 1) await pass(p, 1000);
    assert.deepStrictEqual([p.j.hiddenBy.size, toastText(p)], [120, unconfirmed(p)]);
    toastDo(p, 'retry-undo');
    for (let i = 0; i < 8; i += 1) await pass(p, 200);
    assert.deepStrictEqual([p.j.hiddenBy.size, toastText(p)], [0, 'put back 170 entities.']);
  });

  await test('putting 170 back, one answer lost for good and the next one late: that one doesn\'t settle the first', async () => {
    const p = await open('/app/entities/?folder=ids', withIds(170));
    await TIDY['hiding many'].press(p);
    for (let i = 0; i < 8; i += 1) await pass(p, 200);
    p.j.next = { reply: noAnswer };
    toastDo(p, 'undo');
    await settle();
    p.j.next = null;
    for (let i = 0; i < 4; i += 1) await pass(p, 1000);
    const call = await pressed(p, () => toastDo(p, 'retry-undo'));
    for (let i = 0; i < 12 && toast(p).dataset.tidyState !== 'undo-stopped'; i += 1) await pass(p, 60000);
    await answered(p, call);
    assert.deepStrictEqual([p.j.hiddenBy.size, toastText(p)], [70, unconfirmed(p)]);
    toastDo(p, 'retry-undo');
    for (let i = 0; i < 8; i += 1) await pass(p, 200);
    assert.deepStrictEqual([p.j.hiddenBy.size, toastText(p)], [0, 'put back 170 entities.']);
  });

  for (const [how, no] of Object.entries({ 'the link was lost': null, 'the journal refused it': refusal(409, 'principal_entity_protected') })) {
    await test(`hiding a few, and ${how}: they stay picked, and "try again" hides them`, async () => {
      const p = await open('/app/entities/?folder=ids', withIds(10));
      if (no) p.j.next = { commit: false, reply: no };
      else p.link(false);
      await TIDY['hiding many'].press(p);
      for (let i = 0; i < 6; i += 1) await pass(p, 1000);
      p.j.next = null;
      if (!no) p.link(true);
      for (let i = 0; i < 6; i += 1) await pass(p, 1000);
      assert.deepStrictEqual([toastText(p), p.j.hiddenBy.size], ['couldn\'t hide them.', 0]);
      toastDo(p, 'retry-new');
      for (let i = 0; i < 6; i += 1) await pass(p, 200);
      assert.deepStrictEqual([p.j.hiddenBy.size, toastText(p).startsWith('hid 10')], [10, true]);
    });
  }

  const ticked = (p) => p.byId('journal-dups-panel').querySelectorAll('.journal-dup-row input').filter((box) => box.checked).length;
  await test('keeping many separate, and only the first batch went: the pairs that didn\'t go stay picked, and those only', async () => {
    const p = await TIDY['keeping many separate'].open();
    await TIDY['keeping many separate'].press(p);
    await settle();
    p.lock();
    p.unlock();
    for (let i = 0; i < 6; i += 1) await pass(p, 1000);
    assert.deepStrictEqual([p.j.pairs.length, ticked(p)], [10, 10]);
    p.byId('journal-dups-panel').querySelector('[data-action="dup-keep"]').click();
    for (let i = 0; i < 6; i += 1) await pass(p, 1000);
    assert.deepStrictEqual([p.j.pairs.length, sentTo(p, KEEP).map((body) => body.items.length)], [0, [50, 10]]);
  });

  await test('merging pairs, and one doesn\'t go: it stays picked, and only that one', async () => {
    const p = await open('/app/entities/?folder=duplicates', withPairs(pair(1), pair(2)));
    p.j.writes.unshift([/^POST \/app\/curation\/api\/entity\/accept-batch$/, (body) => {
      p.j.writes.shift();
      const commit = p.j.writes.find(([address]) => address.test('POST /app/curation/api/entity/accept-batch'))[1];
      p.link(false);
      return commit(body);
    }]);
    await pairStatus(p, 'dup-merge');
    p.link(true);
    for (let i = 0; i < 6; i += 1) await pass(p, 1000);
    assert.deepStrictEqual([p.j.commits, p.j.pairs.length, ticked(p)], [['pair s1'], 1, 1]);
  });

  await test('hiding a few that the journal says it can\'t, or that never left the page: told as not hidden', async () => {
    for (const no of [refusal(409, 'principal_entity_protected'), refusal(409, 'entity_record_damaged')]) {
      const p = await open('/app/entities/?folder=ids', withIds(2));
      p.j.next = { commit: false, reply: no };
      await TIDY['hiding many'].press(p);
      await settle();
      assert.ok(toastText(p).startsWith('couldn\'t hide them'), toastText(p));
    }
    const p = await open('/app/entities/?folder=ids', withIds(2));
    p.link(false);
    await TIDY['hiding many'].press(p);
    await settle();
    assert.deepStrictEqual([p.j.sent.length, toastText(p)], [0, 'couldn\'t hide them.']);
  });

  await test('connections stay when more of them can\'t be read, and are read again on return', async () => {
    const people = Array.from({ length: 30 }, (_, n) => ({ entity_id: `n${n}`, name: `Neighbor ${n}`, evidence_class: 'semantic', score: 1, last_seen: '20261101', evidence: [] }));
    const p = await open('/app/entities/#p1', (j) => {
      j.reads.push([/^\/app\/entities\/api\/network$/, (query) => ({ resolved: 'p1', reference_day: '20261101', total_neighbors: 30, neighbors: people.slice(0, Number(query.get('limit'))) })]);
      j.reads.push([/^\/app\/entities\/api\/history$/, () => ({ evidence: [], total: 0 })]);
    });
    const rows = () => p.byId('journal-detail-connections').querySelectorAll('.entity-conn-row').length;
    p.byId('journal-tab-connections').click();
    await settle();
    const few = rows();
    assert.ok(few > 0 && few < 30);
    p.j.get[`${API}/network`] = noAnswer;
    const more = () => p.byId('journal-detail-connections').querySelector('.entity-conn-more-btn');
    more().click();
    for (let i = 0; i < 8; i += 1) await pass(p, 1000);
    assert.deepStrictEqual([rows(), more().disabled], [few, false]);
    p.link(false);
    p.j.get = {};
    p.link(true);
    for (let i = 0; i < 3; i += 1) await pass(p, 1000);
    assert.strictEqual(rows(), 30);
  });

  await test('connections whose answer is cut short are not told as none', async () => {
    const p = await open('/app/entities/#p1', (j) => { j.get[`${API}/network`] = cutBody; });
    p.byId('journal-tab-connections').click();
    for (let i = 0; i < 8; i += 1) await pass(p, 1000);
    const text = () => p.byId('journal-detail-connections').textContent;
    assert.ok(!text().includes(copy.ENT_CONN_EMPTY) && text().includes(copy.ENT_CONN_LOAD_FAILED), text());
  });

  // ---- nobody hidden has connections to show

  // Whoever is on the page knows the people named in `j.knows`.
  const knowing = (hidden, facets) => (j) => {
    Object.assign(j.entities.get('p1'), { blocked: hidden }, facets && { facets });
    j.knows = ['Ada'];
    j.reads.push([/^\/app\/entities\/api\/network$/, () => ({
      resolved: 'p1', reference_day: '20261101', total_neighbors: j.knows.length,
      neighbors: j.knows.map((name) => ({ entity_id: name, name, evidence_class: 'semantic', score: 1, last_seen: '20261101', evidence: [] })),
    })]);
    j.reads.push([/^\/app\/entities\/api\/history$/, () => ({ evidence: [], total: 0 })]);
  };
  const networkReads = (p) => p.reads(`${API}/network`).length;
  const openTab = (p) => p.byId('journal-detail-tabs').querySelectorAll('[data-entity-tab]').find((tab) => tab.getAttribute('aria-selected') === 'true').dataset.entityTab;
  const connectionsText = (p) => p.byId('journal-detail-connections').textContent;

  await test('a hidden entity\'s page has no connections tab, and an address that names it opens on notes', async () => {
    const shown = await open('/app/entities/?tab=connections#p1', knowing(false));
    assert.deepStrictEqual([shown.byId('journal-tab-connections').hidden, openTab(shown)], [false, 'connections']);
    const hidden = await open('/app/entities/?tab=connections#p1', knowing(true));
    assert.deepStrictEqual([hidden.byId('journal-tab-connections').hidden, openTab(hidden)], [true, 'moments']);
    assert.ok(!hidden.visible('journal-panel-connections'));
    assert.strictEqual(networkReads(hidden), 0);
  });

  await test('a page open on connections moves off them once its entity is hidden', async () => {
    const p = await open('/app/entities/?tab=connections#p1', knowing(false));
    assert.ok(connectionsText(p).includes('Ada'));
    const reads = networkReads(p);
    await linkBack(p, () => { p.j.entities.get('p1').blocked = true; });
    assert.deepStrictEqual([p.byId('journal-tab-connections').hidden, openTab(p)], [true, 'moments']);
    assert.ok(!p.visible('journal-panel-connections') && !connectionsText(p).includes('Ada'));
    assert.strictEqual(networkReads(p), reads, 'and asks for none');
  });

  await test('unhiding brings the connections tab back, read again', async () => {
    const ways = {
      'on this page': async (p) => { p.byId('journal-hero-unhide-btn').click(); await settle(); },
      elsewhere: (p) => linkBack(p, () => { p.j.entities.get('p1').blocked = false; }),
    };
    for (const [where, unhide] of Object.entries(ways)) {
      const p = await open('/app/entities/#p1', knowing(false));
      p.byId('journal-tab-connections').click();
      await settle();
      assert.ok(connectionsText(p).includes('Ada'), where);
      await linkBack(p, () => { p.j.entities.get('p1').blocked = true; });
      assert.ok(p.byId('journal-tab-connections').hidden, where);
      p.j.knows = ['Bea'];
      await unhide(p);
      assert.ok(!p.byId('journal-tab-connections').hidden, where);
      p.byId('journal-tab-connections').click();
      assert.ok(!connectionsText(p).includes('Ada'), `${where}: not even while they are read`);
      await settle();
      assert.ok(connectionsText(p).includes('Bea') && !connectionsText(p).includes('Ada'), where);
    }
  });

  await test('a facet\'s page leaves the connections of a hidden entity out, in the facet or not', async () => {
    for (const [where, facets] of [['in it', undefined], ['outside it', []]]) {
      const p = await open('/app/entities/?facet=work#p1', knowing(true, facets));
      const section = p.byId('detail-connections').closest('.entity-detail-section');
      assert.ok(section.hidden, where);
      assert.strictEqual(networkReads(p), 0, where);
      await linkBack(p, () => { p.j.entities.get('p1').blocked = false; });
      assert.ok(!section.hidden && section.textContent.includes('Ada'), where);
      await linkBack(p, () => { p.j.entities.get('p1').blocked = true; });
      assert.ok(section.hidden && !section.textContent.includes('Ada'), where);
    }
  });

  await test('merging several pairs stops at the first without an answer', async () => {
    const p = await open('/app/entities/?folder=duplicates', withPairs(pair(1), pair(2), pair(3)));
    p.byId('journal-dups-panel').querySelectorAll('.journal-dup-row input').forEach((box) => {
      box.checked = true;
      p.doc.dispatch(box, { type: 'change' });
    });
    p.byId('journal-dups-panel').querySelector('[data-action="dup-merge"]').click();
    await settle();
    p.j.next = { commit: false, reply: noAnswer };
    p.byId('journal-dups-panel').querySelector('[data-action="dup-merge-confirm"]').click();
    for (let i = 0; i < 8; i += 1) await pass(p, 1000);
    assert.strictEqual(p.j.sent.length, 1);
  });

  await test('a page of duplicates that can\'t be read says so, never that there are none', async () => {
    const p = await open('/app/entities/?folder=duplicates', (j) => { j.pairs = Array.from({ length: 60 }, (_, n) => pair(n)); });
    p.j.get[`${API}/journal/tidy-up`] = refusal(500, 'entity_operation_failed');
    const panel = p.byId('journal-dups-panel');
    panel.querySelectorAll('.journal-tidy-pager button')[1].click();
    await settle();
    const error = panel.querySelector('[data-tidy-state="load-error"]');
    assert.ok(error);
    p.j.get = {};
    error.querySelector('button').click();
    await settle();
    assert.ok(!panel.querySelector('[data-tidy-state="load-error"]') && panel.querySelector('.journal-dup-row'));
  });

  // ---- what a change's reading again leaves alone

  await test('a change reads the page again under what is being typed, the open tab and the chosen notes', async () => {
    const p = await open('/app/entities/#p1', (j) => {
      withNote(j);
      j.entities.get('p1').facets.push(j.facetOf('home'));
      j.notes.push({ id: 2, entity: 'p1', facet: 'home', content: 'bakes' });
    });
    facetDo(p, 'context');
    ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p)).value = 'half a thought';
    p.byId('journal-detail-edit-name').value = 'Half a name';
    p.byId('journal-notes-filters').querySelectorAll('.notes-filter-pill').at(-1).click();
    await settle();
    p.byId('journal-add-note-btn').click();
    p.byId('journal-notes-composer').querySelector('textarea').value = 'half a note';
    p.byId('journal-tab-facets').click();
    const typing = ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p));
    let caret = null;
    Object.assign(typing, { selectionStart: 4, selectionEnd: 6, setSelectionRange: (...at) => { caret = at; } });
    typing.focus();
    facetsBox(p).querySelectorAll('[data-facet-action="keep-out"]')[1].click();
    await settle();
    assert.ok(p.doc.activeElement === ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p)), 'the field still has focus');
    assert.deepStrictEqual(caret, [4, 6]);
    assert.deepStrictEqual(p.j.commits, ['detach p1 home']);
    assert.strictEqual(ONLY(p, '.facet-kept-out-chip', facetsBox(p)).dataset.facetName, 'home');
    assert.strictEqual(ONLY(p, '.facet-rel-inline-edit textarea', facetsBox(p)).value, 'half a thought');
    assert.strictEqual(p.byId('journal-detail-edit-name').value, 'Half a name');
    assert.strictEqual(p.byId('journal-notes-composer').querySelector('textarea').value, 'half a note');
    assert.ok(p.visible('journal-panel-facets'));
  });

  await test('a change whose reading again is lost is still made: the page stays, and is read when the journal is back', async () => {
    const p = await open('/app/entities/#p1', withNote);
    p.j.get[`${ONE}/p1`] = noAnswer;
    noteDo(p, 'hide');
    await settle();
    await linkBack(p, () => {
      assert.deepStrictEqual(p.j.commits, ['hide work 1']);
      assert.ok(!p.notices.some((notice) => notice.title === unconfirmed(p)));
      assert.ok(p.visible('journal-entity-detail-view') && p.byId('journal-detail-name').textContent === 'Person p1');
    });
    assert.ok(!noteRow(p));
  });

  await test('a facet\'s lists stay when reading them again is lost, and are read when the journal is back', async () => {
    const p = await open('/app/entities/?facet=work');
    const rows = () => p.byId('all-entities-tbody').querySelectorAll('tr').length;
    p.j.get[`${API}/work`] = noAnswer;
    p.byId('all-entities-tbody').querySelector('.star-button').click();
    await settle();
    await linkBack(p, () => {
      assert.deepStrictEqual(p.j.commits, ['attach Ada work']);
      assert.ok(p.visible('entities-list-view'));
      assert.strictEqual(rows(), 1);
      p.j.detected = [];
    });
    assert.ok(!p.byId('all-entities-tbody').querySelector('.star-button'));
  });

  await test('what is typed in a facet stays over a move to an entity and Back, also with a new build out', async () => {
    const p = await open('/app/entities/?facet=work', (j) => { j.detected.push({ name: 'Cy', type: 'Person', count: 1, last_seen: '20261101' }); });
    const rows = () => p.byId('all-entities-tbody').querySelectorAll('.ent-hide-btn').length;
    assert.strictEqual(rows(), 2);
    p.type('entity-search', 'cy');
    await pass(p, 400);
    assert.strictEqual(rows(), 1);
    p.buildChanged = true;
    p.byId('entities-list-view').querySelectorAll('.entity-card')[0].click();
    await settle();
    assert.deepStrictEqual([p.location.hash, p.visible('entity-detail-view')], ['#p1', true]);
    p.window.history.back();
    await settle();
    assert.deepStrictEqual([...p.loads], []);
    assert.deepStrictEqual([p.location.hash, p.visible('entities-list-view')], ['', true]);
    assert.strictEqual(p.byId('entity-search').value, 'cy');
    assert.strictEqual(rows(), 1, 'the rows still fit what is typed');
  });

  await test('an entity whose first read fails offers to read it again', async () => {
    const p = await open('/app/entities/#p1', (j) => { j.get[`${ONE}/p1`] = refusal(500, 'entity_operation_failed'); });
    p.j.get = {};
    p.byId('journal-entity-detail-view').querySelector('.surface-state-retry').click();
    await settle();
    assert.strictEqual(p.byId('journal-detail-name').textContent, 'Person p1');
  });

  // ---- notes and answers that come late, or for something gone

  await test('an entity hidden or shown elsewhere: its notes go, or are there, once the owner is back', async () => {
    const p = await open('/app/entities/#p1', withNote);
    const shown = () => [p.visible('journal-detail-moments-section'), p.visible('journal-detail-moments-hidden-notice'), Boolean(noteRow(p))];
    const reads = () => p.reads(`${ONE}/p1/observations`).length;
    assert.deepStrictEqual(shown(), [true, false, true]);
    const before = reads();
    await linkBack(p, () => { p.j.entities.get('p1').blocked = true; });
    assert.deepStrictEqual([shown(), reads()], [[false, true, false], before]);
    await linkBack(p, () => { p.j.entities.get('p1').blocked = false; });
    assert.deepStrictEqual(shown(), [true, false, true]);
  });

  for (const after of ['discarded', 'the note back']) {
    await test(`a note hidden while its words are being changed, then ${after}: the words show until then, and nothing is asked for later`, async () => {
      const p = await open('/app/entities/#p1', withNote);
      const box = () => p.byId('journal-detail-words');
      noteDo(p, 'edit');
      const field = noteRow(p).querySelector('textarea');
      field.value = 'runs reviews';
      p.doc.dispatch(field, { type: 'input' });
      noteDo(p, 'hide');
      await settle();
      assert.ok(!noteRow(p));
      assert.ok(p.visible('journal-detail-words') && box().textContent.includes('runs reviews'));
      if (after === 'discarded') box().querySelector('button').click();
      else {
        p.notices.at(-1).buttons[0].onClick();
        await settle();
        assert.strictEqual(noteRow(p).querySelector('textarea').value, 'runs reviews');
        noteRow(p).querySelector('.btn-secondary').click();
      }
      assert.ok(!p.visible('journal-detail-words'));
      p.byId('journal-entity-detail-view').querySelector('[data-entities-action="list"]').click();
      await settle();
      assert.deepStrictEqual([asking(p), p.location.hash], [false, '']);
    });
  }

  await test('a note two facets have, saved in the second after it was given up on: told as saved on return', async () => {
    const p = await open('/app/entities/#p1', (j) => {
      j.entities.get('p1').facets = [j.facetOf('work'), j.facetOf('home')];
      j.notes = [{ id: 1, entity: 'p1', facet: 'work', content: 'runs planning' }, { id: 2, entity: 'p1', facet: 'home', content: 'runs planning' }];
      const [, read] = j.reads.find(([address]) => address.test(`${ONE}/p1/observations`));
      // The same words in both are one row, as the journal has it for the whole page.
      j.reads.unshift([/^\/app\/entities\/api\/journal\/entity\/([^/]+)\/observations$/, (id, query) => {
        const page = read(id, query);
        if (query.get('facet') || new Set(page.items.map((one) => one.content)).size !== 1 || page.items.length < 2) return page;
        return { ...page, total: 1, all_count: 1, items: [{ ...page.items[0], copies: page.items }] };
      }]);
    });
    noteDo(p, 'edit');
    noteRow(p).querySelector('textarea').value = 'runs reviews';
    p.holds.push((call) => call.method === 'PATCH' && /\/home\//.test(call.url));
    noteRow(p).querySelector('.btn-primary').click();
    await settle();
    p.holds.length = 0;
    p.writes().at(-1).fail(noAnswer());
    await settle();
    assert.ok(doubted(p));
    await linkBack(p, () => { p.j.notes[1].content = 'runs reviews'; });
    assert.ok(!doubted(p));
    assert.strictEqual(noteRow(p).dataset.foldedCopies, '2');
  });

  await test('the last face turned down after it was given up on: the change is asked about on return', async () => {
    const p = await open('/app/entities/#p1', (j) => {
      withFaces(j);
      j.faces.get('p1').faces = [face(1)];
    });
    p.j.next = { commit: false, reply: noAnswer };
    faceButtons(p, 'reject')[0].click();
    await settle();
    assert.ok(faceLine(p, 'error').textContent.startsWith(unconfirmed(p)));
    const known = p.reads(`${ONE}/p1/faces`).length;
    await linkBack(p, () => {
      p.j.faces.set('p1', { state: 'none', faces: [], default: null, looks: 0, last_action: 'token-1' });
      p.j.entities.get('p1').photo_state = 'none';
    });
    assert.ok(p.reads(`${ONE}/p1/faces`).length > known);
  });

  // The second of two is answered after it was given up on, with the list being read for it.
  for (const [name, start, done] of [
    ['kept out of', async (p) => {
      p.byId('facet-pick-detach').click();
      p.byId('confirmDetachBtn').click();
      await settle();
    }, (p) => p.window.JournalI18n.render('journal.window.entities.facet.detach.set.done', [['total_quantity', p.window.JournalI18n.cardinalQuantity(2)], ['total', '2'], ['facet_name', 'work']])],
    ['moved from', async (p) => {
      p.byId('facet-pick-move').click();
      await moveTo(p, 'home');
    }, (p) => p.window.JournalI18n.render('journal.window.settings.clues.banner.moved.many', [['count', '2'], ['to_facet', 'home'], ['from_facet', 'work']])],
  ]) {
    await test(`two ${name} a facet, the second answered while the list is read again: told once as done, and nothing stays picked`, async () => {
      const p = await open('/app/entities/?facet=work', withClub);
      p.byId('facet-select-btn').click();
      [0, 1].forEach((at) => cardPick(p, at, true));
      p.holds.push((call) => call.method !== 'GET' && JSON.stringify([call.url, call.body]).includes('p2'));
      await start(p);
      const write = p.writes().at(-1);
      p.holds.length = 0;
      p.holds.push((call) => call.method === 'GET' && call.url === `${API}/work`);
      const reading = () => p.calls.find((call) => call.method === 'GET' && call.url === `${API}/work` && !call.settled);
      for (let i = 0; i < 120 && !reading(); i += 1) await pass(p, 3000);
      const list = reading();
      p.holds.length = 0;
      await answered(p, write);
      await answered(p, list);
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
      assert.deepStrictEqual(p.notices.map((one) => one.title), [done(p)]);
      assert.ok(p.byId('facet-pick-bar').hidden);
    });
  }

  await test('several pairs, and the first answered after it was given up on: those that weren\'t sent are told as not sent', async () => {
    const { p, write } = await heldMerge([pair(1), pair(2), pair(3)], [0, 1, 2]);
    p.holds.length = 0;
    commitPair(p.j, 1);
    write.answer(ACCEPTED);
    await settle();
    assert.ok(dupStatus(p).includes(notSent(p)), dupStatus(p));
    assert.deepStrictEqual([acceptCalls(p).length, dupChecked(p)], [1, [true, true]]);

    const many = await TIDY['keeping many separate'].open();
    many.holds.push((call) => call.url === KEEP);
    await TIDY['keeping many separate'].press(many);
    await waitDupUnconfirmed(many);
    many.holds.length = 0;
    await answered(many, many.writes().at(-1));
    assert.ok(dupStatus(many).includes(notSent(many)), dupStatus(many));
    assert.strictEqual(many.j.pairs.length, 10);
  });

  // ---- a facet's notes by day

  // Sixty notes on p1 in work, one a day from September 1, and the newest fifty on the page.
  // The first was written down last, and the second has no day of its own.
  const byDay = (n) => new Date(Date.UTC(2026, 8, n)).toISOString().slice(0, 10).replaceAll('-', '');
  const dayed = (j) => {
    j.dayed = Array.from({ length: 60 }, (_, i) => ({ id: i + 1, content: `note ${i + 1}`, observed_at: Date.UTC(2026, 8, i + 1, 12), source_day: byDay(i + 1) }));
    j.dayed[0].observed_at = Date.UTC(2026, 11, 1);
    j.dayed[1].source_day = null;
    j.reads.unshift(
      [/^\/app\/entities\/api\/work\/entity\/p1$/, () => {
        const { entity_id: id, ...entity } = j.entities.get('p1');
        return { entity: { ...entity, id }, observations: j.dayed.slice(-50).reverse(), total: j.dayed.length, has_more: true };
      }],
      [/^\/app\/entities\/api\/work\/entity\/p1\/grid$/, () => ({ days: Object.fromEntries(j.dayed.map((_, i) => [byDay(i + 1), 1])) })],
      [/^\/app\/entities\/api\/work\/observations$/, (query) => {
        if (j.noNotes) return j.noNotes();
        const items = j.dayed.filter((one) => one.id > Number(query.get('after_id'))).slice(0, 25);
        return { items, total: j.dayed.length, has_more: items.at(-1)?.id !== j.dayed.length };
      }],
    );
  };
  const openDays = async () => {
    const p = await open('/app/entities/?facet=work#p1', dayed);
    p.window.JournalClock.dayKey = (day) => day.toISOString().slice(0, 10).replaceAll('-', '');
    p.window.DayGrid = {
      gate: () => ({ ok: true }),
      mount: (_host, options) => {
        p.marked = options.range;
        p.choose = (from, to) => options.onRange({ from: byDay(from), to: byDay(to) });
      },
      legend() {},
    };
    await linkBack(p);
    return p;
  };
  const notesNow = (p) => p.byId('detail-observations').querySelectorAll('.observation-content').map((node) => node.textContent);
  const notesText = (p) => p.byId('detail-observations').textContent;
  const noNotes = (p) => p.window.JournalI18n.render('journal.window.entities.observation.none.with.entity', [['entity_name', 'Person p1']]);
  const showAll = (p) => p.byId('detail-observations').querySelector('.entity-observation-show-all');

  await test('days chosen that are older than the notes on the page: their notes are read, and stay chosen when the owner is back', async () => {
    const p = await openDays();
    p.choose(1, 3);
    assert.ok(!notesText(p).includes(noNotes(p)), 'nothing says there are none while they are read');
    await settle();
    assert.deepStrictEqual(notesNow(p), ['note 3', 'note 2', 'note 1']);
    await linkBack(p, () => { p.j.dayed[2].content = 'note 3, changed'; });
    assert.deepStrictEqual(notesNow(p), ['note 3, changed', 'note 2', 'note 1']);
    assert.deepStrictEqual({ ...p.marked }, { from: byDay(1), to: byDay(3) }, 'the calendar still shows them as chosen');
    p.choose(9, 12);
    assert.deepStrictEqual(notesNow(p), ['note 12', 'note 11', 'note 10', 'note 9']);
  });

  await test('all of someone\'s notes go by the day they are about, whenever they were written down', async () => {
    const p = await openDays();
    showAll(p).click();
    await settle();
    assert.deepStrictEqual(notesNow(p), Array.from({ length: 60 }, (_, i) => `note ${60 - i}`));
  });

  await test('older days whose notes can\'t be read: it says so, nothing says there are none, and all of them can still be asked for', async () => {
    const p = await openDays();
    const unread = p.window.JournalI18n.render('journal.window.entities.window.explanation.failed.to.load.observations');
    p.j.noNotes = refusal(500, 'entity_operation_failed');
    p.choose(1, 3);
    await settle();
    assert.ok(!notesText(p).includes(noNotes(p)));
    assert.ok(notesText(p).includes(unread));
    p.choose(9, 12);
    await settle();
    assert.deepStrictEqual(notesNow(p), ['note 12', 'note 11'], 'two of the four are among the newest');
    assert.ok(notesText(p).includes(unread), 'some of them don\'t pass for all of them');
    delete p.j.noNotes;
    showAll(p).click();
    await settle();
    assert.strictEqual(notesNow(p).length, 60);
    assert.ok(!notesText(p).includes(unread));
  });

  // ---- what a change on an entity's page shows elsewhere

  await test('an entity renamed: its page, its history and the list behind it have the new name', async () => {
    const p = await open('/app/entities/#p1', withList);
    p.byId('journal-tab-manage').click();
    await settle();
    const known = p.reads(`${ONE}/p1/history`).length;
    p.byId('journal-detail-edit-name').value = 'New Name';
    submit(p, 'journal-detail-edit-form');
    await settle();
    assert.ok(p.byId('journal-lifecycle-hide-desc').textContent.includes('New Name'));
    assert.ok(p.reads(`${ONE}/p1/history`).length > known);
    p.holds.push((call) => call.method === 'GET');
    p.byId('journal-entity-detail-view').querySelector('[data-entities-action="list"]').click();
    await settle();
    assert.ok(p.byId('journal-entity-cards-content').textContent.includes('New Name'));
  });

  await test('an edit the journal refuses is told in its words, not as one nobody can speak for', async () => {
    for (const reason of ['invalid_request_value', 'invalid_entity_type', 'entity_changed']) {
      const p = await open('/app/entities/#p1');
      p.j.next = { commit: false, reply: refusal(reason === 'entity_changed' ? 409 : 400, reason) };
      p.byId('journal-detail-edit-name').value = 'New Name';
      submit(p, 'journal-detail-edit-form');
      await settle();
      assert.strictEqual(p.byId('journal-detail-edit-error').textContent, `no: ${reason}`);
    }
  });

  await test('going back with the question of where to move an entity open closes it', async () => {
    const p = await open('/app/entities/#p1', (j) => { j.entities.get('p1').facets = [j.facetOf('work')]; });
    p.byId('journal-tab-facets').click();
    facetDo(p, 'move');
    assert.strictEqual(p.byId('facetMoveModal').style.display, 'flex');
    await goTo(p, '/app/entities/');
    assert.strictEqual(p.byId('facetMoveModal').style.display, 'none');
  });

  await test('an entity\'s own type, and the warning about leaving Person, don\'t stay for the next one', async () => {
    const p = await open('/app/entities/#p1', (j) => {
      j.entities.get('p1').type = 'Band';
      j.entities.get('p3').type = '';
    });
    p.window.SolFocus ||= { keepAfterPick() {} };
    const type = p.byId('journal-detail-edit-type');
    const offered = () => type.querySelectorAll('option').map((option) => option.value);
    assert.ok(offered().includes('Band') && type.value === 'Band');
    await goTo(p, '/app/entities/#p2');
    assert.ok(!offered().includes('Band') && type.value === 'Person');
    type.value = 'Tool';
    p.doc.dispatch(type, { type: 'change' });
    assert.strictEqual(p.byId('journal-detail-edit-type-warning').hidden, false);
    // The owner lets the picked type go.
    p.window.solRouter.confirmLoss = async () => true;
    await goTo(p, '/app/entities/#p3');
    assert.strictEqual(p.byId('journal-detail-name').textContent, 'Person p3');
    assert.strictEqual(p.byId('journal-detail-edit-type-warning').hidden, true);
  });

  await test('a photo chosen or taken away: the list has it, also when the owner has gone back to it meanwhile', async () => {
    const listed = (j) => {
      withFaces(j);
      j.reads.push([/^\/app\/entities\/api\/journal\/summary$/, () => ({
        items: [...j.entities.values()].map((entity) => ({ ...entity, type_bucket: 'people', facets: ['work'], has_photo: j.faces.get(entity.id)?.state === 'confirmed' })),
        total: 3, offset: 0, entity_total: 3, folder_counts: { all: 3, people: 3, hidden: 0 }, facet_counts: { work: 3 },
      })]);
    };
    const photos = (p) => p.byId('journal-entity-cards-content').querySelectorAll('img').length;
    const p = await open('/app/entities/#p1', listed);
    faceButtons(p, 'choose')[0].click();
    await settle();
    assert.strictEqual(photos(p), 1);
    const call = await pressed(p, () => faceButtons(p, 'dismiss')[0].click());
    await goTo(p, '/app/entities/');
    await answered(p, call);
    assert.strictEqual(photos(p), 0);
  });

  // More than one request takes: the journal refuses over 200 at once.
  const crowd = (j) => {
    for (let n = 4; n <= 230; n += 1) j.entities.set(`p${n}`, j.person(`p${n}`));
    j.reads.unshift([/^\/app\/entities\/api\/journal\/summary$/, (query) => {
      const all = [...j.entities.values()];
      const offset = Number(query.get('offset') || 0);
      return {
        items: all.slice(offset, offset + 50).map((entity) => ({ ...entity, type_bucket: 'people', facets: ['work'] })),
        total: all.length, offset, entity_total: all.length, folder_counts: { all: all.length, people: all.length, hidden: 0 }, facet_counts: { work: all.length },
      };
    }]);
    const [, remove] = j.writes.find(([address]) => address.test(`POST ${API}/journal/delete`));
    j.writes.unshift([/^POST \/app\/entities\/api\/journal\/delete$/, (body) => (body.ids.length > 200 ? json(400, { success: false, reason: 'bad_request', error: 'too many' }) : remove(body))]);
  };
  const pickCrowd = async () => {
    const p = await open('/app/entities/', crowd);
    p.byId('journal-select-btn').click();
    for (let page = 0; page < 5; page += 1) {
      if (page) {
        p.byId('journal-list-pager').querySelectorAll('button')[1].click();
        await settle();
      }
      const all = p.byId('journal-pick-all');
      all.checked = true;
      p.doc.dispatch(all, { type: 'change' });
    }
    p.byId('journal-pick-delete').click();
    await settle();
    return p;
  };
  const recovered = (p) => p.j.commits.filter((line) => line.startsWith('recover ')).flatMap((line) => line.slice(8).split(','));

  await test('more deleted than one request takes: all of them go, and all can be recovered', async () => {
    const p = await pickCrowd();
    p.byId('entityDeleteModalConfirm').click();
    await settle();
    assert.deepStrictEqual(sentTo(p, `${API}/journal/delete`).map((body) => body.ids.length), [200, 30]);
    assert.strictEqual(p.j.entities.size, 0);
    p.notices.at(-1).buttons[0].onClick();
    await settle();
    assert.strictEqual(recovered(p).length, 230);
  });

  await test('more deleted than one request takes, and the second has no answer: the first can be recovered, and the rest stay picked', async () => {
    const p = await pickCrowd();
    p.holds.push((call) => call.body?.ids?.length === 30);
    p.byId('entityDeleteModalConfirm').click();
    await settle();
    p.holds.length = 0;
    p.writes().at(-1).fail(noAnswer());
    await settle();
    const notice = p.notices.at(-1);
    assert.strictEqual(notice.message, p.window.JournalI18n.render('journal.window.entities.delete.rest.unanswered'));
    assert.strictEqual(p.byId('journal-pick-count').textContent, p.window.JournalI18n.render('journal.window.entities.delete.selected.selected', [['selected_quantity', p.window.JournalI18n.cardinalQuantity(30)], ['selected', '30']]));
    notice.buttons[0].onClick();
    await settle();
    assert.strictEqual(recovered(p).length, 200);
  });

  for (const erase of [false, true]) {
    await test(`more ${erase ? 'erased' : 'deleted'} than one request takes, and the owner leaves during the first: the ones that never went are told`, async () => {
      const p = await pickCrowd();
      p.holds.push((call) => call.body?.ids?.length === 200);
      if (erase) p.byId('entityDeleteModalErase').click();
      p.byId(erase ? 'entityDeleteModalEraseConfirm' : 'entityDeleteModalConfirm').click();
      await settle();
      const [first] = p.writes();
      p.leave();
      await settle();
      await answered(p, first);
      assert.deepStrictEqual(sentTo(p, `${API}/journal/delete`).map((body) => body.ids.length), [200]);
      const told = p.notices.filter((notice) => notice.title === notSent(p));
      const more = p.window.JournalI18n.render('journal.window.entities.delete.more.and.more', [['more_quantity', p.window.JournalI18n.cardinalQuantity(25)], ['more', '25']]);
      assert.strictEqual(told.length, 1, JSON.stringify(p.notices));
      // The names, a space, and those words: no second "and" between them.
      assert.match(told[0].message.slice(0, -more.length), /^Person \w+(, Person \w+)* $/);
      assert.ok(told[0].message.endsWith(more), told[0].message);
    });
  }

  await test('a photo chosen on the page of someone whose folder has another name: their card in a facet asks for the new one', async () => {
    const p = await open('/app/entities/#p1', crossed(withFaces));
    faceButtons(p, 'choose')[0].click();
    await settle();
    p.j.get[`${API}/work`] = () => ({ attached: ['q1', 'q2'].map((id) => ({ id, name: id, type: 'Person', has_photo: true })), detected: [], hidden: [] });
    await goTo(p, '/app/entities/?facet=work');
    const [chosen, other] = p.byId('entity-cards-content').querySelectorAll('.entity-photo-thumb').map((photo) => photo.src);
    assert.match(chosen, /\/q1\/photo\?v=\d+$/);
    assert.match(other, /\/q2\/photo$/);
  });

  return cases;
};

if (require.main === module) {
  module.exports(process.argv[2]).then(
    (count) => console.log(`DOM CASES: ${count} passed`),
    (error) => { console.error(error.stack || error); process.exitCode = 1; },
  );
}
