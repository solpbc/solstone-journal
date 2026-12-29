// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// What Speakers says and keeps when a reply is lost: the real page of
// speakers_contract_dom.js over a small journal that counts what it commits.
// speakers_workspace_dom.js runs these; alone: node speakers_writes_dom.js <crate dir>.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const { makePage, pageEnv, settle, journal: contractJournal, review, DAY, TODAY, ORIGIN } = require('./speakers_contract_dom.js');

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
const refusal = (status, reason, extra) => () => json(status, { error: `no: ${reason}`, reason_code: reason, ...extra });
const noAnswer = () => new TypeError('Failed to fetch');
const cutBody = () => new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status: 200 });

// What becomes of a change the journal has made.
const LOST = {
  'commit then 500': refusal(500, 'speaker_command_failed'),
  'commit then a cut body': cutBody,
  'commit then no answer': noAnswer,
};

const API = '/app/speakers/api';

const CANDIDATE = {
  status: 'candidate', version: 'v1', cluster_size: 9, manual_tags_count: 3,
  samples: [{ artifact_eligible: true, audio_url: '/owner/0.flac', text: 'a sample', day: DAY, stream: 'mic', stream_layout: 'named', segment_key: '080000_300', source: 'audio', sentence_id: 3, audio_sha256: 'aa', offset_s: 0 }],
};

// A voice in the journal's list. `who` is whose lines it holds: a look gives the
// numbers anew, and a line stays with its voice.
const cluster = (id, who = id) => ({
  cluster_id: id, size: 3, segment_count: 3,
  samples: ['080000_300', '090000_300', '100000_300'].map((segment_key, i) => ({
    day: DAY, stream_layout: 'named', stream: who, segment_key, source: 'audio', sentence_id: i + 1, text: `voice ${who}`, audio_url: `/line/${who}/${i}.flac`,
  })),
});
const whose = (one) => one.samples[0]?.stream;
// What the journal calls a voice's lines, `more` being those its samples don't show.
const linesDigest = (voice) => JSON.stringify([voice.samples.map((s) => [s.stream, s.segment_key, s.sentence_id]), voice.more || 0]);
// What a look itself answers: the lines nearest the voice, also of one recording.
const lookAnswer = (clusters) => clusters.map((one) => ({ ...one, samples: one.samples.map(({ text, audio_url, ...line }, i) => (i ? { ...line, segment_key: '080000_300', sentence_id: 20 + i } : line)) }));

// The journal: `next` decides the reply to the next changes. `commit: false`
// makes no change, and `late` keeps the change for the case to make.
function voiceJournal(env) {
  const base = contractJournal(env.copy);
  const j = {
    clusters: [cluster('c1'), cluster('c2')],
    operations: [],
    commits: [],
    sent: [],
    late: [],
    next: null,
    get: {},
    post: {},
  };

  // One from before `lines_digest` neither tells it nor looks at it.
  const anothers = (voice, body) => !j.older && body.lines_digest && body.lines_digest !== (voice && linesDigest(voice));
  j.post[`${API}/discovery/identify`] = (body) => {
    if (body.resolve_only) return { status: 'no_match', candidates: [] };
    const replay = j.operations.find((op) => op.request_id === body.request_id);
    if (replay) return replay.result;
    const voice = j.clusters.find((c) => c.cluster_id === body.cluster_id);
    if (anothers(voice, body)) return refusal(409, 'speaker_voice_changed')();
    if (!voice) return refusal(500, 'speaker_command_failed')();
    if (j.operations.some((op) => op.status === 'committed' && whose(op.cluster) === whose(voice))) return refusal(409, 'speaker_identify_conflict')();
    const operation_id = `op${j.operations.length + 1}`;
    const result = { status: 'identified', operation_id, entity_id: body.entity_id || 'new', entity_name: body.name || (/^near-/.test(body.entity_id) ? `Near ${body.entity_id.slice(5)}` : 'Grace Ito') };
    j.commits.push(`name ${body.cluster_id}`);
    j.operations.push({ operation_id, request_id: body.request_id, status: 'committed', result, undo_report: null, cluster: voice });
    if (!j.listsNamed) j.clusters = j.clusters.filter((c) => c !== voice);
    return result;
  };
  j.post[`${API}/discovery/identify/undo`] = (body) => {
    const op = j.operations.find((one) => one.operation_id === body.operation_id);
    if (op.status !== 'undone') {
      j.commits.push(`undo ${op.operation_id}`);
      op.status = 'undone';
      op.undo_report = { status: 'undone', operation_id: op.operation_id, undo_report: { labels: { restored_count: 1, skipped_count: j.skipped || 0 } } };
      j.clusters = [op.cluster, ...j.clusters];
    }
    return op.undo_report;
  };
  j.post[`${API}/discovery/dismiss`] = (body) => {
    if (anothers(j.clusters.find((c) => c.cluster_id === body.cluster_id), body)) return refusal(409, 'speaker_voice_changed')();
    j.commits.push(`dismiss ${body.cluster_id} ${body.disposition}`);
    j.clusters = j.clusters.filter((c) => c.cluster_id !== body.cluster_id);
    return { status: 'dismissed' };
  };

  // The owner's voice.
  j.voice = { status: 'confirmed', relabel: null, centroid_metadata: { last_refreshed_at: 1 } };
  const voice = (change, status, answer) => { j.commits.push(change); j.voice = status; return answer || { status: status.status }; };
  const rebuilt = () => ({ status: 'confirmed', relabel: null, centroid_metadata: { last_refreshed_at: (j.voice.centroid_metadata?.last_refreshed_at || 1) + 1 } });
  j.post[`${API}/owner/confirm`] = () => voice('voice confirm', rebuilt());
  j.post[`${API}/owner/build-from-tags`] = () => voice('voice build', rebuilt());
  j.post[`${API}/owner/rebuild`] = () => voice('voice rebuild', { ...rebuilt(), manual_tags_count: 30 }, { status: 'rebuilt' });
  j.post[`${API}/owner/reject`] = () => voice('voice reject', { status: 'none', reason: 'cooldown' });
  j.post[`${API}/owner/set-aside`] = () => voice('voice set aside', { status: 'no_cluster' });
  j.post[`${API}/owner/undo`] = () => voice('voice undo', { status: 'none', reason: 'no_voice' });
  j.post[`${API}/owner/detect`] = () => voice('voice detect', { ...CANDIDATE });
  j.get[`${API}/owner/status`] = () => j.voice;

  // The lines, by recording and id: what the owner answered for each.
  j.lines = {};
  j.unanswered = false;
  const answerLine = (change, body, speaker) => {
    const segment = body.segment_key;
    j.commits.push(`${change} ${segment} ${body.sentence_id}`);
    j.lines[`${segment}:${body.sentence_id}`] = speaker;
    return { success: true, status: change };
  };
  j.post[`${API}/confirm-attribution`] = (body) => answerLine('confirmed', body, body.expected_candidate);
  j.post[`${API}/correct-attribution`] = (body) => answerLine('corrected', body, body.new_speaker);
  j.post[`${API}/assign-attribution`] = (body) => {
    if (body.teach_voice && j.lines[`${body.segment_key}:${body.sentence_id}`] === 'owner') {
      return { success: true, status: 'already_assigned', owner_bootstrap_outcome: 'not_attempted' };
    }
    const answer = answerLine(body.teach_voice ? 'taught' : 'assigned', body, body.speaker);
    if (!body.teach_voice) return answer;
    if (j.builds) voice('voice built', rebuilt());
    return { ...answer, status: 'assigned', owner_bootstrap_outcome: j.builds ? 'built' : 'too_few' };
  };
  j.review = (day, key) => {
    const data = review(day, key);
    data.audio_file = `${API}/audio/${day}/${key}.flac`;
    data.all_entities = [{ entity_id: 'ada', name: 'Ada' }, { entity_id: 'bo', name: 'Bo' }, { entity_id: 'owner', name: 'Me', is_principal: true }];
    data.sentences = [
      { ...data.sentences[0], offset: 0, text: `first of ${key}` },
      { id: 2, offset: 2, text: `second of ${key}`, speaker_entity_id: 'bo', speaker_name: 'Bo' },
      { id: 3, offset: 4, text: `third of ${key}`, speaker_entity_id: null, speaker_name: null, has_embedding: true },
    ].map((line) => {
      const said = j.lines[`${key}:${line.id}`];
      return said === undefined ? line : { ...line, candidate: null, needs_review: false, speaker_entity_id: said, speaker_name: said };
    });
    return data;
  };


  // Saved voices of people, and their samples.
  j.samples = [];
  j.get[`${API}/speakers/known`] = () => ({ speakers: j.samples.length ? [{ entity_id: 'ada', name: 'Ada', embedding_count: j.samples.length, segment_count: 1 }] : [] });
  j.get['/app/entities/api/journal/entity/ada/voice-samples'] = () => ({
    items: j.samples.map((key) => ({ key, text: `said ${key}`, audio_url: `/s/${key}`, offset_s: 0, end_s: 2 })), total: j.samples.length, cursor: null,
  });
  j.post['/app/entities/api/journal/entity/ada/voice-samples/remove'] = (body) => {
    const had = j.samples.includes(body.key);
    if (had) j.commits.push(`remove ${body.key}`);
    j.samples = j.samples.filter((key) => key !== body.key);
    return { removed: had ? 1 : 0 };
  };
  j.post[`${API}/discovery/scan`] = () => {
    j.commits.push('scan');
    j.clusters = [...(j.found || []), ...j.clusters];
    return { status: 'ok', clusters: lookAnswer(j.clusters) };
  };

  j.get[`${API}/discovery/cache`] = () => ({ status: 'ok', clusters: j.clusters });
  j.get[`${API}/discovery/identify/operations`] = () => ({ operations: j.operations, total: j.operations.length });
  j.get[`${API}/people/search`] = () => ({ people: [{ entity_id: 'grace', name: 'Grace Ito' }] });

  j.answers = (url, opts) => {
    const path = new URL(url, ORIGIN).pathname;
    const method = String(opts?.method || 'GET').toUpperCase();
    if (method === 'GET') {
      if (j.get[path]) return structuredClone(j.get[path](new URL(url, ORIGIN)));
      const operation = /\/operations\/([^/]+)$/.exec(path);
      if (operation) return { operation: j.operations.find((op) => op.operation_id === operation[1]) };
      const presence = /\/discovery\/cluster\/([^/]+)\/presence$/.exec(path);
      const read = /\/api\/review\/([^/]+)\/[^/]+\/([^/]+)\//.exec(path);
      if (read) return j.review(read[1], read[2]);
      if (presence) {
        const voice = j.clusters.find((c) => c.cluster_id === presence[1]);
        if (!voice) return refusal(404, 'speaker_cluster_not_found')();
        const who = whose(voice);
        return { ...(j.older ? {} : { lines_digest: linesDigest(voice) }), evidence_complete: true, facts: { conversation_count: 2, statement_count: 5, samples: voice.samples }, candidates: { co_presence: [{ entity_id: `near-${who}`, name: `Near ${who}`, screen_conversations: 1 }] } };
      }
      return base(url, opts);
    }
    const body = opts.body ? JSON.parse(opts.body) : {};
    const reads = body.resolve_only === true;
    if (!reads) j.sent.push(`${path.replace(`${API}/`, '')} ${opts.body || ''}`.trim());
    const label = /\/line-label\/[^/]+\/[^/]+\/([^/]+)$/.exec(path);
    const commit = () => {
      if (label) return answerLine('unknown', { ...body, segment_key: label[1] }, null);
      return j.post[path] ? j.post[path](body, path) : {};
    };
    const next = reads ? null : j.next;
    if (!next) {
      const reply = commit();
      return reply instanceof Response ? reply : structuredClone(reply);
    }
    if (next.late) j.late.push(commit);
    else if (next.commit !== false) commit();
    return next.reply();
  };
  return j;
}

