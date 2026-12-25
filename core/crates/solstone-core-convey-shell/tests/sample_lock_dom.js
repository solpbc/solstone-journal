// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A voice sample plays from an Audio of the page's own, outside the document,
// where the lock pauses nothing. These cases hold each view to stopping it.

const assert = require('assert');

// play() settles as a browser's does: once sound begins, or refused if it is
// paused before that.
function sounds(p) {
  const made = [];
  p.context.Audio = class {
    constructor() { this.paused = true; made.push(this); }
    load() {}
    play() {
      this.paused = false;
      return new Promise((begin, refuse) => Object.assign(this, { begin, refuse }));
    }
    pause() {
      if (!this.paused) this.refuse(new Error('paused before it began'));
      this.paused = true;
    }
  };
  return made;
}

// `open` answers with the page, a sample on it that starts part-way into its recording.
module.exports = async function sampleLockCases({ test, settle, view, open, button, failure }) {
  await test(`${view}: a voice sample stops when the page is covered, and only the owner plays it again`, async () => {
    const p = await open();
    const made = sounds(p);
    const label = () => p.q(button).getAttribute('aria-label');
    const idle = label();
    const play = async () => {
      p.q(button).click();
      made.at(-1).onloadedmetadata();
      made.at(-1).begin();
      await settle();
    };
    await play();
    assert.strictEqual(made[0].paused, false, 'it plays');
    assert.notStrictEqual(label(), idle);
    p.lock();
    assert.strictEqual(made[0].paused, true, 'the cover stops it');
    p.unlock();
    await settle();
    assert.deepStrictEqual(made.map((sound) => sound.paused), [true], 'the unlock starts nothing');
    assert.strictEqual(label(), idle, 'its button offers to play it');
    await play();
    assert.deepStrictEqual(made.map((sound) => sound.paused), [true, false], 'the owner plays it again');
  });

  await test(`${view}: a voice sample still loading when the page is covered never starts, and isn't called a failure`, async () => {
    const p = await open();
    const [made, idle] = [sounds(p), p.q(button).getAttribute('aria-label')];
    p.q(button).click();
    const loaded = made[0].onloadedmetadata;
    p.lock();
    loaded();
    await settle();
    assert.deepStrictEqual(made.map((sound) => sound.paused), [true]);
    assert.strictEqual(p.q(button).getAttribute('aria-label'), idle);
    assert.ok(p.q(failure)?.hidden ?? true, 'nothing says it failed');
  });
};
