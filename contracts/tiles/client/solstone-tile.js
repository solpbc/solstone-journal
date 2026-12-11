// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
/*
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
*/

const proto = 'solstone.journal.tile';
const unavailable = (code = 'temporary_failure', message) =>
  Object.assign(new Error(typeof message === 'string' && message ? message.slice(0, 512) : code), {code});

export async function connect(load = path => import(path), timeout = 15000) {
  const base = '/.well-known/web-tiles/';
  const host = await load(base + 'solstone.js').catch(() => null);
  if (typeof host?.connect === 'function') return host.connect();
  const data = await load(base + 'data.js').catch(() => null);
  if (!data?.addDataHandler || !data.listen || !data.sendData) return null;

  let sequence = 0, active = 0, closed = false, generation = 0;
  const pending = new Map(), queue = [];
  const receive = msg => {
    if (msg?.proto !== proto || msg.v !== 1) return;
    const p = pending.get(msg.id);
    if (!p || typeof msg.ok !== 'boolean') return;
    if (msg.ok && Object.hasOwn(msg, 'result')) p.finish(null, msg.result);
    else p.finish(unavailable(msg.error?.code, msg.error?.message));
  };
  function send(op, params = {}) {
    if (closed) return Promise.reject(unavailable('not_available'));
    const id = 'j' + ++sequence;
    return new Promise((resolve, reject) => {
      const finish = (error, value) => {
        if (!pending.delete(id)) return;
        clearTimeout(timer);
        if (error) reject(error);
        else resolve(value);
      };
      const timer = setTimeout(() => finish(unavailable()), timeout);
      pending.set(id, {finish});
      Promise.resolve().then(() => {
        if (pending.has(id)) return data.sendData({proto, v: 1, id, op, params});
      }).then(receive, () => finish(unavailable()));
    });
  }
  // Leave one slot for navigation while a contact sheet loads.
  function drain() {
    while (active < 3 && queue.length) {
      active++;
      const {op, params, resolve, reject} = queue.shift();
      send(op, params).then(resolve, reject).finally(() => { active--; drain(); });
    }
  }
  function read(name, params = {}) {
    return new Promise((resolve, reject) => {
      if (closed) return reject(unavailable('not_available'));
      queue.push({op: 'journal.v1.' + name, params, resolve, reject});
      drain();
    });
  }
  function invalidate() {
    generation++;
    for (const p of pending.values()) p.finish(unavailable('not_available'));
    for (const p of queue.splice(0)) p.reject(unavailable('not_available'));
    api.ready = null;
  }
  async function discover() {
    const current = generation;
    const ready = await send('sys.discover');
    if (generation !== current || ready?.proto !== proto || ready.v !== 1 ||
        !Array.isArray(ready.capabilities?.ops)) throw unavailable('not_available');
    api.ready = ready;
    return ready;
  }
  function refresh(event) {
    if (closed) return;
    if (event?.type === 'session_expired') invalidate();
    if (!globalThis.document?.hidden) {
      // Keep the last discovery across ordinary hide/show transitions.
      discover().catch(error => api.onError?.(error));
    }
  }
  function close() {
    closed = true;
    invalidate();
    data.removeDataHandler?.(receive);
    globalThis.document?.removeEventListener('visibilitychange', refresh);
    globalThis.removeEventListener?.('session_expired', refresh);
  }
  const api = {
    ready: null, onError: null, discover, read, close,
    openRecord: handle => send('host.openRecord', {handle}),
    store: {
      get: key => send('store.get', {key}),
      put: (key, value) => send('store.put', {key, value}),
      delete: key => send('store.delete', {key}),
      list: prefix => send('store.list', prefix == null ? {} : {prefix})
    },
    async thumbnail(ref) {
      const image = await read('media', {ref, variant: 'thumb'});
      if (!image.eof || image.mime !== 'image/jpeg' || !image.bytes_b64) return null;
      return 'data:image/jpeg;base64,' + image.bytes_b64;
    }
  };
  data.addDataHandler(receive);
  try {
    Promise.resolve(data.listen()).catch(() => invalidate());
    await discover();
  } catch (error) {
    close();
    throw error;
  }
  globalThis.document?.addEventListener('visibilitychange', refresh);
  globalThis.addEventListener?.('session_expired', refresh);
  return api;
}
