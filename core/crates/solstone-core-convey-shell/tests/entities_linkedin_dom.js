// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A LinkedIn connection on a person's page: shown only when there is one, a
// slow answer never lands on the next person's page, and "not them" can be
// taken back or, when it fails, says so.

const { journalContext } = require('./journal_catalog_dom.js');
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { Node } = require('./entities_faces_dom.js');
const { settleChangeAlone, followChangeAlone, chosenSource } = require('./entities_contract_dom.js');

module.exports = async function (manifestDir) {
  let cases = 0;
  const check = (ok, message) => { cases += 1; assert.ok(ok, message); };
  const workspace = fs.readFileSync(path.join(manifestDir, 'assets/entities/workspace.html'), 'utf8');
  const box = new Node(null, 'div');
  box.id = 'detail-linkedin';
  box.querySelector = (what) => box.all((n) => (what === 'button' ? n.tagName === 'BUTTON' : n.className === what.slice(1)))[0] || null;
  const doc = { createElement: (tag) => new Node(doc, tag), getElementById: (id) => (id === box.id ? box : null) };
  const shown = { connected: '20230105', title: 'Editor', company: 'Fen & Co', exported: '20261203', day: '20230105', stream: 'import.linkedin', segment: '120000_299' };
  let answer = async () => shown;
  const calls = [];
  const context = {
    URLSearchParams,
    document: doc,
    console: { error() {} },
    JournalFormat: { dayFull: (day) => `day<${day}>` },
    apiJson: async (url, init = {}) => {
      calls.push({ url, init });
      const connection = await answer(init);
      if (connection === undefined) throw new Error('refused');
      return { connection };
    },
    followChange: followChangeAlone,
    entitiesShowed: () => {},
    pageLeavesOut: () => {},
    drawnFrom: () => false,
  };
  context.settleChange = settleChangeAlone(context.apiJson);
  Node.prototype.focus ||= function focus() {};
  journalContext(context);
  vm.runInContext(chosenSource(workspace), context);
  vm.runInContext(workspace.slice(workspace.indexOf('// A recording\'s key'), workspace.indexOf('function activeObservationGridDays(')), context);
  const theo = { id: 'theo', type: 'Person' };
  const load = (entity) => context.loadLinkedinConnection(entity, box.id);
  const settle = () => new Promise((resolve) => setImmediate(resolve));

  await load(theo);
  check(!box.hidden && box.textContent.includes('day<20230105>'), 'the day they connected is shown');
  check(box.textContent.includes('Editor') && box.textContent.includes('Fen & Co') && box.textContent.includes('day<20261203>'), 'what was listed carries its own date');
  const link = box.all((n) => n.tagName === 'A')[0];
  check(link.href === '/app/memories/20230105?stream=import.linkedin#120000_299', 'the line opens where it came from');

  const asked = calls.length;
  for (const entity of [null, { ...theo, entity_id: null }, { id: 'x', type: 'Project' }, { ...theo, is_principal: true }, { ...theo, blocked: true }]) await load(entity);
  check(calls.length === asked && box.hidden && box.children.length === 0, 'nobody else is asked about, and the last person\'s line goes');

  let release;
  answer = () => new Promise((resolve) => { release = () => resolve(shown); });
  const slow = load(theo);
  answer = async () => null;
  await load({ id: 'ines', type: 'Person' });
  release();
  await slow;
  check(box.hidden && box.children.length === 0, 'a slow answer never lands on the next person');

  answer = async () => shown;
  await load(theo);
  answer = async () => undefined;
  box.querySelector('button').onclick();
  await settle();
  check(Boolean(box.querySelector('.error-message')) && Boolean(box.all((n) => n.tagName === 'A')[0]), 'a refusal says so and keeps the line');
  answer = async () => null;
  box.querySelector('button').onclick();
  await settle();
  check(JSON.parse(calls.at(-1).init.body).not_them === true && !box.textContent.includes('Editor') && !box.hidden, 'someone else\'s line goes');
  answer = async () => shown;
  box.querySelector('button').onclick();
  await settle();
  check(JSON.parse(calls.at(-1).init.body).not_them === false && box.textContent.includes('Editor'), 'and it can be taken back');
  return cases;
};