module.exports = async function speakersWritesCases(manifestDir) {
  const env = pageEnv(manifestDir);
  const say = (p, id, args) => p.window.JournalI18n.render(id, args);

  async function open(address, j = voiceJournal(env)) {
    const p = makePage(env, address, { answers: j.answers });
    // The page's time moves with the case's clock.
    p.context.Date = class extends Date { static now() { return 1_800_000_000_000 + p.clock.now(); } };
    p.window.SolFocus = require('../assets/static/focus.js');
    p.window.Drawer = { preserveOpen: (_el, draw) => draw() };
    p.sounds = [];
    p.context.Audio = class {
      constructor(url) { this.src = url; this.paused = true; p.sounds.push(this); }
      play() { this.paused = false; return Promise.resolve(); }
      pause() { this.paused = true; }
      removeAttribute() {}
      load() {}
    };
    p.loadScripts();
    p.place();
    await p.mount();
    p.startRouter();
    await settle();
    return Object.assign(p, { j });
  }
  // Every read-back a change asks for, and its waits.
  async function pass(p, ms = 0) {
    p.clock.advance(ms);
    await settle();
  }
  // A read is tried again for a few seconds before it counts as lost.
  const wait = async (p) => { for (let i = 0; i < 8; i += 1) await pass(p, 1000); };
  const fail = (p, ...paths) => {
    const answers = paths.map((path) => [path, p.j.get[path]]);
    answers.forEach(([path]) => { p.j.get[path] = () => { throw new TypeError('Failed to fetch'); }; });
    return () => answers.forEach(([path, get]) => { p.j.get[path] = get; });
  };
  function notSent(p) { return p.window.SolWrites.unsettledText('not_sent'); }
  function unconfirmed(p) { return p.window.SolWrites.unsettledText('unconfirmed'); }

  // ---- the who-is-this sheet

  const sheet = (p) => p.q('.spk-who-dialog');
  const card = (p, id) => p.q(`[data-cluster-id="${id}"]`);
  async function openVoice(p, id) {
    card(p, id).querySelector('.spk-who-trigger').click();
    await settle();
  }
  async function closeSheet(p) {
    p.doc.dispatch(sheet(p), { type: 'keydown', key: 'Escape' });
    await settle();
  }
  async function pressClose(p) {
    p.q('.spk-who-close').click();
    await settle();
    assert.strictEqual(p.q('.spk-who-backdrop').hidden, true);
  }
  async function pickPerson(p) {
    p.q('.spk-who-person-action').click();
    await settle();
  }

  await test('facts of a voice that arrive after another was opened are not drawn over it', async () => {
    const p = await open('/app/speakers/');
    p.holds.push((call) => call.url.endsWith('/presence'));
    await openVoice(p, 'c1');
    await closeSheet(p);
    await openVoice(p, 'c2');
    const [first, second] = p.calls.filter((call) => call.url.endsWith('/presence'));
    first.answer(p.j.answers(first.url));
    await settle();
    assert.ok(!p.q('.spk-who-person-action'), 'nothing of the first voice is offered');
    second.answer(p.j.answers(second.url));
    await settle();
    assert.strictEqual(p.q('.spk-who-person-action').textContent, 'Near c2');
  });

  await test('a failed read of one voice says nothing in the sheet of another', async () => {
    const p = await open('/app/speakers/');
    p.holds.push((call) => call.url.endsWith('/presence'));
    await openVoice(p, 'c1');
    await closeSheet(p);
    await openVoice(p, 'c2');
    p.calls.find((call) => call.url.endsWith('/presence')).answer({ error: 'boom' }, 500);
    await settle();
    assert.ok(!p.q('.spk-who-retry'));
  });

  await test('a typed name is never cut short by the answer for an earlier part of it', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    p.holds.push((call) => call.url.startsWith(`${API}/people/search`));
    const input = p.q('.spk-who-search-input');
    const type = (text) => { input.value = text; p.doc.dispatch(input, { type: 'input' }); };
    type('An');
    await pass(p, 150);
    type('Anna');
    p.calls.find((call) => call.url.startsWith(`${API}/people/search`)).answer({ query: 'An', people: [] });
    await settle();
    assert.ok(!p.q('.spk-who-create-row'), 'the older answer offers nothing');
    await pass(p, 150);
    const searches = p.reads(`${API}/people/search`);
    assert.deepStrictEqual(searches.map((call) => new URL(call.url, ORIGIN).searchParams.get('q')), ['An', 'Anna']);
    searches[1].answer({ query: 'Anna', people: [] });
    await settle();
    p.q('.spk-who-create-row').click();
    await settle();
    p.q('.spk-who-confirm').click();
    await settle();
    assert.ok(p.j.sent[0].includes('"name":"Anna"'), p.j.sent[0]);
  });

  // Each change of the sheet: its press, and what is there once it is done.
  // For one that is `unproven` only the reply can say so.
  const SHEET = {
    'naming a voice': {
      ready: pickPerson,
      press: (p) => p.q('.spk-who-confirm').click(),
      done: (p) => p.q('.spk-who-undo') && !card(p, 'c1'),
      commit: 'name c1',
    },
    'undoing a name': {
      ready: async (p) => {
        await pickPerson(p);
        p.q('.spk-who-confirm').click();
        await settle();
        p.j.sent.length = 0;
        p.j.commits.length = 0;
      },
      press: (p) => p.q('.spk-who-undo').click(),
      done: (p) => sheet(p).textContent.includes(env.copy.SPK_UNDO_DONE) && card(p, 'c1'),
      commit: 'undo op1',
    },
    'saying a voice is nobody': {
      ready: async () => {},
      press: (p) => p.q('.spk-who-exit-not-person').click(),
      done: (p) => p.q('.spk-who-dismissed') && !card(p, 'c1'),
      commit: 'dismiss c1 not_a_person',
      unproven: true,
    },
  };

  for (const [name, change] of Object.entries(SHEET)) {
    const start = async () => {
      const p = await open('/app/speakers/');
      await openVoice(p, 'c1');
      await change.ready(p);
      return p;
    };

    for (const [how, reply] of Object.entries(change.unproven ? {} : LOST)) {
      await test(`${name}, ${how}: told as done, with one request`, async () => {
        const p = await start();
        p.j.next = { reply };
        change.press(p);
        await settle();
        assert.ok(change.done(p), sheet(p).textContent);
        assert.deepStrictEqual(p.j.commits, [change.commit]);
        assert.strictEqual(p.j.sent.length, 1);
        assert.strictEqual(p.notices.length, 0);
      });
    }

    await test(`${name}, no answer and nothing to show for it: said to be unconfirmed where it was pressed, and free to press again`, async () => {
      const p = await start();
      p.j.next = { commit: false, reply: noAnswer };
      change.press(p);
      await settle();
      assert.ok(sheet(p).textContent.includes(unconfirmed(p)), sheet(p).textContent);
      assert.strictEqual(sheet(p).querySelectorAll('button').some((button) => button.disabled), false);
      assert.strictEqual(p.j.sent.length, 1);
      // The journal takes the same request again as the same act.
      p.j.next = null;
      change.press(p);
      await settle();
      assert.ok(change.done(p), sheet(p).textContent);
      assert.deepStrictEqual(p.j.commits, [change.commit]);
      assert.strictEqual(p.asked.length, 0);
    });

    await test(`${name}: a press while it is out sends nothing more`, async () => {
      const p = await start();
      const live = () => sheet(p).querySelectorAll('button').filter((button) => !button.disabled).length;
      const before = live();
      p.holds.push((call) => call.method === 'POST');
      change.press(p);
      assert.ok(live() < before, 'the button is off while its change is out');
      change.press(p);
      await settle();
      assert.strictEqual(p.writes().filter((call) => !call.settled).length, 1);
    });

    await test(`${name}: refused in the journal's words, and a device that was removed too`, async () => {
      for (const reply of [refusal(400, 'invalid_request_value'), refusal(403, 'pl_revoked')]) {
        const p = await start();
        p.j.next = { commit: false, reply };
        change.press(p);
        await settle();
        assert.ok(sheet(p).textContent.includes('no: '), sheet(p).textContent);
        assert.strictEqual(sheet(p).querySelectorAll('button').some((button) => button.disabled), false);
        const sent = p.writes().length;
        await pressClose(p);
        assert.strictEqual(p.writes().length, sent);
      }
    });

    await test(`${name}, with another voice open when the answer comes: that voice stays as it was`, async () => {
      for (const lost of [false, true]) {
        const p = await start();
        p.holds.push((call) => call.method === 'POST');
        change.press(p);
        await settle();
        await pressClose(p);
        await openVoice(p, 'c2');
        const drawn = sheet(p).innerHTML;
        const call = p.writes().find((one) => !one.settled);
        if (lost) call.fail(noAnswer());
        else call.answer(p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body) }));
        await settle();
        assert.strictEqual(sheet(p).innerHTML, drawn);
        assert.ok(card(p, 'c2'), 'the open voice stays in the list');
        if (lost) {
          assert.strictEqual(p.notices.length, 1);
          assert.strictEqual(p.notices[0].title, unconfirmed(p));
        } else {
          assert.strictEqual(Boolean(card(p, 'c1')), name === 'undoing a name');
          assert.strictEqual(p.notices.length, 0);
        }
      }
    });
  }

  await test('naming a voice with the sheet closed meanwhile: the voice leaves the list, and it stays closed', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.holds.push((call) => call.method === 'POST');
    p.q('.spk-who-confirm').click();
    await settle();
    await closeSheet(p);
    const call = p.writes()[0];
    call.answer(p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body) }));
    await settle();
    assert.ok(!card(p, 'c1'));
    assert.strictEqual(p.q('.spk-who-backdrop').hidden, true);
  });

  await test('a name the journal answered but didn\'t give, with another voice open by then: told in a notice, not in that sheet', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.holds.push((call) => call.method === 'POST');
    p.q('.spk-who-confirm').click();
    await settle();
    await closeSheet(p);
    await openVoice(p, 'c2');
    const drawn = sheet(p).innerHTML;
    p.writes()[0].answer({ status: 'not_identified' });
    await settle();
    assert.ok(sheet(p).innerHTML === drawn);
    assert.strictEqual(p.notices.length, 1);
    assert.ok(card(p, 'c1'), 'the voice stays in the list');
  });

  await test('naming that takes minutes keeps its question open, and a name typed while a change is out stays', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.holds.push((call) => call.method === 'POST');
    p.q('.spk-who-confirm').click();
    await settle();
    await pass(p, 120000);
    assert.ok(!sheet(p).textContent.includes(unconfirmed(p)), 'two minutes is not a failure');
    p.writes()[0].fail(noAnswer());
    await settle();
    assert.ok(sheet(p).textContent.includes(unconfirmed(p)));
    p.holds.length = 0;
    p.q('.spk-who-preview-return').click();
    p.holds.push((call) => call.method === 'POST');
    p.q('.spk-who-exit-not-person').click();
    await settle();
    const input = p.q('.spk-who-search-input');
    input.value = 'Anna';
    p.doc.dispatch(input, { type: 'input' });
    input.focus();
    p.writes()[1].fail(noAnswer());
    await settle();
    assert.ok(sheet(p).textContent.includes(unconfirmed(p)));
    assert.ok(p.q('.spk-who-search-input') === input, 'the field is not drawn again');
    assert.ok(p.doc.activeElement === input);
  });

  await test('a name the journal is still writing is not a refusal, and is told as done once it is saved', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.j.next = { late: true, reply: refusal(409, 'speaker_identify_recoverable') };
    p.q('.spk-who-confirm').click();
    await settle();
    assert.ok(sheet(p).textContent.includes(unconfirmed(p)), sheet(p).textContent);
    p.j.late.shift()();
    p.q('.spk-who-confirm').click();
    await settle();
    assert.ok(p.q('.spk-who-undo'));
    assert.strictEqual(p.j.sent.length, 1, 'the second press only read');
  });

  await test('an undo that put back only part says so, also when its reply was lost', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await SHEET['undoing a name'].ready(p);
    p.j.skipped = 2;
    p.j.next = { reply: noAnswer };
    p.q('.spk-who-undo').click();
    await settle();
    assert.ok(p.q('.spk-who-undo-partial'), sheet(p).textContent);
  });

  await test('a voice that left the list says nothing about setting it aside: it can have been named, and the list is read again', async () => {
    for (const [address, listed] of [['/app/speakers/', (p) => card(p, 'c1')], [`/app/speakers/${DAY}`, (p) => p.byId('spkDiscoveryBanner').querySelectorAll('.spk-who-trigger').length === 2]]) {
      for (const reply of [noAnswer, refusal(404, 'speaker_review_unavailable')]) {
        const p = await open(address);
        if (address === '/app/speakers/') await openVoice(p, 'c1');
        else { p.byId('spkDiscoveryBanner').querySelector('.spk-who-trigger').click(); await settle(); }
        p.j.next = { commit: false, reply: () => { p.j.clusters = p.j.clusters.filter((c) => c.cluster_id !== 'c1'); return reply(); } };
        p.q('.spk-who-exit-off-list').click();
        await settle();
        assert.ok(!p.q('.spk-who-dismissed'));
        assert.ok(sheet(p).textContent.includes(unconfirmed(p)), sheet(p).textContent);
        assert.ok(!listed(p), 'the list behind it is read again');
      }
    }
  });

  await test('a name that now resembles others goes back to the choice between them', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    const input = p.q('.spk-who-search-input');
    input.value = 'Greta';
    p.doc.dispatch(input, { type: 'input' });
    await pass(p, 150);
    p.q('.spk-who-create-row').click();
    await settle();
    p.j.next = { commit: false, reply: refusal(400, 'invalid_request_value', { invalid_request_code: 'reviewed_near_match_set_mismatch' }) };
    const identify = p.j.post[`${API}/discovery/identify`];
    p.j.post[`${API}/discovery/identify`] = (body) => (body.resolve_only
      ? { status: 'ambiguous', candidates: [{ entity_id: 'greta', name: 'Greta M' }] } : identify(body));
    p.q('.spk-who-confirm').click();
    await settle();
    assert.strictEqual(p.q('.spk-who-person-action').textContent, 'Greta M');
  });

  // ---- the owner's voice, on the overview and on a day

  const CONFIRMED = { status: 'confirmed', relabel: null, manual_tags_count: 30, centroid_metadata: { last_refreshed_at: 1 } };
  const NOT_READY = { status: 'low_quality', can_build_from_tags: true, manual_tags_count: 25 };
  const press = (selector) => (p) => p.q(selector).click();
  const playable = async (p) => { p.doc.dispatch(p.q('audio[data-sample-idx]'), { type: 'canplay' }); };
  const teach = `/app/speakers/${TODAY}#owner-teach`;
  // Each change of the voice: where it is pressed, what the journal says
  // before, and what is there once it is done.
  const VOICE = {
    'the overview, yes this is me': { at: '/app/speakers/', before: CANDIDATE, ready: playable, press: press('#spkOwnerConfirm'), commit: 'voice confirm', done: (p) => p.byId('spkOwnerConfirmedActions') },
    'the overview, not me': { at: '/app/speakers/', before: CANDIDATE, ready: playable, press: press('#spkOwnerReject'), commit: 'voice reject', done: (p) => !p.byId('spkOwnerReject') },
    'the overview, not now': { at: '/app/speakers/', before: CANDIDATE, press: press('#spkOwnerSetAside'), commit: 'voice set aside', done: (p) => !p.byId('spkOwnerSetAside') },
    'the overview, build from what was taught': { at: '/app/speakers/', before: NOT_READY, press: press('#spkBuildOwner'), commit: 'voice build', done: (p) => p.byId('spkOwnerConfirmedActions') },
    'the overview, remove the saved voice': {
      at: '/app/speakers/', before: CONFIRMED,
      ready: async (p) => { p.byId('spkOwnerUndo').click(); await settle(); },
      press: press('#spkOwnerUndoConfirm'), commit: 'voice undo', done: (p) => !p.byId('spkOwnerConfirmedActions'), gone: [404, 'speaker_owner_voice_missing'],
    },
    'a day, yes this is me': { at: `/app/speakers/${DAY}`, before: CANDIDATE, ready: playable, press: press('#spkOwnerConfirm'), commit: 'voice confirm', done: (p) => p.byId('spkOwnerRevealClose') },
    'a day, not me': { at: `/app/speakers/${DAY}`, before: CANDIDATE, ready: playable, press: press('#spkOwnerReject'), commit: 'voice reject', done: (p) => !p.byId('spkOwnerReject') },
    'a day, not now': { at: `/app/speakers/${DAY}`, before: CANDIDATE, press: press('#spkOwnerSetAside'), commit: 'voice set aside', done: (p) => !p.byId('spkOwnerSetAside') },
    'a day, build from what was taught': { at: `/app/speakers/${DAY}`, before: NOT_READY, press: press('#spkOwnerBuildFromTags'), commit: 'voice build', done: (p) => !p.byId('spkOwnerBuildFromTags') },
    'a day, save the voice taught again': { at: teach, before: CONFIRMED, press: press('#spkOwnerRedoSave'), commit: 'voice rebuild', done: (p) => p.byId('spkOwnerRevealClose') },
  };
  const postOf = ({ commit }) => `${API}/owner/${{ 'voice set aside': 'set-aside', 'voice build': 'build-from-tags' }[commit] || commit.slice(6)}`;
  const voiceHost = (p) => (p.location.pathname === '/app/speakers/' ? p.byId('spkOverviewOwner') : p.byId('spkOwnerBanner'));

  for (const [name, change] of Object.entries(VOICE)) {
    const start = async () => {
      const j = voiceJournal(env);
      j.voice = change.before;
      const p = await open(change.at, j);
      await change.ready?.(p);
      return p;
    };

    for (const [how, reply] of Object.entries({ answered: null, ...LOST })) {
      await test(`${name}, ${how}: told as done, with one request`, async () => {
        const p = await start();
        p.j.next = reply && { reply };
        change.press(p);
        await settle();
        assert.ok(change.done(p), voiceHost(p).textContent);
        assert.strictEqual(p.errors.length, 0);
        assert.deepStrictEqual(p.j.commits, [change.commit]);
        assert.strictEqual(p.j.sent.length, 1);
        assert.strictEqual(p.notices.length, 0);
      });
    }

    await test(`${name}, no answer and nothing to show for it: the card stays, says so, and asks before it sends again`, async () => {
      const p = await start();
      const live = voiceHost(p).querySelectorAll('button').filter((button) => !button.disabled).length;
      p.j.next = { commit: false, reply: noAnswer };
      change.press(p);
      await settle();
      assert.ok(voiceHost(p).textContent.includes(unconfirmed(p)), voiceHost(p).textContent);
      assert.strictEqual(voiceHost(p).querySelectorAll('button').filter((button) => !button.disabled).length, live);
      p.j.next = null;
      change.press(p);
      await settle();
      assert.strictEqual(p.asked.length, 1);
      assert.strictEqual(p.j.sent.length, 1, 'nothing goes without a yes');
      p.yes = true;
      change.press(p);
      await settle();
      assert.ok(change.done(p), voiceHost(p).textContent);
      assert.deepStrictEqual(p.j.commits, [change.commit]);
    });

    await test(`${name}: a press while it is out sends nothing more`, async () => {
      const p = await start();
      p.holds.push((call) => call.method === 'POST');
      change.press(p);
      change.press(p);
      await settle();
      assert.strictEqual(p.writes().filter((call) => !call.settled).length, 1);
    });

    await test(`${name}: refused in the journal's words, with the card read again`, async () => {
      for (const reply of [refusal(409, 'speaker_candidate_stale_version'), refusal(403, 'pl_revoked')]) {
        const p = await start();
        p.j.next = { commit: false, reply };
        change.press(p);
        await settle();
        assert.ok(voiceHost(p).textContent.includes('no: '), voiceHost(p).textContent);
        assert.ok(voiceHost(p).querySelectorAll('button').some((button) => !button.disabled));
      }
    });

    await test(`${name}, stopped by a failure that can come after it was made: said to be unconfirmed, not refused`, async () => {
      const p = await start();
      p.j.next = { commit: false, reply: refusal(400, 'speaker_command_failed') };
      change.press(p);
      await settle();
      assert.ok(voiceHost(p).textContent.includes(unconfirmed(p)), voiceHost(p).textContent);
      assert.ok(!voiceHost(p).textContent.includes('no: '));
    });

    await test(`${name}, done in another window right before: ${change.gone ? 'told as done' : 'that is not taken for this press'}`, async () => {
      for (const reply of [noAnswer, refusal(...(change.gone || [409, 'speaker_candidate_stale_version']))]) {
        const p = await start();
        p.j.post[postOf(change)]();
        p.j.next = { commit: false, reply };
        change.press(p);
        await settle();
        const text = voiceHost(p).textContent;
        if (reply === noAnswer) assert.ok(text.includes(unconfirmed(p)), text);
        else assert.strictEqual(text.includes('no: '), !change.gone, text);
        if (change.gone && reply !== noAnswer) assert.ok(change.done(p), text);
      }
    });

    await test(`${name}, and what is there can't be read first: nothing is sent, and it says so`, async () => {
      const p = await start();
      const live = voiceHost(p).querySelectorAll('button').filter((button) => !button.disabled).length;
      const back = fail(p, `${API}/owner/status`);
      change.press(p);
      await settle();
      await wait(p);
      assert.ok(voiceHost(p).textContent.includes(notSent(p)), voiceHost(p).textContent);
      assert.strictEqual(voiceHost(p).querySelectorAll('button').filter((button) => !button.disabled).length, live);
      assert.strictEqual(p.j.sent.length, 0);
      back();
      change.press(p);
      await settle();
      assert.strictEqual(p.asked.length, 0, 'nothing was left open');
      assert.deepStrictEqual(p.j.commits, [change.commit]);
    });

    await test(`${name}, with the page left while what is there is read: it doesn't go, and a notice says so`, async () => {
      const p = await start();
      p.holds.push((call) => call.url === `${API}/owner/status`);
      change.press(p);
      await settle();
      const first = p.reads(`${API}/owner/status`).at(-1);
      p.leave();
      await settle();
      p.holds.length = 0;
      first.answer(change.before);
      await wait(p);
      assert.deepStrictEqual(p.j.sent, []);
      assert.deepStrictEqual(p.notices.map((notice) => notice.title), [notSent(p)]);
    });

    await test(`${name}, a lock while what is there is read, over again before the answer: nothing goes, and it says so`, async () => {
      const p = await start();
      p.holds.push((call) => call.url === `${API}/owner/status`);
      change.press(p);
      await settle();
      const first = p.reads(`${API}/owner/status`).at(-1);
      p.lock();
      p.unlock();
      first.answer(change.before);
      await settle();
      assert.deepStrictEqual(p.j.sent, []);
      assert.ok(voiceHost(p).textContent.includes(notSent(p)), voiceHost(p).textContent);
    });

    await test(`${name}, with the next read of the voice lost: the card stays usable, says nothing is wrong, and is drawn on return`, async () => {
      const p = await start();
      const drawn = voiceHost(p).textContent;
      const live = voiceHost(p).querySelectorAll('button').filter((button) => !button.disabled).length;
      let back = null;
      const post = p.j.post[postOf(change)];
      p.j.post[postOf(change)] = (body) => { back = fail(p, `${API}/owner/status`); return post(body); };
      change.press(p);
      await settle();
      await wait(p);
      assert.strictEqual(voiceHost(p).textContent, drawn);
      assert.strictEqual(voiceHost(p).querySelectorAll('button').filter((button) => !button.disabled).length, live);
      back();
      p.link(false);
      p.link(true);
      await pass(p);
      await wait(p);
      assert.ok(change.done(p), voiceHost(p).textContent);
      assert.deepStrictEqual(p.j.commits, [change.commit]);
    });

    await test(`${name}, with the page left before the answer: a notice only if it isn't known to be saved`, async () => {
      for (const reply of [null, noAnswer]) {
        const p = await start();
        p.holds.push((call) => call.method === 'POST');
        change.press(p);
        await settle();
        const call = p.writes()[0];
        p.leave();
        await settle();
        if (reply) call.fail(reply());
        else call.answer(p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body || {}) }));
        await settle();
        assert.strictEqual(p.notices.length, reply ? 1 : 0);
      }
    });
  }

  await test('looking for the owner\'s voice, answered or lost: the card shows what was found, with one request', async () => {
    for (const reply of [null, ...Object.values(LOST)]) {
      const j = voiceJournal(env);
      j.voice = { status: 'needs_detection', manual_tags_count: 3 };
      j.next = reply && { reply };
      const p = await open(`/app/speakers/${DAY}`, j);
      assert.ok(p.byId('spkOwnerSetAside'), voiceHost(p).textContent);
      assert.deepStrictEqual(j.commits, ['voice detect']);
      assert.strictEqual(j.sent.length, 1);
    }
  });

  await test('looking for the owner\'s voice without an answer: the card and its buttons stay under the reason', async () => {
    const j = voiceJournal(env);
    j.voice = { status: 'needs_detection', manual_tags_count: 3 };
    j.next = { commit: false, reply: noAnswer };
    const p = await open(`/app/speakers/${DAY}`, j);
    assert.ok(voiceHost(p).textContent.includes(unconfirmed(p)), voiceHost(p).textContent);
    assert.ok(p.byId('spkOwnerHelp'));
  });

  await test('looking for the owner\'s voice, asked for behind a lock: nothing goes, nothing is said, and it goes on return', async () => {
    const p = await open(`/app/speakers/${DAY}`, Object.assign(voiceJournal(env), { voice: NOT_READY }));
    const status = (call) => call.method === 'GET' && call.url.startsWith(`${API}/owner/status`);
    const held = () => p.calls.filter((call) => status(call) && !call.settled);
    p.holds.push(status);
    p.lock();
    p.unlock();
    await settle();
    p.lock();
    p.j.voice = { status: 'needs_detection', manual_tags_count: 3 };
    held()[0].answer(p.j.voice);
    await settle();
    p.unlock();
    await settle();
    assert.deepStrictEqual([p.j.sent.length, voiceHost(p).textContent.includes(notSent(p)), p.notices.length], [0, false, 0]);
    p.holds.length = 0;
    held().forEach((call) => call.answer(p.j.voice));
    await settle();
    assert.deepStrictEqual(p.j.commits, ['voice detect']);
  });

  await test('looking for the owner\'s voice, still open after a lock, on the next visit: the owner is never asked about it, and it doesn\'t go again by itself', async () => {
    const j = voiceJournal(env);
    j.voice = { status: 'needs_detection', manual_tags_count: 3 };
    j.next = { commit: false, reply: () => undefined };
    const p = await open(`/app/speakers/${DAY}`, j);
    assert.strictEqual(j.sent.length, 1);
    p.lock();
    p.unlock();
    await settle();
    p.leave();
    p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', `/app/speakers/${DAY}`);
    p.place();
    await p.mount();
    for (let i = 0; i < 6; i += 1) await pass(p, 1000);
    assert.deepStrictEqual([p.asked.length, j.sent.length, voiceHost(p).textContent.includes(notSent(p))], [0, 1, false]);
  });

  // ---- "that's me" on a statement

  const teachCard = (p) => p.q('.spk-owner-teach-card');
  async function teaching(before = NOT_READY) {
    const j = voiceJournal(env);
    j.voice = before;
    const p = await open(teach, j);
    assert.ok(teachCard(p), voiceHost(p).textContent);
    return p;
  }

  for (const [how, reply] of Object.entries({ answered: null, ...LOST })) {
    await test(`that's me, ${how}: the next statement comes, and the voice it built is shown`, async () => {
      for (const builds of [false, true]) {
        const p = await teaching();
        p.j.builds = builds;
        const taught = teachCard(p).textContent;
        p.j.next = reply && { reply };
        p.byId('spkOwnerTeachMine').click();
        await settle();
        if (builds) assert.ok(p.byId('spkOwnerRevealClose'), voiceHost(p).textContent);
        else assert.ok(teachCard(p) && teachCard(p).textContent !== taught, voiceHost(p).textContent);
        assert.strictEqual(p.j.sent.length, 1);
        assert.ok(p.j.sent[0].includes('"teach_voice":true'), 'the journal is asked to learn the voice');
        assert.strictEqual(p.j.commits.length, builds ? 2 : 1);
        assert.ok(!voiceHost(p).textContent.includes(unconfirmed(p)));
      }
    });
  }

  await test('that\'s me, no answer and nothing to show for it: the statement stays, says so, and asks before it sends again', async () => {
    const p = await teaching();
    const taught = teachCard(p).textContent;
    p.j.next = { commit: false, reply: noAnswer };
    p.byId('spkOwnerTeachMine').click();
    await settle();
    assert.strictEqual(teachCard(p).textContent, taught);
    assert.ok(voiceHost(p).textContent.includes(unconfirmed(p)));
    assert.strictEqual(p.byId('spkOwnerTeachMine').disabled, false);
    p.j.next = null;
    p.yes = true;
    p.byId('spkOwnerTeachMine').click();
    await settle();
    assert.strictEqual(p.asked.length, 1);
    assert.notStrictEqual(teachCard(p).textContent, taught);
    assert.ok(!voiceHost(p).textContent.includes(unconfirmed(p)), 'the next statement starts without the note');
  });

  await test('that\'s me, on a line that is the owner\'s already: the next statement comes', async () => {
    const p = await teaching();
    const taught = teachCard(p).textContent;
    const [first] = p.j.review(TODAY, '080000_300').sentences.filter((line) => line.has_embedding);
    ['080000_300', '090000_300', '100000_300'].forEach((key) => { p.j.lines[`${key}:${first.id}`] = 'owner'; });
    p.byId('spkOwnerTeachMine').click();
    await settle();
    assert.notStrictEqual(teachCard(p)?.textContent, taught);
    assert.ok(!voiceHost(p).textContent.includes(env.copy.SPK_OWNER_TEACH_FAILED));
  });

  await test('that\'s me, and the voice it built can\'t be read yet: the next statement comes, and the voice is shown on return', async () => {
    const p = await teaching();
    p.j.builds = true;
    const taught = teachCard(p).textContent;
    const back = fail(p, `${API}/owner/status`);
    p.byId('spkOwnerTeachMine').click();
    await settle();
    await wait(p);
    assert.notStrictEqual(teachCard(p).textContent, taught);
    assert.strictEqual(p.byId('spkOwnerTeachMine').disabled, false);
    back();
    p.link(false);
    p.link(true);
    await pass(p);
    await wait(p);
    assert.ok(p.byId('spkOwnerRevealClose'), voiceHost(p).textContent);
  });

  await test('that\'s me, and the voice couldn\'t be built from it: it says why', async () => {
    const p = await teaching();
    p.j.next = { reply: () => json(200, { success: true, status: 'assigned', owner_bootstrap_outcome: 'refused', owner_bootstrap_guidance: 'add more' }) };
    p.byId('spkOwnerTeachMine').click();
    await settle();
    assert.ok(voiceHost(p).textContent.includes('add more'));
  });

  await test('that\'s me, refused in the journal\'s words', async () => {
    const p = await teaching();
    p.j.next = { commit: false, reply: refusal(409, 'owner_line_wrong_source') };
    p.byId('spkOwnerTeachMine').click();
    await settle();
    assert.ok(voiceHost(p).textContent.includes('no: owner_line_wrong_source'));
    assert.ok(teachCard(p));
  });

  await test('that\'s me, answered after the session was paused and started again: the new session keeps its statements', async () => {
    for (const lost of [false, true]) {
      const p = await teaching();
      p.holds.push((call) => call.method === 'POST');
      p.byId('spkOwnerTeachMine').click();
      await settle();
      const text = p.q('.spk-owner-teach-text').textContent;
      // The button itself is off by now; this stands for any other way out.
      p.doc.dispatch(p.byId('spkOwnerTeachPause'), { type: 'click' });
      p.byId('spkOwnerHelp').click();
      await settle();
      const shown = teachCard(p).textContent;
      const call = p.writes()[0];
      if (lost) call.fail(noAnswer());
      else call.answer(p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body) }));
      await settle();
      assert.strictEqual(teachCard(p).textContent, shown);
      assert.strictEqual(p.notices.length, lost ? 1 : 0);
      if (lost) assert.ok(p.notices[0].message.includes(text), JSON.stringify(p.notices[0]));
    }
  });

  await test('saving the voice again, unconfirmed and then seen by the page\'s own read: the same press later saves it again', async () => {
    const p = await teaching(CONFIRMED);
    p.j.next = { late: true, reply: noAnswer };
    p.byId('spkOwnerRedoSave').click();
    await settle();
    assert.ok(voiceHost(p).textContent.includes(unconfirmed(p)), voiceHost(p).textContent);
    p.j.late.shift()();
    p.j.next = null;
    // The next statement reads the voice's status, which shows it saved.
    p.byId('spkOwnerTeachMine').click();
    await settle();
    assert.ok(p.byId('spkOwnerRevealClose'), voiceHost(p).textContent);
    p.leave();
    p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', teach);
    p.place();
    await p.mount();
    await settle();
    p.byId('spkOwnerRedoSave').click();
    await settle();
    assert.strictEqual(p.asked.length, 0);
    assert.strictEqual(p.j.commits.filter((commit) => commit === 'voice rebuild').length, 2);
  });

  await test('a statement being taught plays on when the voice\'s status is read again', async () => {
    const p = await teaching();
    const player = p.byId('spkOwnerTeachAudio');
    player.currentTime = 12;
    p.byId('spkOwnerTeachPlay').click();
    player.currentTime = 12;
    p.j.next = { commit: false, reply: noAnswer };
    p.byId('spkOwnerTeachMine').click();
    await settle();
    assert.ok(p.byId('spkOwnerTeachAudio') === player);
    assert.strictEqual(player.currentTime, 12);
  });

  // ---- the lines of a recording

  const row = (p, id) => p.q(`.spk-sentence[data-id="${id}"]`);
  const picked = (p, id) => row(p, id).querySelector('.spk-line-who').dataset.value;
  const option = (p, id, value) => row(p, id).querySelector(`.spk-line-option[data-entity-id="${value}"]`);
  // Opens a line's search and picks someone, typing the id when they aren't offered.
  const pick = (p, id, value) => {
    row(p, id).querySelector('.spk-line-who').click();
    if (!option(p, id, value)) {
      const search = row(p, id).querySelector('.spk-line-search');
      search.value = value;
      p.doc.dispatch(search, { type: 'input' });
    }
    option(p, id, value).click();
  };
  async function openRecording(p, index) {
    p.byId('spkSegmentList').querySelectorAll('.spk-segment')[index].click();
    await settle();
  }
  const LINES = {
    'saying yes to a suggested name': { id: 1, press: (p) => row(p, 1).querySelector('.spk-confirm-btn').click(), commit: 'confirmed 080000_300 1', name: 'ada' },
    'saying a line is nobody known': { id: 1, press: (p) => row(p, 1).querySelector('.spk-unknown-btn').click(), commit: 'unknown 080000_300 1', name: null },
    'correcting a line': { id: 2, ready: (p) => pick(p, 2, 'ada'), press: (p) => row(p, 2).querySelector('.spk-apply-btn').click(), commit: 'corrected 080000_300 2', name: 'ada' },
    'naming a line': { id: 3, ready: (p) => pick(p, 3, 'ada'), press: (p) => row(p, 3).querySelector('.spk-apply-btn').click(), commit: 'assigned 080000_300 3', name: 'ada' },
  };

  for (const [name, change] of Object.entries(LINES)) {
    const start = async () => {
      const p = await open(`/app/speakers/${DAY}`);
      await openRecording(p, 0);
      change.ready?.(p);
      return p;
    };
    const named = (p) => (change.name === null ? !row(p, change.id).querySelector('.spk-confirm-btn') : row(p, change.id).querySelector('.spk-sentence-speaker').textContent.includes(change.name));

    for (const [how, reply] of Object.entries({ answered: null, ...LOST })) {
      await test(`${name}, ${how}: told as done, with one request`, async () => {
        const p = await start();
        p.j.next = reply && { reply };
        change.press(p);
        await settle();
        assert.ok(named(p), row(p, change.id).textContent);
        assert.ok(!row(p, change.id).querySelector('.spk-status-error'));
        assert.ok(!picked(p, change.id), 'the pick is used up');
        assert.deepStrictEqual(p.j.commits, [change.commit]);
        assert.strictEqual(p.j.sent.length, 1);
      });
    }

    await test(`${name}, no answer and nothing to show for it: said on its line, the pick stays, and it asks before it sends again`, async () => {
      const p = await start();
      const before = picked(p, change.id);
      p.j.next = { commit: false, reply: noAnswer };
      change.press(p);
      await settle();
      assert.ok(row(p, change.id).textContent.includes(unconfirmed(p)));
      assert.strictEqual(picked(p, change.id), before);
      assert.strictEqual(row(p, change.id).querySelectorAll('button').some((button) => button.disabled), false);
      p.j.next = null;
      change.press(p);
      await settle();
      assert.strictEqual(p.asked.length, 1);
      assert.strictEqual(p.j.sent.length, 1);
      p.yes = true;
      change.press(p);
      await settle();
      assert.ok(named(p));
      assert.deepStrictEqual(p.j.commits, [change.commit]);
    });

    await test(`${name}: a press while it is out sends nothing more`, async () => {
      const p = await start();
      p.holds.push((call) => call.method === 'POST');
      change.press(p);
      assert.ok(row(p, change.id).querySelector('.spk-line-who').disabled);
      change.press(p);
      await settle();
      assert.strictEqual(p.writes().length, 1);
    });

    await test(`${name}: refused in the journal's words on its line`, async () => {
      for (const reply of [refusal(409, 'owner_line_person_unavailable'), refusal(403, 'pl_revoked')]) {
        const p = await start();
        p.j.next = { commit: false, reply };
        change.press(p);
        await settle();
        assert.ok(row(p, change.id).textContent.includes('no: '), row(p, change.id).textContent);
      }
    });

    await test(`${name}, refused because the line already says so: told as done`, async () => {
      const p = await start();
      p.j.lines[`080000_300:${change.id}`] = change.name;
      p.j.next = { commit: false, reply: refusal(409, 'owner_line_review_changed') };
      change.press(p);
      await settle();
      assert.ok(named(p));
      assert.ok(!row(p, change.id).querySelector('.spk-status-error'));
    });

    await test(`${name}, with another recording open when the answer comes: nothing is said on its line of the same number`, async () => {
      for (const lost of [false, true]) {
        const p = await start();
        p.holds.push((call) => call.method === 'POST');
        change.press(p);
        await settle();
        await openRecording(p, 1);
        const drawn = p.byId('spkSentences').innerHTML;
        const call = p.writes()[0];
        if (lost) call.fail(noAnswer());
        else call.answer(p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body) }));
        await settle();
        assert.strictEqual(p.byId('spkSentences').innerHTML, drawn);
        assert.strictEqual(p.notices.length, lost ? 1 : 0);
        if (lost) assert.ok(p.notices[0].message.includes('of 080000_300'), JSON.stringify(p.notices[0]));
      }
    });
  }

  await test('a change to one line keeps the picks on the others, what they said, and the sound', async () => {
    const p = await open(`/app/speakers/${DAY}`);
    await openRecording(p, 0);
    const player = p.byId('spkAudio');
    player.play();
    player.currentTime = 3;
    player.playbackRate = 1.5;
    pick(p, 3, 'ada');
    p.j.next = { commit: false, reply: noAnswer };
    pick(p, 2, 'ada');
    row(p, 2).querySelector('.spk-apply-btn').click();
    await settle();
    p.j.next = null;
    row(p, 1).querySelector('.spk-confirm-btn').click();
    await settle();
    assert.strictEqual(picked(p, 3), 'ada');
    assert.strictEqual(row(p, 3).querySelector('.spk-apply-btn').style.display, '');
    assert.ok(row(p, 2).textContent.includes(unconfirmed(p)));
    assert.ok(p.byId('spkAudio') === player);
    assert.strictEqual(player.paused, false);
    assert.strictEqual(player.currentTime, 3);
    assert.ok(row(p, 2).classList.contains('spk-playing'), 'the line being heard is still marked');
    await openRecording(p, 1);
    assert.ok(!picked(p, 3), 'a pick stays with its recording');
  });

  await test('a line\'s change, unconfirmed and then seen by the page\'s own read: the same press later goes without a question', async () => {
    const p = await open(`/app/speakers/${DAY}`);
    await openRecording(p, 0);
    const correct = async () => {
      pick(p, 2, 'ada');
      row(p, 2).querySelector('.spk-apply-btn').click();
      await settle();
    };
    const readAgain = async () => {
      row(p, 1).querySelector('.spk-confirm-btn').click();
      await settle();
    };
    p.j.next = { late: true, reply: noAnswer };
    await correct();
    p.j.late.shift()();
    p.j.next = null;
    await readAgain();
    // Another window puts it back.
    p.j.lines['080000_300:2'] = 'bo';
    await correct();
    assert.strictEqual(p.asked.length, 0);
    assert.strictEqual(p.j.commits.filter((commit) => commit === 'corrected 080000_300 2').length, 2);
  });

  await test('a name picked and not applied stays over a move inside the day and Back, also with a new build out', async () => {
    const j = voiceJournal(env);
    j.voice = { status: 'low_quality', manual_tags_count: 3 };
    const p = await open(`/app/speakers/${TODAY}`, j);
    await openRecording(p, 0);
    pick(p, 3, 'ada');
    p.buildChanged = true;
    const { href } = p.location;
    p.byId('spkOwnerHelp').click();
    await settle();
    assert.strictEqual(p.location.hash, '#owner-teach');
    assert.strictEqual(picked(p, 3), 'ada');
    p.window.history.back();
    await settle();
    assert.strictEqual(p.location.href, href);
    assert.deepStrictEqual([...p.loads], []);
    assert.strictEqual(picked(p, 3), 'ada');
  });

  await test('while another source loads, no line of the last one can be changed', async () => {
    const j = voiceJournal(env);
    const answers = j.answers;
    j.answers = (url, opts) => {
      const value = answers(url, opts);
      if (new URL(url, ORIGIN).pathname.startsWith(`${API}/segments/`)) value.segments.forEach((seg) => { seg.sources = ['audio', 'mic_audio']; });
      return value;
    };
    const p = await open(`/app/speakers/${DAY}`, j);
    await openRecording(p, 0);
    p.holds.push((call) => call.url.includes('/mic_audio'));
    p.doc.querySelectorAll('.spk-source-tab').find((tab) => tab.dataset.source === 'mic_audio').click();
    await settle();
    assert.ok(!p.q('.spk-sentence'));
  });

  // ---- looking for voices, and a saved sample

  await test('looking for new voices, answered or lost: what is found is shown, and only the reply says that it looked', async () => {
    for (const [how, reply] of Object.entries({ answered: null, ...LOST })) {
      const j = voiceJournal(env);
      j.found = [{ cluster_id: 'c9', size: 3, segment_count: 2, samples: [] }];
      const p = await open('/app/speakers/', j);
      j.next = reply && { reply };
      p.byId('spkDiscoveryScan').click();
      await settle();
      assert.ok(card(p, 'c9'), how);
      assert.strictEqual(p.byId('spkOverviewDiscoveryNotice').textContent.includes(unconfirmed(p)), Boolean(reply), how);
      assert.strictEqual(j.sent.length, 1);
      assert.strictEqual(p.byId('spkDiscoveryScan').disabled, false);
    }
  });

  await test('looking for new voices without an answer, and nothing new: said to be unconfirmed, with the list kept', async () => {
    const p = await open('/app/speakers/');
    p.j.next = { commit: false, reply: noAnswer };
    p.byId('spkDiscoveryScan').click();
    await settle();
    assert.ok(p.byId('spkOverviewDiscoveryNotice').textContent.includes(unconfirmed(p)));
    assert.ok(card(p, 'c1'));
    p.j.next = null;
    p.byId('spkDiscoveryScan').click();
    await settle();
    assert.strictEqual(p.asked.length, 1);
    assert.strictEqual(p.j.sent.length, 1);
  });

  await test('looking for new voices, answered after it was given up on: what it found is shown, or why it didn\'t', async () => {
    for (const refused of [false, true]) {
      const p = await open('/app/speakers/');
      p.j.found = [{ cluster_id: 'c9', size: 3, segment_count: 2, samples: [] }];
      p.holds.push((call) => call.method === 'POST');
      p.byId('spkDiscoveryScan').click();
      await settle();
      await pass(p, 299000);
      assert.strictEqual(p.byId('spkDiscoveryScan').disabled, true, 'it can take minutes');
      await pass(p, 2000);
      assert.ok(p.byId('spkOverviewDiscoveryNotice').textContent.includes(unconfirmed(p)));
      const call = p.writes()[0];
      if (refused) call.answer({ error: 'no', reason_code: 'speaker_owner_identity_invalid' }, 409);
      else call.answer(p.j.answers(call.url, { method: 'POST' }));
      await settle();
      assert.strictEqual(Boolean(card(p, 'c9')), !refused);
      const said = p.byId('spkOverviewDiscoveryNotice').textContent;
      assert.ok(!said.includes(unconfirmed(p)), said);
      assert.strictEqual(Boolean(said), refused);
    }
  });

  async function openSamples(samples = ['s1', 's2'], prepare = () => {}) {
    const j = voiceJournal(env);
    j.samples = samples;
    prepare(j);
    const p = await open('/app/speakers/', j);
    p.q('[data-spk-listen]').click();
    await settle();
    return p;
  }
  async function removeSample(p) {
    p.q('[data-spk-ask-remove]').click();
    await settle();
    p.q('[data-spk-confirm-remove]').click();
    await settle();
  }

  // The question about one sample is confirmed, and the owner does something else.
  const MOVES_ON = {
    'the next sample': (p) => p.q('[data-spk-step][data-dir="1"]').click(),
    'the next sample asked about': (p) => { p.q('[data-spk-step][data-dir="1"]').click(); p.q('[data-spk-ask-remove]').click(); },
    'the voice closed': (p) => p.q('[data-spk-listen]').click(),
    'the voice closed and opened again': (p) => { p.q('[data-spk-listen]').click(); p.q('[data-spk-listen]').click(); },
    'the voice filtered away': (p) => { p.byId('spkKnownFilter').value = 'zz'; p.doc.dispatch(p.byId('spkKnownFilter'), { type: 'input' }); },
  };
  for (const [how, move] of Object.entries(MOVES_ON)) {
    await test(`removing a voice sample, not answered, and ${how} by then: a notice names the voice`, async () => {
      const p = await openSamples();
      p.holds.push((call) => call.method === 'POST');
      await removeSample(p);
      move(p);
      p.holds.length = 0;
      p.writes().at(-1).answer({ error: 'x' }, 500);
      await settle();
      assert.deepStrictEqual(p.notices.map((notice) => [notice.title, notice.message]), [[unconfirmed(p), 'Ada']]);
      assert.ok(!p.byId('spkKnownVoices').textContent.includes(unconfirmed(p)));
    });
  }

  await test('removing a voice sample the journal still has after it answered, and the owner at the next one by then: a notice says so', async () => {
    const p = await openSamples();
    p.holds.push((call) => call.method === 'POST');
    await removeSample(p);
    MOVES_ON['the next sample'](p);
    p.holds.length = 0;
    p.writes().at(-1).answer({ removed: 0 });
    await settle();
    assert.deepStrictEqual(p.notices.map((notice) => [notice.title, notice.message]), [[say(p, 'journal.window.entities.copy.voice.changed'), 'Ada']]);
  });

  await test('removing a voice sample, not answered: told under its question, and in no notice', async () => {
    const p = await openSamples();
    p.j.next = { commit: false, reply: noAnswer };
    await removeSample(p);
    assert.ok(p.byId('spkKnownVoices').textContent.includes(unconfirmed(p)));
    assert.strictEqual(p.notices.length, 0);
  });

  await test('removing a voice sample, and the owner at the next one by then: that one stays, with its question and the right count', async () => {
    const p = await openSamples(['s1', 's2', 's3']);
    p.holds.push((call) => call.method === 'POST');
    await removeSample(p);
    p.q('[data-spk-step][data-dir="1"]').click();
    p.q('[data-spk-play]').click();
    p.q('[data-spk-ask-remove]').click();
    p.holds.length = 0;
    const call = p.writes().at(-1);
    call.answer(p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body) }));
    await settle();
    const text = () => p.byId('spkKnownVoices').textContent;
    const at = (current, total) => say(p, 'journal.window.speakers.known.sample.counter', [['current', String(current)], ['total', String(total)]]);
    assert.ok(text().includes('said s2') && text().includes(at(1, 2)), text());
    assert.strictEqual(p.q('[data-spk-confirm-remove]')?.disabled, false);
    assert.strictEqual(p.sounds.at(-1).paused, false);
    p.q('[data-spk-confirm-remove]').click();
    await settle();
    assert.deepStrictEqual(p.j.samples, ['s3']);
    assert.ok(text().includes('said s3') && text().includes(at(1, 1)), text());
  });

  await test('removing the last sample of a voice, and another voice open by then: that one stays open', async () => {
    const p = await openSamples(['s1'], (j) => {
      const known = j.get[`${API}/speakers/known`];
      j.get[`${API}/speakers/known`] = () => ({ speakers: [...known().speakers, { entity_id: 'bo', name: 'Bo', embedding_count: 1, segment_count: 1 }] });
      j.get['/app/entities/api/journal/entity/bo/voice-samples'] = () => ({ items: [{ key: 'b1', text: 'said b1', audio_url: '/b/1', offset_s: 0, end_s: 2 }], total: 1, cursor: null });
    });
    p.holds.push((call) => call.method === 'POST');
    await removeSample(p);
    p.q('[data-spk-listen="bo"]').click();
    await settle();
    p.holds.length = 0;
    const call = p.writes().at(-1);
    call.answer(p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body) }));
    await settle();
    assert.deepStrictEqual(p.j.samples, []);
    assert.strictEqual(p.q('[data-spk-listen="bo"]').getAttribute('aria-expanded'), 'true');
    assert.ok(p.byId('spkKnownVoices').textContent.includes('said b1'));
  });

  await test('what the view needs before it is opened: the state too, but for a step from one day to another', async () => {
    const DAYS = [`/app/speakers/${DAY}`, '/app/speakers/20261111'];
    for (const [from, to, state] of [['/app/speakers/', DAYS[0], true], [DAYS[0], '/app/speakers/', true], [DAYS[0], DAYS[1], false], [DAYS[0], `${DAYS[1]}?speaker=ada`, true]]) {
      const j = voiceJournal(env);
      const p = makePage(env, from, { answers: j.answers });
      const { register } = p.window.SolViews;
      let view;
      p.window.SolViews.register = (name, definition) => { view = definition; return register(name, definition); };
      p.place();
      p.loadScripts();
      await p.mount();
      await settle();
      const named = [];
      await view.needs(p.window.SolViews.routeOf(new URL(to, ORIGIN)), async (url) => { named.push(url); return j.answers(url); });
      assert.strictEqual(named.some((url) => url.startsWith(`${API}/state`)), state, `${from} to ${to}`);
    }
  });

  await test('removing a voice sample, answered or lost: it is gone, with one request', async () => {
    for (const [how, reply] of Object.entries({ answered: null, ...LOST })) {
      const p = await openSamples();
      p.j.next = reply && { reply };
      await removeSample(p);
      assert.ok(!p.byId('spkKnownVoices').textContent.includes('said s1'), how);
      assert.ok(p.byId('spkKnownVoices').textContent.includes('said s2'), how);
      assert.deepStrictEqual(p.j.commits, ['remove s1']);
      assert.strictEqual(p.j.sent.length, 1);
    }
  });

  await test('removing a voice sample without an answer: it stays, and says so', async () => {
    const p = await openSamples();
    p.j.next = { commit: false, reply: noAnswer };
    await removeSample(p);
    assert.ok(p.byId('spkKnownVoices').textContent.includes('said s1'));
    assert.ok(p.byId('spkKnownVoices').textContent.includes(unconfirmed(p)));
  });

  await test('a sample that plays goes on, with its button, when the list is drawn again', async () => {
    const p = await openSamples();
    p.q('[data-spk-play]').click();
    const [audio] = p.sounds;
    p.byId('spkKnownFilter').value = 'ad';
    p.doc.dispatch(p.byId('spkKnownFilter'), { type: 'input' });
    await settle();
    assert.strictEqual(audio.paused, false);
    assert.ok(p.q('[data-spk-play]').classList.contains('is-playing'));
    p.q('[data-spk-play]').click();
    assert.strictEqual(audio.paused, true);
  });

  // ---- reads that are lost

  const RELABEL = { ...CONFIRMED, relabel: { kind: 'relabel', state: 'running', completed: 1, total: 9 } };

  await test('the overview: a missed read of the update\'s progress keeps the card, and the next one goes on', async () => {
    const j = voiceJournal(env);
    j.voice = RELABEL;
    const p = await open('/app/speakers/', j);
    const drawn = voiceHost(p).textContent;
    const back = fail(p, `${API}/owner/status`);
    await pass(p, 5000);
    await wait(p);
    assert.strictEqual(voiceHost(p).textContent, drawn);
    back();
    j.voice = { ...RELABEL, relabel: { ...RELABEL.relabel, completed: 7 } };
    await wait(p);
    await wait(p);
    assert.notStrictEqual(voiceHost(p).textContent, drawn, 'the progress moves on');
    j.voice = CONFIRMED;
    await wait(p);
    const reads = p.reads(`${API}/owner/status`).length;
    await pass(p, 60000);
    assert.strictEqual(p.reads(`${API}/owner/status`).length, reads, 'and it ends once the update is done');
  });

  await test('the overview: progress read again leaves the open question alone', async () => {
    const j = voiceJournal(env);
    j.voice = RELABEL;
    const p = await open('/app/speakers/', j);
    p.byId('spkOwnerUndo').click();
    await settle();
    const question = p.q('.spk-owner-undo-confirm');
    p.byId('spkOwnerUndoConfirm').focus();
    // The rest of the status can change under the question too.
    j.voice = { ...RELABEL, manual_tags_count: 31, relabel: { ...RELABEL.relabel, completed: 7 } };
    await pass(p, 5000);
    assert.ok(p.q('.spk-owner-undo-confirm') === question);
    assert.strictEqual(p.doc.activeElement.id, 'spkOwnerUndoConfirm');
    p.byId('spkOwnerUndoCancel').click();
    await settle();
    assert.ok(!p.q('.spk-owner-undo-confirm') && p.byId('spkOwnerUndo'));
  });

  await test('the overview: reads that are lost with something drawn keep it, and are made again on return', async () => {
    const p = await openSamples();
    const { byId } = p;
    const quality = byId('spkOverviewQuality').innerHTML;
    const known = byId('spkKnownVoices').innerHTML;
    const back = fail(p, `${API}/quality`, `${API}/speakers/known`);
    p.byId('spkKnownSort').value = 'name';
    p.doc.dispatch(p.byId('spkKnownSort'), { type: 'change' });
    p.byId('spkOwnerUndo').click();
    p.byId('spkOwnerUndoConfirm').click();
    await settle();
    await wait(p);
    assert.strictEqual(byId('spkOverviewQuality').innerHTML, quality);
    assert.strictEqual(byId('spkKnownVoices').innerHTML, known);
    back();
    p.link(false);
    const reads = p.reads(`${API}/speakers/known`).length;
    p.link(true);
    await pass(p, 1000);
    await pass(p, 1000);
    assert.strictEqual(p.reads(`${API}/speakers/known`).length, reads + 1);
  });

  await test('an older read of the voice doesn\'t cover a newer one', async () => {
    const j = voiceJournal(env);
    j.voice = RELABEL;
    const p = await open('/app/speakers/', j);
    p.holds.push((call) => call.url === `${API}/owner/status`);
    await pass(p, 5000);
    const older = p.reads(`${API}/owner/status`).at(-1);
    p.holds.length = 0;
    p.byId('spkOwnerUndo').click();
    j.next = { reply: noAnswer };
    p.byId('spkOwnerUndoConfirm').click();
    await settle();
    assert.ok(!p.byId('spkOwnerConfirmedActions'), voiceHost(p).textContent);
    older.answer(RELABEL);
    await settle();
    assert.ok(!p.byId('spkOwnerConfirmedActions'));
  });

  await test('a day: a missed read while a removed voice clears keeps the card, and the next one goes on', async () => {
    const j = voiceJournal(env);
    j.voice = { status: 'none', relabel: { kind: 'undo', state: 'running', completed: 1, total: 9 }, segments_with_embeddings: 3 };
    const p = await open(`/app/speakers/${DAY}`, j);
    const drawn = voiceHost(p).textContent;
    const back = fail(p, `${API}/owner/status`);
    await pass(p, 5000);
    await wait(p);
    assert.strictEqual(voiceHost(p).textContent, drawn);
    back();
    j.voice = NOT_READY;
    await wait(p);
    await wait(p);
    assert.ok(p.byId('spkOwnerHelp') && !p.byId('spkOwnerHelp').disabled, voiceHost(p).textContent);
    const reads = p.reads(`${API}/owner/status`).length;
    await pass(p, 60000);
    assert.strictEqual(p.reads(`${API}/owner/status`).length, reads);
  });

  await test('progress isn\'t read while the link is down, and once when it returns', async () => {
    for (const [address, voice] of [
      ['/app/speakers/', RELABEL],
      [`/app/speakers/${DAY}`, { status: 'none', relabel: { kind: 'undo', state: 'running', completed: 1, total: 9 }, segments_with_embeddings: 3 }],
    ]) {
      const j = voiceJournal(env);
      j.voice = voice;
      const p = await open(address, j);
      p.link(false);
      const reads = p.reads(`${API}/owner/status`).length;
      await pass(p, 60000);
      assert.strictEqual(p.reads(`${API}/owner/status`).length, reads, address);
      p.link(true);
      await pass(p);
      await pass(p, 1000);
      assert.strictEqual(p.reads(`${API}/owner/status`).length, reads + 1, address);
    }
  });

  await test('a line whose change is out takes no other answer: its open search closes', async () => {
    const p = await open(`/app/speakers/${DAY}`);
    await openRecording(p, 0);
    row(p, 1).querySelector('.spk-line-who').click();
    assert.ok(row(p, 1).querySelector('.spk-line-search'));
    row(p, 1).querySelector('.spk-confirm-btn').click();
    assert.ok(!row(p, 1).querySelector('.spk-line-search'));
    await settle();
    assert.ok(!row(p, 1).querySelector('.spk-line-search') && !picked(p, 1), 'nor does it open again on the saved line');
  });

  await test('a day: voices that are read again stay when the read is lost', async () => {
    const p = await open(`/app/speakers/${DAY}`);
    await openRecording(p, 0);
    const banner = p.byId('spkDiscoveryBanner').textContent;
    assert.ok(banner);
    fail(p, `${API}/discovery/cache`);
    const reads = p.calls.length;
    pick(p, 3, 'owner');
    row(p, 3).querySelector('.spk-apply-btn').click();
    await settle();
    assert.strictEqual(p.byId('spkDiscoveryBanner').textContent, banner);
    await wait(p);
    const urls = p.calls.slice(reads).map((call) => call.url).join();
    assert.ok(urls.includes('/discovery/cache'), urls);
    assert.strictEqual(p.byId('spkDiscoveryBanner').textContent, banner);
  });

  await test('what is read behind the sheet and a voice\'s samples, lost: asked again on return', async () => {
    const back = async (p, lost) => {
      p.link(false);
      lost.forEach((restore) => restore());
      p.link(true);
      await wait(p);
    };
    const facts = `${API}/discovery/cluster/c1/presence`;
    const p = await open('/app/speakers/');
    p.j.get[facts] = noAnswer;
    await openVoice(p, 'c1');
    await wait(p);
    assert.ok(p.q('.spk-who-retry'));
    await back(p, [() => { delete p.j.get[facts]; }]);
    assert.strictEqual(p.q('.spk-who-person-action')?.textContent, 'Near c1');
    const restore = fail(p, `${API}/people/search`);
    const input = p.q('.spk-who-search-input');
    input.value = 'Gra';
    p.doc.dispatch(input, { type: 'input' });
    await wait(p);
    assert.ok(p.q('.spk-who-search-retry'));
    await back(p, [restore]);
    assert.ok(!p.q('.spk-who-search-retry') && sheet(p).textContent.includes('Grace Ito'), sheet(p).textContent);
    assert.strictEqual(input.value, 'Gra');

    const j = voiceJournal(env);
    j.samples = ['s1'];
    const known = await open('/app/speakers/', j);
    const samples = fail(known, '/app/entities/api/journal/entity/ada/voice-samples');
    known.q('[data-spk-listen]').click();
    await wait(known);
    assert.ok(!known.byId('spkKnownVoices').textContent.includes('said s1'));
    await back(known, [samples]);
    assert.ok(known.byId('spkKnownVoices').textContent.includes('said s1'), known.byId('spkKnownVoices').textContent);
  });

  await test('a first read of a recording that fails says so in every language', async () => {
    // The word for loading is the page's language, not always English.
    const j = voiceJournal(env);
    j.review = () => { throw new TypeError('Failed to fetch'); };
    const p = await open(`/app/speakers/${DAY}`, j);
    const { renderHtml } = p.window.JournalI18n;
    p.window.JournalI18n = {
      ...p.window.JournalI18n,
      renderHtml: (id, args) => (id === 'journal.window.speakers.visible.text.loading' ? 'wird geladen…' : renderHtml(id, args)),
    };
    await openRecording(p, 0);
    assert.strictEqual(p.byId('spkSentences').textContent, 'wird geladen…');
    await wait(p);
    assert.ok(p.byId('spkSentences').querySelector('.surface-state--error'));
  });

  // ---- a lock over the page, and the one read after it

  // Every address read between the unlock and when the page has settled.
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
  const LISTS = {
    overview: [`${API}/owner/status`, `${API}/speakers/known`, `${API}/quality`, `${API}/discovery/cache`, `${API}/grid`],
    day: [`${API}/segments/${DAY}`, `${API}/owner/status`],
    today: [`${API}/segments/${TODAY}`, `${API}/owner/status`],
  };
  const readOnce = (urls, wanted) => {
    assert.deepStrictEqual(urls.filter((url, i) => urls.indexOf(url) !== i), [], 'nothing is read twice');
    wanted.forEach((main) => assert.ok(urls.some((url) => url.startsWith(main)), `${main} is read: ${urls.join(' ')}`));
  };
  const doubted = (p) => p.doc.body.textContent.includes(unconfirmed(p)) || p.notices.some((notice) => notice.title === unconfirmed(p));

  // Each change, as far as its press, with what is there once it is told. One
  // that is `unproven` stays unconfirmed: no read can speak for it.
  const LOCKED = {
    ...Object.fromEntries(Object.entries(SHEET).map(([name, change]) => [name, {
      reads: LISTS.overview,
      start: async () => {
        const p = await open('/app/speakers/');
        await openVoice(p, 'c1');
        await change.ready(p);
        return p;
      },
      press: change.press, commit: change.commit, unproven: change.unproven,
      done: change.unproven ? (p) => !card(p, 'c1') && sheet(p).textContent.includes(unconfirmed(p)) : change.done,
    }])),
    ...Object.fromEntries(Object.entries(VOICE).map(([name, change]) => [name, {
      reads: change.at === '/app/speakers/' ? LISTS.overview : change.at === teach ? LISTS.today : LISTS.day,
      start: async () => {
        const j = voiceJournal(env);
        j.voice = change.before;
        const p = await open(change.at, j);
        await change.ready?.(p);
        return p;
      },
      press: change.press, commit: change.commit, done: change.done,
    }])),
    ...Object.fromEntries(Object.entries(LINES).map(([name, change]) => [name, {
      reads: [...LISTS.day, `${API}/review/${DAY}/`],
      start: async () => {
        const p = await open(`/app/speakers/${DAY}`);
        await openRecording(p, 0);
        change.ready?.(p);
        return p;
      },
      press: change.press, commit: change.commit,
      done: (p) => (change.name === null ? !row(p, change.id).querySelector('.spk-confirm-btn') : row(p, change.id).querySelector('.spk-sentence-speaker').textContent.includes(change.name))
        && !picked(p, change.id),
    }])),
    'that\'s me': {
      reads: LISTS.today, start: () => teaching(), press: press('#spkOwnerTeachMine'), commit: 'taught 090000_300 3',
      done: (p) => teachCard(p) && !p.q('.spk-owner-teach-text').textContent.includes(p.said),
      ready: (p) => { p.said = p.q('.spk-owner-teach-text').textContent; },
    },
    'looking for the owner\'s voice': {
      reads: [`${API}/segments/${DAY}`], commit: 'voice detect',
      start: async (next) => {
        const j = voiceJournal(env);
        j.voice = { status: 'needs_detection', manual_tags_count: 3 };
        j.next = next;
        return open(`/app/speakers/${DAY}`, j);
      },
      press: () => {}, done: (p) => p.byId('spkOwnerSetAside'),
    },
    'looking for new voices': {
      reads: LISTS.overview, commit: 'scan', unproven: true,
      start: async () => {
        const p = await open('/app/speakers/');
        p.j.found = [{ cluster_id: 'c9', size: 3, segment_count: 2, samples: [] }];
        return p;
      },
      press: press('#spkDiscoveryScan'), done: (p) => card(p, 'c9') && p.byId('spkOverviewDiscoveryNotice').textContent.includes(unconfirmed(p)),
    },
    'removing a voice sample': {
      reads: LISTS.overview, commit: 'remove s1',
      start: async () => {
        const p = await openSamples();
        p.q('[data-spk-ask-remove]').click();
        await settle();
        return p;
      },
      press: press('[data-spk-confirm-remove]'), done: (p) => p.byId('spkKnownVoices').textContent.includes('said s2') && !p.byId('spkKnownVoices').textContent.includes('said s1'),
    },
  };

  for (const [name, change] of Object.entries(LOCKED)) {
    const out = async (next) => {
      const p = await change.start(next);
      change.ready?.(p);
      p.j.next = next;
      change.press(p);
      await settle();
      return p;
    };
    for (const [how, behind] of Object.entries({
      'its answer never comes': () => {},
      'answered behind the lock': (p) => p.writes().at(-1).answer({ success: true, status: 'ok' }),
    })) {
      await test(`${name}, a lock while it is out, made and ${how}: nothing is told behind it, then the page is read once and shows it`, async () => {
        const p = await out({ reply: () => undefined });
        const urls = await locked(p, async () => {
          const drawn = p.doc.body.textContent;
          behind(p);
          await settle();
          assert.ok(p.doc.body.textContent === drawn, 'nothing is drawn behind it');
        });
        readOnce(urls, change.reads);
        assert.ok(change.done(p), p.doc.body.textContent.slice(0, 600));
        assert.strictEqual(doubted(p), Boolean(change.unproven));
        assert.deepStrictEqual([p.j.commits, p.j.sent.length, p.notices.length], [[change.commit], 1, 0]);
        assert.strictEqual(p.asked.length, 0);
      });
    }

    await test(`${name}, a lock while it is out, made only after the unlock: nobody can tell, its late answer tells nothing, and the next return shows it`, async () => {
      const p = await out({ late: true, reply: () => undefined });
      readOnce(await locked(p), change.reads);
      assert.ok(doubted(p));
      assert.ok(!change.done(p));
      const drawn = p.doc.body.textContent;
      p.j.late.shift()();
      p.writes().at(-1).answer({ success: true, status: 'ok' });
      await settle();
      assert.ok(p.doc.body.textContent === drawn, 'its late answer tells nothing');
      p.j.next = null;
      readOnce(await locked(p), change.reads);
      assert.ok(change.done(p), p.doc.body.textContent.slice(0, 600));
      assert.strictEqual(doubted(p), Boolean(change.unproven));
      assert.deepStrictEqual([p.j.commits, p.j.sent.length], [[change.commit], 1]);
    });
  }

  await test('a name told in a notice as unconfirmed, and then seen on a return: the notice goes, and the voice leaves the list', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.j.next = { late: true, reply: () => undefined };
    p.q('.spk-who-confirm').click();
    await settle();
    await closeSheet(p);
    p.writes()[0].fail(noAnswer());
    await settle();
    assert.deepStrictEqual(p.notices.map((notice) => notice.title), [unconfirmed(p)]);
    p.j.late.shift()();
    readOnce(await locked(p), LISTS.overview);
    assert.strictEqual(p.notices.length, 0);
    assert.ok(!card(p, 'c1') && card(p, 'c2'));
  });

  await test('the owner steps to another day while a line\'s change is out: how it ended is told in a notice, until a return shows it', async () => {
    const p = await LOCKED['correcting a line'].start();
    p.j.next = { late: true, reply: () => undefined };
    LOCKED['correcting a line'].press(p);
    await settle();
    p.window.solRouter.navigate(`/app/speakers/${TODAY}`);
    await settle();
    const drawn = p.byId('spkSegmentList').textContent;
    p.writes()[0].fail(noAnswer());
    await settle();
    assert.deepStrictEqual(p.notices.map((notice) => notice.title), [unconfirmed(p)]);
    p.j.late.shift()();
    readOnce(await locked(p), LISTS.today);
    assert.strictEqual(p.notices.length, 0);
    assert.strictEqual(p.byId('spkSegmentList').textContent, drawn);
  });

  await test('a change of the voice on the overview, unconfirmed and then seen on a return: the same press later is a new change', async () => {
    const change = LOCKED['the overview, not now'];
    const p = await change.start();
    p.j.next = { late: true, reply: noAnswer };
    change.press(p);
    await settle();
    p.j.late.shift()();
    p.j.next = null;
    const back = async () => {
      p.link(false);
      p.link(true);
      for (let i = 0; i < 3; i += 1) await pass(p, 1000);
    };
    await back();
    assert.ok(change.done(p));
    p.j.voice = CANDIDATE;
    await back();
    change.press(p);
    await settle();
    assert.deepStrictEqual([p.asked.length, p.j.commits], [0, [change.commit, change.commit]]);
  });

  await test('a lock with nothing out: what the page shows is read once and is current, and the next press works', async () => {
    const j = voiceJournal(env);
    j.samples = ['s1'];
    j.voice = CANDIDATE;
    const p = await open('/app/speakers/', j);
    readOnce(await locked(p, () => {
      j.clusters = [{ cluster_id: 'c9', size: 3, segment_count: 2, samples: [] }, ...j.clusters];
      j.voice = NOT_READY;
      j.samples = [];
    }), LISTS.overview);
    assert.ok(card(p, 'c9') && p.byId('spkBuildOwner') && !p.q('[data-spk-listen]'));
    p.byId('spkBuildOwner').click();
    await settle();
    assert.deepStrictEqual([p.asked.length, p.j.commits, p.notices.length], [0, ['voice build'], 0]);

    const day = await open(`/app/speakers/${DAY}`);
    await openRecording(day, 0);
    readOnce(await locked(day, () => {
      day.j.lines['080000_300:2'] = 'ada';
      day.j.clusters = [];
    }), [...LISTS.day, `${API}/review/${DAY}/`, `${API}/discovery/cache`]);
    assert.ok(row(day, 2).querySelector('.spk-sentence-speaker').textContent.includes('ada'));
    assert.ok(day.byId('spkSpeakers').textContent.includes('ada'), 'the people named are the ones on the lines now');
    assert.ok(!day.byId('spkDiscoveryBanner').querySelector('.spk-who-trigger'));
    LINES['saying yes to a suggested name'].press(day);
    await settle();
    assert.deepStrictEqual([day.asked.length, day.j.commits], [0, ['confirmed 080000_300 1']]);
  });

  await test('a lock over the sheet: what is typed, found and pressed there stays, also when the voice changed meanwhile', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    const input = p.q('.spk-who-search-input');
    input.value = 'Gra';
    p.doc.dispatch(input, { type: 'input' });
    await pass(p, 150);
    input.focus();
    const people = `${API}/discovery/cluster/c1/presence`;
    const facts = p.j.answers(people);
    readOnce(await locked(p, () => {
      p.j.get[people] = () => ({ ...facts, facts: { ...facts.facts, conversation_count: 7 } });
    }), [...LISTS.overview, people]);
    assert.ok(p.q('.spk-who-search-input') === input && p.doc.activeElement === input);
    assert.strictEqual(input.value, 'Gra');
    p.q('.spk-who-search-results .spk-who-person-action').click();
    readOnce(await locked(p), LISTS.overview);
    p.q('.spk-who-confirm').click();
    await settle();
    assert.deepStrictEqual(p.j.commits, ['name c1']);
    readOnce(await locked(p), LISTS.overview);
    assert.ok(p.q('.spk-who-undo'), 'what was done stays told');

    const q = await open('/app/speakers/');
    await openVoice(q, 'c1');
    q.q('.spk-who-exit-off-list').focus();
    await locked(q, () => { q.j.get[people] = () => ({ facts: { ...facts.facts, conversation_count: 7 }, candidates: { co_presence: [{ entity_id: 'cy', name: 'Cy' }] } }); });
    assert.strictEqual(q.q('.spk-who-person-action').textContent, 'Cy');
    assert.ok(q.doc.activeElement === q.q('.spk-who-exit-off-list'), 'the focus stays on its button');
    fail(q, people);
    await locked(q);
    await wait(q);
    assert.strictEqual(q.q('.spk-who-person-action')?.textContent, 'Cy', 'a read that is lost takes nothing away');
    await closeSheet(q);
    assert.strictEqual(q.q('.spk-who-backdrop').hidden, true);
  });

  // ---- the voice on screen, and its number

  const changed = (p) => say(p, 'journal.window.speakers.who.voice.changed');
  // The journal has looked again: 'c1' is another voice's number, and the voice
  // that had it is 'c2'.
  const renumber = (j) => { j.clusters = [cluster('c1', 'yara'), cluster('c2', 'c1')]; };
  const named = (p) => p.j.operations.filter((op) => op.status === 'committed').map((op) => `${whose(op.cluster)} is ${op.result.entity_id}`);
  const typeName = async (p, text) => {
    const input = p.q('.spk-who-search-input');
    input.value = text;
    p.doc.dispatch(input, { type: 'input' });
    await pass(p, 150);
  };
  const pickFound = async (p) => {
    await typeName(p, 'Gra');
    p.q('.spk-who-search-results .spk-who-person-action').click();
    await settle();
  };
  const answer = async (p, call) => {
    const reply = p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body) });
    if (reply instanceof Response) call.answer(await reply.json(), reply.status);
    else call.answer(reply);
    await settle();
  };

  const STATES = {
    'while it reads': (p) => { p.holds.push((call) => call.url.endsWith('/presence')); },
    'with its choices': () => {},
    'with a name typed': (p) => typeName(p, 'Gra'),
    'with a person picked': pickPerson,
    'when it could not be read': (p) => { p.holds.push((call) => call.url.endsWith('/presence') && call.answer({ error: 'boom' }, 500)); },
  };
  for (const [state, ready] of Object.entries(STATES)) {
    for (const [address, trigger] of [
      ['/app/speakers/', (p) => card(p, 'c1').querySelector('.spk-who-trigger')],
      [`/app/speakers/${DAY}`, (p) => p.byId('spkDiscoveryBanner').querySelector('.spk-who-trigger')],
    ]) {
      await test(`${address}: closing the sheet ${state} sends nothing and keeps the voice in the list`, async () => {
        const p = await open(address);
        const early = /reads|read$/.test(state);
        if (early) ready(p);
        trigger(p).click();
        await settle();
        if (!early) await ready(p);
        const listed = () => p.q(address.endsWith(DAY) ? '#spkDiscoveryBanner' : '#speakersOverviewView').querySelectorAll('.spk-who-trigger').length;
        const before = listed();
        p.q('.spk-who-close').click();
        await settle();
        assert.strictEqual(p.q('.spk-who-backdrop').hidden, true);
        assert.strictEqual(p.writes().length, 0);
        assert.strictEqual(listed(), before);
        assert.ok(p.doc.activeElement === trigger(p), 'the keyboard is back on the button that opened it');
      });
    }
  }
  await test('the sheet opens at its top with the keyboard on the sheet, and its way out is never in the part that scrolls', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    assert.ok(p.q('.spk-who-person-action'), 'there are names to pick');
    assert.ok(p.doc.activeElement === sheet(p), `the sheet has the keyboard: ${p.doc.activeElement?.className}`);
    assert.strictEqual(p.q('.spk-who-scroll').scrollTop || 0, 0);
    const states = { choices: () => {}, picked: pickPerson };
    for (const [state, ready] of Object.entries(states)) {
      await ready(p);
      assert.ok(p.q('.spk-who-scroll').contains(p.q('.spk-who-body')) && !p.q('.spk-who-scroll').contains(p.q('.spk-who-close')), state);
    }
  });
  await test('going back from a picked person shows the choices where they were scrolled to', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    p.q('.spk-who-scroll').scrollTop = 120;
    const picked = p.q('.spk-who-person-action').textContent;
    p.q('.spk-who-person-action').focus();
    await pickPerson(p);
    p.q('.spk-who-scroll').scrollTop = 30;
    p.q('.spk-who-preview-return').click();
    await settle();
    assert.strictEqual(p.q('.spk-who-scroll').scrollTop, 120);
    assert.ok(p.doc.activeElement.className.includes('spk-who-person-action') && p.doc.activeElement.textContent === picked, 'the keyboard is on the name that was picked');
  });
  const PRESENCE = `${API}/discovery/cluster/c1/presence`;
  await test('the voice sheet reports a pending read, including on retry after incomplete evidence', async () => {
    const p = await open('/app/speakers/');
    p.j.get[PRESENCE] = () => ({ evidence_complete: false });
    const status = () => sheet(p).querySelector('[role="status"]');
    card(p, 'c1').querySelector('.spk-who-trigger').click();
    assert.ok(status()?.textContent);
    await settle();
    assert.ok(p.q('.spk-who-retry'));
    delete p.j.get[PRESENCE];
    p.q('.spk-who-retry').click();
    assert.ok(status()?.textContent);
    await settle();
    assert.ok(!status() && !p.q('.spk-who-retry') && p.q('.spk-who-person-action'));
  });
  // What the sheet is told of a voice, changed by the case from now on.
  const tell = (p, change) => {
    const facts = p.j.answers(PRESENCE);
    p.j.get[PRESENCE] = () => ({ ...facts, ...change(facts) });
  };
  // One person suggested, mentioned and found, beside another of the same name.
  const NAMESAKES = ['grace-2', 'grace', 'grace-2', 'grace-2', 'grace'];
  for (const [at, id] of NAMESAKES.entries()) {
    await test(`going back from a preview puts the keyboard on the row it was opened from, and pressing it names the same person: row ${at + 1}`, async () => {
      const p = await open('/app/speakers/');
      const [first, second, mentioned, ...found] = NAMESAKES.map((entity_id) => ({ entity_id, name: 'Grace Ito' }));
      tell(p, () => ({ candidates: { co_presence: [first, second], mention: [mentioned] } }));
      p.j.get[`${API}/people/search`] = () => ({ people: found });
      await openVoice(p, 'c1');
      await typeName(p, 'Gra');
      const rows = () => p.qa('.spk-who-person-action');
      assert.deepStrictEqual(rows().map((row) => row.textContent), NAMESAKES.map(() => 'Grace Ito'));
      rows()[at].focus();
      for (let trip = 0; trip < 2; trip += 1) {
        p.doc.activeElement.click();
        await settle();
        p.q('.spk-who-preview-return').click();
        await settle();
        assert.strictEqual(rows().indexOf(p.doc.activeElement), at);
      }
      p.doc.activeElement.click();
      await settle();
      p.q('.spk-who-confirm').click();
      await settle();
      assert.deepStrictEqual(named(p), [`c1 is ${id}`]);
    });
  }
  await test('newer facts leave the keyboard on the line it was on, not on another play button', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    const plays = () => p.qa('.spk-who-sample-play');
    assert.strictEqual(plays().length, 3);
    for (const at of [2, 1, 0]) {
      const drawn = plays()[at];
      drawn.focus();
      await locked(p, () => tell(p, ({ facts }) => ({ facts: { ...facts, conversation_count: 20 + at } })));
      assert.ok(plays()[at] !== drawn, 'the newer facts are drawn');
      assert.strictEqual(plays().indexOf(p.doc.activeElement), at);
    }
    // The line the keyboard is on moves up the list, and is followed.
    plays()[2].focus();
    await locked(p, () => tell(p, ({ facts }) => ({ facts: { ...facts, samples: [facts.samples[2], facts.samples[0], facts.samples[1]] } })));
    assert.strictEqual(plays().indexOf(p.doc.activeElement), 0);
  });
  await test('Tab brings the control it reaches whole into the sheet, and a press moves nothing', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    const plays = p.qa('.spk-who-sample-play');
    const shown = [];
    plays.forEach((play, at) => { play.scrollIntoView = ({ block }) => shown.push([at, block]); });
    for (const [from, to, shiftKey] of [[0, 1, false], [1, 0, true]]) {
      p.doc.dispatch(plays[from], { type: 'keydown', key: 'Tab', shiftKey });
      plays[to].focus();
      p.clock.advance(0);
    }
    assert.deepStrictEqual(shown, [[1, 'nearest'], [0, 'nearest']]);
    plays[2].focus();
    p.clock.advance(0);
    assert.strictEqual(shown.length, 2);
  });
  await test('someone the newer facts suggest instead of only mentioning keeps the keyboard', async () => {
    const p = await open('/app/speakers/');
    tell(p, () => ({ candidates: { co_presence: [{ entity_id: 'cy', name: 'Cy' }], mention: [{ entity_id: 'grace', name: 'Grace Ito' }] } }));
    await openVoice(p, 'c1');
    p.qa('.spk-who-person-action')[1].focus();
    await locked(p, () => tell(p, () => ({ candidates: { co_presence: [{ entity_id: 'grace', name: 'Grace Ito' }, { entity_id: 'cy', name: 'Cy' }] } })));
    assert.strictEqual(p.qa('.spk-who-person-action').indexOf(p.doc.activeElement), 0);
  });
  for (const address of ['/app/speakers/', `/app/speakers/${DAY}`]) {
    await test(`${address}: closing the sheet of a voice that left the list gives the keyboard to the next voice`, async () => {
      const p = await open(address);
      card(p, 'c1').querySelector('.spk-who-trigger').click();
      await settle();
      p.q('.spk-who-exit-not-person').click();
      await settle();
      assert.ok(p.q('.spk-who-dismissed') && !card(p, 'c1'));
      p.q('.spk-who-close').click();
      await settle();
      assert.ok(p.doc.activeElement === card(p, 'c2').querySelector('.spk-who-trigger'));
    });
  }
  for (const address of ['/app/speakers/', `/app/speakers/${DAY}`]) {
    await test(`${address}: a sheet closed once the numbers were given anew: the keyboard is on the same voice, or on the view when that has gone`, async () => {
      // The last: listed without lines, as when all its recordings are in the trash,
      // and with them once the sheet reads it. The number is another such voice's then.
      const mute = (who) => ({ ...cluster('c1', who), samples: [] });
      const renewed = [cluster('c1', 'yara'), cluster('c2', 'c1')];
      for (const [now, on, listed] of [[renewed, 'c2'], [[cluster('c1', 'yara')], null], [[mute('yara'), renewed[1]], null, mute('c1')]]) {
        const j = voiceJournal(env);
        if (listed) j.clusters[0] = listed;
        const p = await open(address, j);
        if (listed) j.clusters[0] = cluster('c1');
        card(p, 'c1').querySelector('.spk-who-trigger').click();
        await settle();
        await typeName(p, 'Gra');
        await locked(p, () => { p.j.clusters = now; });
        assert.strictEqual(p.q('.spk-who-search-input').value, 'Gra');
        p.q('.spk-who-close').click();
        await settle();
        const at = p.doc.activeElement;
        assert.ok(at === (on ? card(p, on).querySelector('.spk-who-trigger') : p.byId('main-content')), `${on}: ${at.className}`);
        at.click();
        await settle();
        assert.strictEqual(p.q('.spk-who-person-action')?.textContent, on ? 'Near c1' : undefined);
        assert.deepStrictEqual([p.writes(), p.j.commits], [[], []]);
      }
    });
  }
  await test('closing the sheet of the last voice in the list gives the keyboard to the view', async () => {
    const p = await open('/app/speakers/');
    card(p, 'c2').remove();
    await openVoice(p, 'c1');
    p.q('.spk-who-exit-not-person').click();
    await settle();
    p.q('.spk-who-close').click();
    await settle();
    assert.ok(p.doc.activeElement === p.byId('main-content'));
  });
  const look = async (p) => {
    p.byId('spkDiscoveryScan').click();
    await settle();
  };
  const LOOKS = {
    'a look the page doesn\'t hear of': async (p) => { renumber(p.j); },
    'a look asked for on the page': async (p) => {
      const found = p.j.post[`${API}/discovery/scan`];
      p.j.post[`${API}/discovery/scan`] = () => { renumber(p.j); return found(); };
      await look(p);
      assert.ok(sheet(p).textContent.includes(changed(p)), 'said as soon as the page knows');
    },
    'a look behind a lock': async (p) => {
      await locked(p, () => renumber(p.j));
      assert.ok(sheet(p).textContent.includes(changed(p)), 'said as soon as the page knows');
    },
  };
  for (const [how, meanwhile] of Object.entries(LOOKS)) {
    for (const [what, ready, press] of [
      ['a name', pickPerson, '.spk-who-confirm'],
      ['"not a person", with a name typed', (p) => typeName(p, 'Gra'), '.spk-who-exit-not-person'],
      ['"off the list"', () => {}, '.spk-who-exit-off-list'],
    ]) {
      await test(`${what} for a voice whose number is another's since ${how}: nothing is sent, and the sheet says so`, async () => {
        const p = await open('/app/speakers/');
        await openVoice(p, 'c1');
        await ready(p);
        await meanwhile(p);
        p.j.sent.length = 0;
        p.q(press).click();
        await settle();
        assert.deepStrictEqual([p.j.sent, named(p)], [[], []]);
        assert.ok(sheet(p).textContent.includes(changed(p)), sheet(p).textContent);
        assert.ok(!sheet(p).textContent.includes(notSent(p)));
        assert.strictEqual(p.q(press).disabled, false);
        if (what.includes('typed')) assert.strictEqual(p.q('.spk-who-search-input').value, 'Gra');
        // The list behind it is the new one, and its voice can be named there.
        await closeSheet(p);
        await openVoice(p, 'c2');
        await pickPerson(p);
        p.q('.spk-who-confirm').click();
        await settle();
        assert.deepStrictEqual(named(p), ['c1 is near-c1']);
      });
    }
  }

  const VIEWS = ['/app/speakers/', `/app/speakers/${DAY}`];
  const PRESSES = [
    ['a name', pickPerson, '.spk-who-confirm'],
    ['"not a person"', () => {}, '.spk-who-exit-not-person'],
    ['"off the list"', () => {}, '.spk-who-exit-off-list'],
  ];
  const refusedByJournal = 'no: speaker_voice_changed';
  const nameIt = async (p, id) => {
    await openVoice(p, id);
    await pickPerson(p);
    p.q('.spk-who-confirm').click();
    await settle();
  };
  // Whose voice each card opens.
  const listed = async (p) => {
    const found = [];
    for (const id of ['c1', 'c2']) {
      await openVoice(p, id);
      found.push(p.q('.spk-who-person-action').textContent);
      await closeSheet(p);
    }
    return found;
  };
  for (const where of VIEWS) {
    for (const [what, ready, press] of PRESSES) {
      await test(`${where}: ${what} on its way while the numbers are given anew: the journal makes no change, the sheet says so, and the voice can be named`, async () => {
        const p = await open(where);
        await openVoice(p, 'c1');
        await ready(p);
        p.holds.push((call) => call.method === 'POST');
        p.q(press).click();
        await settle();
        const [sent] = p.writes();
        p.holds.length = 0;
        renumber(p.j);
        await answer(p, sent);
        assert.deepStrictEqual([p.j.commits, named(p)], [[], []]);
        assert.ok(sheet(p).textContent.includes(refusedByJournal), sheet(p).textContent);
        assert.ok(!doubted(p) && p.q(press).disabled === false);
        await closeSheet(p);
        assert.deepStrictEqual(await listed(p), ['Near yara', 'Near c1']);
        await nameIt(p, 'c2');
        assert.deepStrictEqual(named(p), ['c1 is near-c1']);
      });
    }
  }

  await test('a voice with more lines than the owner was shown, its samples the same: a return says so, and what goes is still for the voice they saw', async () => {
    for (const [what, ready, press] of PRESSES) {
      const p = await open('/app/speakers/');
      await openVoice(p, 'c1');
      await ready(p);
      const shown = linesDigest(p.j.clusters[0]);
      await locked(p, () => { p.j.clusters[0].more = 4; });
      assert.ok(sheet(p).textContent.includes(changed(p)), `${what}: ${sheet(p).textContent}`);
      p.q(press).click();
      await settle();
      assert.deepStrictEqual(p.writes().map((call) => call.body.lines_digest), [shown], what);
      assert.deepStrictEqual(p.j.commits, [], what);
      await closeSheet(p);
      await nameIt(p, 'c1');
      assert.deepStrictEqual(named(p), ['c1 is near-c1'], what);
    }
  });

  await test('a journal that doesn\'t tell a voice\'s lines is sent none, also once it does', async () => {
    for (const [what, ready, press] of PRESSES) {
      const j = voiceJournal(env);
      j.older = true;
      const p = await open('/app/speakers/', j);
      await openVoice(p, 'c1');
      await ready(p);
      await locked(p, () => { j.older = false; });
      assert.ok(!p.q('.spk-who-status'), what);
      p.q(press).click();
      await settle();
      assert.deepStrictEqual([p.writes().map((call) => 'lines_digest' in call.body), j.commits.length], [[false], 1], what);
    }
  });

  // The routes are held to the same corpus.
  await test('a change is sent with the lines as the journal itself tells them', async () => {
    const { cases: corpus } = JSON.parse(fs.readFileSync(path.join(manifestDir, '../../fixtures/convey_speakers_corpus.json'), 'utf8'));
    const told = (route) => corpus.find((one) => one.path === `${API}/discovery/${route}`).json;
    const presence = told('cluster/1/presence');
    assert.match(presence.lines_digest, /^[0-9a-f]{64}$/);
    for (const [press, route] of [['.spk-who-confirm', 'identify'], ['.spk-who-exit-not-person', 'dismiss']]) {
      const j = voiceJournal(env);
      j.clusters = told('cache').clusters;
      j.get[`${API}/discovery/cluster/1/presence`] = () => presence;
      j.post[`${API}/discovery/${route}`] = () => ({ status: 'identified', operation_id: 'op1', entity_name: 'Grace Ito' });
      const p = await open('/app/speakers/', j);
      Object.assign(p.window.JournalClock, { now: () => new Date(2026, 10, 12, 12), parts: () => ({ year: 2026 }) });
      await openVoice(p, 1);
      if (route === 'identify') await pickFound(p);
      p.q(press).click();
      await settle();
      const [sent] = p.writes();
      assert.deepStrictEqual([sent.url, sent.body.cluster_id, sent.body.lines_digest], [`${API}/discovery/${route}`, '1', presence.lines_digest]);
    }
  });

  for (const where of VIEWS) {
    await test(`${where}: an undo once another voice has been named under the number: told in full, and both voices are listed`, async () => {
      const p = await open(where);
      p.j.listsNamed = true;
      await nameIt(p, 'c1');
      const undo = p.j.post[`${API}/discovery/identify/undo`];
      p.j.post[`${API}/discovery/identify/undo`] = (body) => {
        const report = undo(body);
        renumber(p.j);
        report.undo_report.sentinel = { restored_count: 0, skipped_count: 1, skipped_reasons: { concurrent_change: 1 } };
        return report;
      };
      p.q('.spk-who-undo').click();
      await settle();
      assert.ok(!p.q('.spk-who-undo-partial') && sheet(p).textContent.includes(env.copy.SPK_UNDO_DONE), sheet(p).textContent);
      await closeSheet(p);
      assert.deepStrictEqual(await listed(p), ['Near yara', 'Near c1']);
    });
  }

  await test('a look that leaves the open voice its number: nothing is said, and the name goes', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.j.found = [cluster('c9')];
    await look(p);
    assert.ok(card(p, 'c9') && !p.q('.spk-who-status'));
    p.q('.spk-who-confirm').click();
    await settle();
    assert.deepStrictEqual(named(p), ['c1 is near-c1']);
    assert.ok(!card(p, 'c1') && card(p, 'c2'), 'its card goes');
  });

  await test('a voice whose number is another\'s by the time its card is pressed: nothing of the other is shown, and the list is read again', async () => {
    const p = await open(`/app/speakers/${DAY}`);
    const banner = p.byId('spkDiscoveryBanner');
    renumber(p.j);
    banner.querySelector('.spk-who-trigger').click();
    await settle();
    assert.ok(sheet(p).textContent.includes(changed(p)), sheet(p).textContent);
    assert.ok(!sheet(p).textContent.includes('yara') && !p.q('.spk-who-person-action'));
    assert.ok(banner.textContent.includes('voice yara'));
  });

  await test('a voice with no lines left to tell it by isn\'t taken for one that has some, and can be named', async () => {
    for (const anew of [true, false]) {
      const j = voiceJournal(env);
      j.clusters[0] = { ...cluster('c1', 'mute'), samples: [] };
      j.get[`${API}/discovery/cluster/c1/presence`] = () => ({ evidence_complete: true, facts: { conversation_count: 1, statement_count: 5, samples: [] }, candidates: { co_presence: [{ entity_id: 'grace', name: 'Grace Ito' }] } });
      j.post[`${API}/discovery/identify`] = () => ({ status: 'identified', operation_id: 'op1', entity_name: 'Grace Ito' });
      const p = await open('/app/speakers/', j);
      await openVoice(p, 'c1');
      await pickPerson(p);
      if (anew) renumber(p.j);
      p.q('.spk-who-confirm').click();
      await settle();
      assert.strictEqual(p.j.sent.length, anew ? 0 : 1);
      assert.strictEqual(Boolean(p.q('.spk-who-undo')), !anew);
      assert.ok(Boolean(card(p, 'c1')) === anew && card(p, 'c2'));
    }
  });

  await test('an undo after the numbers are new: the other voice is not shown as the one that is back', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await SHEET['undoing a name'].ready(p);
    const undo = p.j.post[`${API}/discovery/identify/undo`];
    p.j.post[`${API}/discovery/identify/undo`] = (body) => { const report = undo(body); renumber(p.j); return report; };
    p.q('.spk-who-undo').click();
    await settle();
    assert.ok(sheet(p).textContent.includes(env.copy.SPK_UNDO_DONE), sheet(p).textContent);
    assert.ok(sheet(p).textContent.includes(changed(p)));
    assert.ok(!p.q('.spk-who-person-action') && !p.q('.spk-who-retry'));
  });

  for (const [address, cards] of [
    ['/app/speakers/', (p) => ['c1', 'c2'].filter((id) => card(p, id))],
    [`/app/speakers/${DAY}`, (p) => p.byId('spkDiscoveryBanner').querySelectorAll('.spk-discovery-cluster').map((one) => one.dataset.clusterId)],
  ]) {
    for (const press of ['name', 'dismiss']) {
      await test(`${address}: the reply to a ${press} that comes once the numbers are new takes that voice's card, not the one with its number`, async () => {
        const p = await open(address);
        p.q('.spk-who-trigger').click();
        await settle();
        if (press === 'name') await pickPerson(p);
        p.holds.push((call) => call.method === 'POST');
        p.q(press === 'name' ? '.spk-who-confirm' : '.spk-who-exit-off-list').click();
        await settle();
        const call = p.writes()[0];
        const reply = p.j.answers(call.url, { method: 'POST', body: JSON.stringify(call.body) });
        renumber(p.j);
        p.holds.length = 0;
        // A press on another card finds the new numbers, and the list is read again.
        await closeSheet(p);
        p.doc.querySelectorAll('.spk-who-trigger')[1].click();
        await settle();
        await closeSheet(p);
        assert.deepStrictEqual(cards(p), ['c1', 'c2']);
        call.answer(reply);
        await settle();
        assert.deepStrictEqual(cards(p), ['c1']);
      });
    }
  }

  await test('the list can\'t be read right before a name goes: it isn\'t sent, says so, and the next press sends it', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    const back = fail(p, `${API}/discovery/cache`);
    p.q('.spk-who-confirm').click();
    await wait(p);
    assert.ok(sheet(p).textContent.includes(notSent(p)), sheet(p).textContent);
    assert.deepStrictEqual(p.j.sent, []);
    back();
    p.q('.spk-who-confirm').click();
    await settle();
    assert.deepStrictEqual([p.asked.length, named(p)], [0, ['c1 is near-c1']]);
  });

  await test('a name nobody could speak for, pressed again while the list can\'t be read: it is still told once a return shows it', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.j.next = { late: true, reply: noAnswer };
    p.q('.spk-who-confirm').click();
    await settle();
    p.j.next = null;
    const back = fail(p, `${API}/discovery/cache`);
    p.q('.spk-who-confirm').click();
    await wait(p);
    assert.strictEqual(p.j.sent.length, 1);
    back();
    p.j.late.shift()();
    p.link(false);
    p.link(true);
    for (let i = 0; i < 3; i += 1) await pass(p);
    assert.ok(p.q('.spk-who-undo'), sheet(p).textContent);
  });

  await test('a list read again tells of a new number too, when the open voice itself can\'t be read', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    fail(p, `${API}/discovery/cluster/c1/presence`);
    await locked(p, () => renumber(p.j));
    assert.ok(sheet(p).textContent.includes(changed(p)), sheet(p).textContent);
  });

  await test('a name for a voice whose number is another\'s, and the sheet closed before that is known: a notice says so, and what it was about', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    const title = p.q('.spk-who-title').textContent;
    p.holds.push((call) => call.url === `${API}/discovery/cache`);
    p.q('.spk-who-confirm').click();
    await settle();
    p.holds.length = 0;
    await closeSheet(p);
    renumber(p.j);
    const list = p.reads(`${API}/discovery/cache`).at(-1);
    list.answer(p.j.answers(list.url));
    await settle();
    assert.deepStrictEqual([p.j.sent, p.notices.map((notice) => [notice.title, notice.message])], [[], [[changed(p), title]]]);
  });

  // The view left and opened again: what was named before is listed there as long
  // as the journal lists it.
  const returned = async (p) => {
    p.leave();
    p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', '/app/speakers/');
    p.place();
    await p.mount();
    for (let i = 0; i < 3; i += 1) await pass(p);
  };

  await test('a voice that was named and is still listed, opened again and another picked: the first name\'s receipt, with undo', async () => {
    const p = await open('/app/speakers/');
    p.j.listsNamed = true;
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.q('.spk-who-confirm').click();
    await settle();
    assert.ok(p.q('.spk-who-undo'));
    await closeSheet(p);
    await returned(p);
    await openVoice(p, 'c1');
    await pickFound(p);
    p.q('.spk-who-confirm').click();
    await settle();
    assert.deepStrictEqual(named(p), ['c1 is near-c1']);
    assert.ok(p.q('.spk-who-undo') && sheet(p).textContent.includes('Near c1'), sheet(p).textContent);
  });

  for (const where of ['/app/speakers/', `/app/speakers/${DAY}`]) {
    await test(`a voice named here, and the page back (${where}): it stays out of a list that still has it, by its lines and not its number`, async () => {
      const p = await open(where);
      p.j.listsNamed = true;
      const back = async () => {
        const read = p.reads(`${API}/discovery/cache`).length;
        p.link(false);
        p.link(true);
        for (let i = 0; i < 3; i += 1) await pass(p);
        assert.ok(p.reads(`${API}/discovery/cache`).length > read);
        return ['c1', 'c2'].map((id) => Boolean(card(p, id)));
      };
      await openVoice(p, 'c1');
      await pickPerson(p);
      p.q('.spk-who-confirm').click();
      await settle();
      await closeSheet(p);
      assert.deepStrictEqual(await back(), [false, true]);
      renumber(p.j);
      assert.deepStrictEqual(await back(), [true, false]);
    });
  }

  await test('the list read before a name is answered behind a lock: nothing is sent there', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.holds.push((call) => call.url === `${API}/discovery/cache`);
    p.q('.spk-who-confirm').click();
    await settle();
    const list = p.reads(`${API}/discovery/cache`).at(-1);
    p.holds.length = 0;
    await locked(p, () => list.answer(p.j.answers(list.url)));
    assert.deepStrictEqual([p.j.sent, p.writes().length], [[], 0]);
  });

  for (const [what, ready, press, commit] of [
    ['a name', pickPerson, '.spk-who-confirm', 'name c1'],
    ['"not a person"', () => {}, '.spk-who-exit-not-person', 'dismiss c1 not_a_person'],
  ]) {
    await test(`a lock while the list is read before ${what} goes, and the list answered only after it: nothing goes by itself, it says so, and the next press sends it`, async () => {
      const p = await open('/app/speakers/');
      await openVoice(p, 'c1');
      await ready(p);
      p.holds.push((call) => call.url === `${API}/discovery/cache`);
      p.q(press).click();
      await settle();
      const list = p.reads(`${API}/discovery/cache`).at(-1);
      p.holds.length = 0;
      await locked(p);
      assert.ok(sheet(p).textContent.includes(notSent(p)), sheet(p).textContent);
      assert.ok(!sheet(p).textContent.includes(unconfirmed(p)) && !p.q(press).disabled);
      list.answer(p.j.answers(list.url));
      await wait(p);
      assert.deepStrictEqual([p.j.sent, p.writes().length, p.notices.length], [[], 0, 0]);
      p.q(press).click();
      await settle();
      assert.deepStrictEqual([p.asked.length, p.j.commits], [0, [commit]]);
    });
  }

  // ---- one change of a voice at a time

  await test('while a name is out no other can start for that voice: not by "back", nor by closing the sheet and opening it again', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.holds.push((call) => call.method === 'POST');
    p.q('.spk-who-confirm').click();
    await settle();
    assert.ok(p.q('.spk-who-confirm').disabled && p.q('.spk-who-preview-return').disabled);
    p.q('.spk-who-preview-return').click();
    assert.ok(p.q('.spk-who-confirm'), 'back stays where it is');
    const title = p.q('.spk-who-title').textContent;
    await closeSheet(p);
    await openVoice(p, 'c1');
    assert.strictEqual(p.q('.spk-who-title').textContent, title, 'the name that is out is shown');
    assert.ok(p.q('.spk-who-confirm').disabled && p.q('.spk-who-preview-return').disabled);
    assert.ok(sheet(p).contains(p.doc.activeElement));
    p.q('.spk-who-confirm').click();
    await settle();
    assert.strictEqual(p.writes().length, 1);
    await answer(p, p.writes()[0]);
    assert.ok(p.q('.spk-who-undo'), 'its receipt, with undo');
    assert.ok(sheet(p).textContent.includes('Near c1') && !card(p, 'c1'));
  });

  for (const [how, how2] of Object.entries({ saved: null, 'not saved': [{ error: 'no: conflict', reason_code: 'invalid_request_value' }, 400] })) {
    await test(`a name ${how} while the sheet, opened again, is still loading: told there once it has loaded`, async () => {
      const p = await open('/app/speakers/');
      await openVoice(p, 'c1');
      await pickPerson(p);
      p.holds.push((call) => call.method === 'POST' || call.url.endsWith('/presence'));
      p.q('.spk-who-confirm').click();
      await settle();
      await closeSheet(p);
      await openVoice(p, 'c1');
      const facts = p.calls.filter((call) => call.url.endsWith('/presence')).at(-1);
      p.holds.length = 0;
      if (how2) p.writes()[0].answer(...how2);
      else await answer(p, p.writes()[0]);
      await settle();
      facts.answer(p.j.answers(facts.url));
      await settle();
      assert.ok(!p.q('.spk-who-person-action'), sheet(p).textContent);
      assert.strictEqual(Boolean(p.q('.spk-who-undo')), !how2);
      assert.strictEqual(sheet(p).textContent.includes('no: conflict'), Boolean(how2));
      assert.deepStrictEqual([p.notices.length, Boolean(card(p, 'c1'))], [0, Boolean(how2)]);
    });
  }

  for (const reading of ['the sheet, opened again, is still loading', 'an earlier name is looked up']) {
    await test(`a name refused, and speakers left while ${reading}: told, and on the return the voice can be named`, async () => {
      const p = await open('/app/speakers/');
      const refused = () => { p.j.next = { commit: false, reply: refusal(400, 'invalid_request_value') }; };
      await openVoice(p, 'c1');
      await pickPerson(p);
      let read = /\/presence$/;
      if (reading === 'an earlier name is looked up') {
        read = /\/identify\/operations$/;
        refused();
        p.q('.spk-who-confirm').click();
        await settle();
        p.q('.spk-who-preview-return').click();
        await pickFound(p);
        p.holds.push((call) => read.test(call.url));
        refused();
        p.q('.spk-who-confirm').click();
      } else {
        p.holds.push((call) => call.method === 'POST' || read.test(call.url));
        p.q('.spk-who-confirm').click();
        await settle();
        await closeSheet(p);
        await openVoice(p, 'c1');
        p.writes()[0].answer({ error: 'no: conflict', reason_code: 'invalid_request_value' }, 400);
      }
      await settle();
      assert.ok(p.calls.some((call) => read.test(call.url) && !call.settled), 'the read is out');
      const told = p.notices.length;
      p.leave();
      await settle();
      p.holds.length = 0;
      p.j.next = null;
      p.calls.filter((call) => !call.settled).forEach((call) => call.answer(p.j.answers(call.url)));
      await settle();
      assert.strictEqual(p.notices.length, told + 1, JSON.stringify(p.notices));
      p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', '/app/speakers/');
      p.place();
      await p.mount();
      await openVoice(p, 'c1');
      await pickPerson(p);
      assert.deepStrictEqual([p.q('.spk-who-confirm').disabled, p.q('.spk-who-preview-return').disabled], [false, false]);
      p.q('.spk-who-confirm').click();
      await settle();
      assert.deepStrictEqual(named(p), ['c1 is near-c1']);
    });
  }

  await test('a name that fails with the sheet opened again: said there, and another can be picked', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.holds.push((call) => call.method === 'POST');
    p.q('.spk-who-confirm').click();
    await settle();
    await closeSheet(p);
    await openVoice(p, 'c1');
    const first = p.writes()[0];
    first.answer({ error: 'no: conflict', reason_code: 'invalid_request_value' }, 400);
    await settle();
    assert.ok(sheet(p).textContent.includes('no: conflict'), sheet(p).textContent);
    assert.strictEqual(p.notices.length, 0);
    p.holds.length = 0;
    // The same press again is the same request.
    p.q('.spk-who-confirm').click();
    await settle();
    assert.strictEqual(JSON.stringify(p.writes()[1].body), JSON.stringify(first.body));
    assert.deepStrictEqual(named(p), ['c1 is near-c1']);

    const q = await open('/app/speakers/');
    await openVoice(q, 'c1');
    await pickPerson(q);
    q.j.next = { commit: false, reply: refusal(400, 'invalid_request_value') };
    q.q('.spk-who-confirm').click();
    await settle();
    q.j.next = null;
    q.q('.spk-who-preview-return').click();
    await pickFound(q);
    q.q('.spk-who-confirm').click();
    await settle();
    assert.deepStrictEqual(named(q), ['c1 is grace']);
  });

  await test('while "not a person" is out, neither "off the list" nor a name can start for that voice, also after closing the sheet', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    p.holds.push((call) => call.method === 'POST');
    p.q('.spk-who-exit-not-person').click();
    await settle();
    for (let i = 0; i < 2; i += 1) {
      p.q('.spk-who-exit-off-list').click();
      await pickPerson(p);
      assert.ok(p.q('.spk-who-confirm').disabled);
      p.q('.spk-who-confirm').click();
      await settle();
      assert.strictEqual(p.writes().length, 1);
      if (!i) { await closeSheet(p); await openVoice(p, 'c1'); }
    }
    // Another voice is free.
    await closeSheet(p);
    await openVoice(p, 'c2');
    assert.strictEqual(p.q('.spk-who-exit-off-list').disabled, false);
    await closeSheet(p);
    await openVoice(p, 'c1');
    await answer(p, p.writes()[0]);
    assert.ok(p.q('.spk-who-dismissed') && !card(p, 'c1'));
  });

  await test('a name made with the sheet closed, on a voice that stays listed, and another picked later: the first one\'s receipt', async () => {
    const p = await open('/app/speakers/');
    p.j.listsNamed = true;
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.holds.push((call) => call.method === 'POST');
    p.q('.spk-who-confirm').click();
    await settle();
    p.holds.length = 0;
    await closeSheet(p);
    await answer(p, p.writes()[0]);
    assert.ok(!card(p, 'c1'));
    await returned(p);
    await openVoice(p, 'c1');
    await pickFound(p);
    p.yes = true;
    p.q('.spk-who-confirm').click();
    await settle();
    assert.deepStrictEqual(named(p), ['c1 is near-c1']);
    assert.ok(p.q('.spk-who-undo'), sheet(p).textContent);
  });

  // The first name was made after all, seen before the second is sent or only
  // once it is refused. The journal's list can keep a voice that has a name.
  for (const [how, lands] of [['before the next one is pressed', false], ['while the next one is on its way', true]]) {
    for (const listsNamed of [false, true]) {
      await test(`a name nobody could speak for, made ${how}, and another picked (${listsNamed ? 'the voice stays listed' : 'the voice leaves the list'}): the first one's receipt with undo, and the other isn't made`, async () => {
        const p = await open('/app/speakers/');
        p.j.listsNamed = listsNamed;
        p.yes = true;
        await openVoice(p, 'c1');
        await pickPerson(p);
        const first = p.q('.spk-who-title').textContent;
        p.j.next = { late: true, reply: noAnswer };
        p.q('.spk-who-confirm').click();
        await settle();
        assert.ok(sheet(p).textContent.includes(unconfirmed(p)));
        p.j.next = null;
        p.q('.spk-who-preview-return').click();
        await pickFound(p);
        if (!lands) p.j.late.shift()();
        else p.holds.push((call) => call.url === `${API}/discovery/cache`);
        p.q('.spk-who-confirm').click();
        await settle();
        if (lands) {
          p.holds.length = 0;
          const list = p.reads(`${API}/discovery/cache`).at(-1);
          p.j.late.shift()();
          list.answer(p.j.answers(list.url));
          await settle();
        }
        assert.deepStrictEqual(named(p), ['c1 is near-c1']);
        assert.ok(p.q('.spk-who-undo'), sheet(p).textContent);
        assert.ok(!sheet(p).textContent.includes(unconfirmed(p)) && first);
        assert.ok(!card(p, 'c1') && card(p, 'c2'));
        p.q('.spk-who-undo').click();
        await settle();
        assert.deepStrictEqual(p.j.commits, ['name c1', 'undo op1']);
      });
    }
  }

  // The same with the sheet closed by then: nobody sees a receipt.
  const says = (p, notMade, holds) => {
    assert.strictEqual(p.notices.length, 1, JSON.stringify(p.notices));
    assert.strictEqual(p.notices[0].title, notSent(p));
    assert.ok(p.notices[0].message.includes(notMade), p.notices[0].message);
    assert.ok(p.notices[0].message.includes(say(p, 'journal.window.speakers.who.identify.receipt.conversations', [['person_name', holds]])), p.notices[0].message);
  };
  for (const listsNamed of [false, true]) {
    await test(`a name nobody could speak for, made after all, and the sheet closed on another one (${listsNamed ? 'the voice stays listed' : 'the voice leaves the list'}): a notice says whose the voice is, and which name wasn't made`, async () => {
      const p = await open('/app/speakers/');
      p.j.listsNamed = listsNamed;
      p.yes = true;
      await openVoice(p, 'c1');
      await pickPerson(p);
      p.j.next = { late: true, reply: noAnswer };
      p.q('.spk-who-confirm').click();
      await settle();
      p.j.next = null;
      p.q('.spk-who-preview-return').click();
      await pickFound(p);
      const second = p.q('.spk-who-title').textContent;
      p.holds.push((call) => call.url === `${API}/discovery/cache`);
      p.q('.spk-who-confirm').click();
      await settle();
      p.holds.length = 0;
      const list = p.reads(`${API}/discovery/cache`).at(-1);
      await closeSheet(p);
      p.j.late.shift()();
      list.answer(p.j.answers(list.url));
      await settle();
      assert.deepStrictEqual(named(p), ['c1 is near-c1']);
      says(p, second, 'Near c1');
      assert.ok(p.q('.spk-who-backdrop').hidden && !card(p, 'c1') && card(p, 'c2'));
    });
  }

  await test('a voice that has a name and is still listed, and the sheet closed on another one: a notice says whose the voice is, and which name wasn\'t made', async () => {
    const p = await open('/app/speakers/');
    p.j.listsNamed = true;
    await openVoice(p, 'c1');
    await pickPerson(p);
    p.q('.spk-who-confirm').click();
    await settle();
    await closeSheet(p);
    await returned(p);
    await openVoice(p, 'c1');
    await pickFound(p);
    const second = p.q('.spk-who-title').textContent;
    p.holds.push((call) => call.method === 'POST');
    p.q('.spk-who-confirm').click();
    await settle();
    p.holds.length = 0;
    await closeSheet(p);
    p.writes().at(-1).answer({ error: 'no: conflict', reason_code: 'speaker_identify_conflict' }, 409);
    await settle();
    assert.deepStrictEqual(named(p), ['c1 is near-c1']);
    says(p, second, 'Near c1');
  });

  // A step to another day, whose sheet is its own, with the same voice open there.
  const openNextDay = async (p) => {
    p.window.solRouter.navigate(`/app/speakers/${TODAY}`);
    await settle();
    for (let i = 0; i < 4; i += 1) await pass(p, 100);
    assert.strictEqual(p.location.pathname, `/app/speakers/${TODAY}`);
    p.q('.spk-who-trigger').click();
    await settle();
  };
  const usable = (p) => !sheet(p).querySelectorAll('button').some((button) => button.disabled);
  for (const [what, ready, press, done] of [
    ['a name', pickPerson, '.spk-who-confirm', (p) => p.q('.spk-who-undo') && sheet(p).textContent.includes('Near c1')],
    ['"not a person"', () => {}, '.spk-who-exit-not-person', (p) => p.q('.spk-who-dismissed')],
  ]) {
    await test(`${what} that is out over a step to another day: the sheet opened there says how it ended, and its buttons work`, async () => {
      for (const saved of [true, false]) {
        const p = await open(`/app/speakers/${DAY}`);
        p.q('.spk-who-trigger').click();
        await settle();
        await ready(p);
        p.holds.push((call) => call.method === 'POST');
        p.q(press).click();
        await settle();
        await openNextDay(p);
        assert.ok(p.q(press).disabled, 'it is still out');
        p.holds.length = 0;
        const call = p.writes()[0];
        if (saved) await answer(p, call);
        else {
          call.answer({ error: 'x' }, 500);
          await settle();
        }
        assert.ok(usable(p), sheet(p).innerHTML);
        assert.strictEqual(p.notices.length, 0);
        const cards = p.byId('spkDiscoveryBanner').querySelectorAll('.spk-discovery-cluster').map((one) => one.dataset.clusterId);
        assert.deepStrictEqual(cards, saved ? ['c2'] : ['c1', 'c2']);
        if (!saved) {
          assert.ok(sheet(p).textContent.includes(unconfirmed(p)), sheet(p).textContent);
          p.q(press).click();
          await settle();
          assert.strictEqual(JSON.stringify(p.writes()[1].body), JSON.stringify(call.body), 'the same press is the same request');
        }
        assert.ok(done(p), sheet(p).textContent);
        assert.strictEqual(p.j.commits.length, 1);
      }
    });
  }

  await test('a name that is out over a step to another day, with no sheet or another voice\'s open there: only a notice, once, and that sheet stays', async () => {
    for (const other of [false, true]) {
      const p = await open(`/app/speakers/${DAY}`);
      p.q('.spk-who-trigger').click();
      await settle();
      await pickPerson(p);
      const title = p.q('.spk-who-title').textContent;
      p.holds.push((call) => call.method === 'POST');
      p.q('.spk-who-confirm').click();
      await settle();
      await openNextDay(p);
      await closeSheet(p);
      if (other) {
        p.doc.querySelectorAll('.spk-who-trigger')[1].click();
        await settle();
      }
      const drawn = sheet(p).innerHTML;
      p.writes()[0].answer({ error: 'x' }, 500);
      await settle();
      assert.ok(sheet(p).innerHTML === drawn);
      assert.deepStrictEqual(p.notices.map((notice) => [notice.title, notice.message, notice.action]), [[unconfirmed(p), title, `/app/speakers/${DAY}`]]);
    }
  });

  await test('two names tried for a voice, and the second refused on another day: speakers left while the first is looked up, it is told once', async () => {
    for (const leaves of [false, true]) {
      const p = await open(`/app/speakers/${DAY}`);
      p.q('.spk-who-trigger').click();
      await settle();
      await pickPerson(p);
      p.j.next = { commit: false, reply: refusal(400, 'invalid_request_value') };
      p.q('.spk-who-confirm').click();
      await settle();
      p.j.next = null;
      p.q('.spk-who-preview-return').click();
      await pickFound(p);
      p.holds.push((call) => call.method === 'POST');
      p.q('.spk-who-confirm').click();
      await settle();
      p.window.solRouter.navigate(`/app/speakers/${TODAY}`);
      await settle();
      for (let i = 0; i < 4; i += 1) await pass(p, 100);
      p.holds[0] = (call) => /\/identify\/operations$/.test(call.url);
      p.writes()[1].answer({ error: 'no: conflict', reason_code: 'invalid_request_value' }, 400);
      await settle();
      const looks = p.calls.filter((call) => /\/identify\/operations$/.test(call.url) && !call.settled);
      assert.strictEqual(looks.length, 1, 'the first is being looked up');
      p.holds.length = 0;
      if (leaves) p.leave();
      looks[0].answer(p.j.answers(looks[0].url));
      await settle();
      assert.strictEqual(p.notices.length, 1, `${leaves ? 'left' : 'stayed'}: ${JSON.stringify(p.notices)}`);
    }
  });

  await test('a name with no answer, and a step to another day while its sheet, opened again, is still loading: a notice says so until a return shows it was made', async () => {
    const p = await open(`/app/speakers/${DAY}`);
    p.q('.spk-who-trigger').click();
    await settle();
    await pickPerson(p);
    p.j.next = { late: true, reply: () => undefined };
    p.q('.spk-who-confirm').click();
    await settle();
    p.j.next = null;
    await closeSheet(p);
    p.holds.push((call) => call.url.endsWith('/presence'));
    p.q('.spk-who-trigger').click();
    await settle();
    p.writes()[0].fail(noAnswer());
    await settle();
    p.window.solRouter.navigate(`/app/speakers/${TODAY}`);
    await settle();
    for (let i = 0; i < 4; i += 1) await pass(p, 100);
    p.holds.length = 0;
    assert.deepStrictEqual(p.notices.map((notice) => notice.title), [unconfirmed(p)]);
    p.j.late.shift()();
    await locked(p);
    assert.deepStrictEqual(p.notices.map((notice) => notice.title), []);
  });

  await test('"not a person", made with its reply lost, and pressed again: it doesn\'t send the owner to a list the voice has left', async () => {
    const p = await open('/app/speakers/');
    await openVoice(p, 'c1');
    p.j.next = { reply: refusal(500, 'speaker_command_failed') };
    p.q('.spk-who-exit-not-person').click();
    await settle();
    assert.ok(sheet(p).textContent.includes(unconfirmed(p)));
    p.j.next = null;
    p.q('.spk-who-exit-not-person').click();
    await settle();
    assert.ok(sheet(p).textContent.includes(say(p, 'journal.window.speakers.discovery.voice.not.found')), sheet(p).textContent);
    assert.ok(!sheet(p).textContent.includes(changed(p)) && usable(p));
    assert.strictEqual(p.j.sent.length, 1);
  });

  await test('a lock over the overview: an open question about a sample or the voice stays, with the focus, and the sample stops', async () => {
    const p = await openSamples();
    p.q('[data-spk-play]').click();
    const [audio] = p.sounds;
    p.q('[data-spk-ask-remove]').click();
    await settle();
    p.byId('spkOwnerUndo').click();
    await settle();
    p.byId('spkKnownFilter').value = 'ad';
    p.doc.dispatch(p.byId('spkKnownFilter'), { type: 'input' });
    p.byId('spkOwnerUndoConfirm').focus();
    // One more sample, before the one that is asked about.
    readOnce(await locked(p, () => { p.j.samples = ['s0', ...p.j.samples]; }), [...LISTS.overview, '/app/entities/api/journal/entity/ada/voice-samples']);
    assert.strictEqual(audio.paused, true);
    assert.strictEqual(p.byId('spkKnownFilter').value, 'ad');
    assert.ok(p.doc.activeElement === p.byId('spkOwnerUndoConfirm'));
    p.q('[data-spk-confirm-remove]').click();
    await settle();
    p.byId('spkOwnerUndoConfirm').click();
    await settle();
    assert.deepStrictEqual(p.j.commits, ['remove s1', 'voice undo']);
  });

  await test('a lock over a day: the picks, the open recording and its sound stay, also when a line changed meanwhile', async () => {
    for (const changed of [false, true]) {
      const p = await open(`/app/speakers/${DAY}`);
      await openRecording(p, 0);
      const player = p.byId('spkAudio');
      player.play();
      player.currentTime = 3;
      pick(p, 3, 'ada');
      const line = row(p, 3);
      line.querySelector('.spk-apply-btn').focus();
      await locked(p, () => { if (changed) p.j.lines['080000_300:2'] = 'ada'; });
      assert.strictEqual(row(p, 3) === line, !changed, 'the lines are drawn again only when one changed');
      assert.ok(p.byId('spkAudio') === player && player.currentTime === 3);
      assert.strictEqual(picked(p, 3), 'ada');
      assert.ok(p.doc.activeElement === row(p, 3).querySelector('.spk-apply-btn'), 'the focus stays on its button');
      p.doc.activeElement.click();
      await settle();
      assert.deepStrictEqual(p.j.commits, ['assigned 080000_300 3']);
    }
  });

  await test('a lock over the statements being taught: the same one is there, and plays on', async () => {
    const p = await teaching();
    const player = p.byId('spkOwnerTeachAudio');
    player.currentTime = 12;
    p.byId('spkOwnerTeachMine').focus();
    readOnce(await locked(p), LISTS.today);
    assert.ok(p.byId('spkOwnerTeachAudio') === player && player.currentTime === 12);
    assert.ok(p.doc.activeElement === p.byId('spkOwnerTeachMine'));
    p.byId('spkOwnerTeachMine').click();
    await settle();
    assert.strictEqual(p.j.commits.length, 1);
  });

  await test('a lock over the question whether a change goes again: it isn\'t sent, and the page is read once', async () => {
    const change = LOCKED['the overview, not now'];
    const p = await change.start();
    p.j.next = { commit: false, reply: noAnswer };
    change.press(p);
    await settle();
    p.j.next = null;
    let answer;
    p.window.SolQuestion = { ask: () => new Promise((resolve) => { answer = resolve; }) };
    change.press(p);
    await settle();
    assert.ok(answer);
    readOnce(await locked(p), change.reads);
    answer(true);
    await settle();
    assert.deepStrictEqual([p.j.sent.length, p.j.commits], [1, []]);
    assert.strictEqual(p.byId('spkOwnerSetAside').disabled, false);
  });

  await test('the page is back while a change is still out: it is read once the change has ended', async () => {
    const p = await open(`/app/speakers/${DAY}`);
    await openRecording(p, 0);
    p.j.next = { reply: () => undefined, commit: false };
    LINES['saying yes to a suggested name'].press(p);
    await settle();
    p.link(false);
    await settle();
    const known = p.calls.length;
    p.link(true);
    for (let i = 0; i < 3; i += 1) await pass(p);
    const reads = () => p.calls.slice(known).filter((call) => call.url.startsWith(`${API}/segments/${DAY}`)).length;
    assert.strictEqual(reads(), 0);
    p.writes()[0].fail(noAnswer());
    for (let i = 0; i < 3; i += 1) await pass(p);
    assert.strictEqual(reads(), 1);
  });

  await test('a change nobody could speak for from an earlier visit doesn\'t hold up what is read on return', async () => {
    const p = await openSamples();
    p.j.next = { commit: false, reply: noAnswer };
    await removeSample(p);
    p.leave();
    p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', '/app/speakers/');
    p.place();
    await p.mount();
    await settle();
    readOnce(await locked(p), LISTS.overview);
  });

  await test('an answer to a second copy of a change is not taken for a failure', async () => {
    const copies = {
      'saying a line is nobody known': [refusal(404, 'owner_line_not_found'), refusal(409, 'owner_line_busy')],
      'the overview, not now': [refusal(404, 'speaker_review_unavailable'), refusal(503, 'speaker_command_failed')],
      'undoing a name': [refusal(404, 'speaker_identify_operation_not_found')],
      'removing a voice sample': [() => json(200, { removed: 0 })],
    };
    for (const [name, replies] of Object.entries(copies)) {
      for (const reply of replies) {
        const p = await LOCKED[name].start();
        p.j.next = { reply };
        LOCKED[name].press(p);
        await settle();
        assert.ok(LOCKED[name].done(p), name);
        assert.ok(!doubted(p) && !p.doc.body.textContent.includes('no: '), name);
        assert.deepStrictEqual([p.j.commits, p.j.sent.length], [[LOCKED[name].commit], 1]);
        const q = await LOCKED[name].start();
        q.j.next = { commit: false, reply };
        LOCKED[name].press(q);
        await settle();
        assert.ok(!LOCKED[name].done(q) && !q.doc.body.textContent.includes('no: '), name);
      }
    }
  });

  return cases;
};

if (require.main === module) {
  module.exports(process.argv[2]).then((count) => console.log(`DOM CASES: ${count} passed`), (error) => {
    console.error(error);
    process.exit(1);
  });
}
