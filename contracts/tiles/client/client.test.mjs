// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
const bytes = await readFile(new URL('solstone-tile.js', import.meta.url));
const {connect} = await import('data:text/javascript;base64,' + bytes.toString('base64'));
const missing = async () => {throw new Error('404')};
test('standalone and host module', async () => {
  assert.equal(await connect(missing), null);
  assert.equal(await connect(async path => {
    assert(path.endsWith('/solstone.js'));
    return {connect: () => 'host'};
  }), 'host');
});
test('pull discovery, duplicate replies, errors, timeout and dispatch budget', async () => {
  let handler, active = 0, peak = 0, writes = 0;
  const data = {
    addDataHandler(fn) {handler = fn},
    removeDataHandler(fn) {assert.equal(fn,handler); handler = null},
    listen() {assert(handler); return Promise.resolve(true)},
    async sendData({proto, v, id, op, params}) {
      const ok = result => ({proto, v, id, ok:true, result});
      handler({...ok('foreign'), proto: 'other'});
      if (op === 'sys.discover') {
        assert.deepEqual(params, {});
        return ok({proto, v, capabilities:{ops:[op]}});
      }
      if (op === 'store.put') { writes++; return; }
      if (op === 'host.openRecord') return ok({opened: true});
      if (op !== 'journal.v1.media') {
        handler({proto,v,id,ok:false,error:{code:'quota',message:'limit reached'}});
        return ok('late');
      }
      peak = Math.max(peak, ++active);
      await new Promise(resolve => setImmediate(resolve));
      active--;
      handler(ok({mime:'image/jpeg', eof:true, bytes_b64: params.ref}));
      return ok('duplicate');
    }
  };
  const client = await connect(path => path.endsWith('data.js') ? Promise.resolve(data) : missing(), 500);
  const sheet = Array.from({length:24}, (_, i) => client.thumbnail(String(i)));
  assert.deepEqual(await client.openRecord('test'), {opened:true});
  assert.deepEqual(await Promise.all(sheet),sheet.map((_, i) => 'data:image/jpeg;base64,' + i));
  assert.equal(peak, 3);
  await assert.rejects(client.read('unknown'), {code:'quota',message:'limit reached'});
  await assert.rejects(client.store.put('x','y'), {code:'temporary_failure'});
  assert.equal(writes, 1);
  client.close();
  assert.equal(handler,null);
});

test('visibility preserves ready and pending reads while refreshing', async () => {
  const doc = new EventTarget();
  globalThis.document = doc;
  let calls = 0, release;
  const data = {
    addDataHandler() {}, listen() {},
    async sendData({proto, v, id, op}) {
      if (op === 'sys.discover') {
        return {proto,v,id,ok:true,result:{proto,v,capabilities:{ops:[op]},count:++calls}};
      }
      await new Promise(resolve => {release = resolve});
      return {proto,v,id,ok:true,result:42};
    }
  };
  try {
    const api = await connect(path => path.endsWith('data.js') ? Promise.resolve(data) : missing());
    const read = api.read('facets');
    await Promise.resolve();
    for (const hidden of [true, false]) {
      doc.hidden = hidden;
      doc.dispatchEvent(new Event('visibilitychange'));
      assert.equal(api.ready.count, 1);
    }
    release();
    assert.equal(await read, 42);
    assert.equal(api.ready.count, 2);
    api.close();
  } finally {
    delete globalThis.document;
  }
});

test('discovery failure and timeout reject and remove the listener', async () => {
  for (const timeout of [false,true]) {
    let handler;
    const data = {
      addDataHandler(fn) {handler = fn},
      removeDataHandler(fn) {assert.equal(fn,handler); handler = null},
      listen() {return Promise.resolve(true)},
      async sendData({proto,v,id}) {
        if (!timeout) return {proto,v,id,ok:false,error:{code:'not_available',message:'closed'}};
      }
    };
    const attempt = connect(path => path.endsWith('data.js') ? Promise.resolve(data) : missing(), 100);
    await assert.rejects(attempt, timeout ? {code:'temporary_failure'} : {code:'not_available',message:'closed'});
    assert.equal(handler,null);
  }
});
