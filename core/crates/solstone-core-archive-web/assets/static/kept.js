// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Where it's all kept: each drive, what's being taken out of all of it, and how
// a bundle earns its stars.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { text, esc } = look;
  const stars = () => global.SolArchiveStars;
  const out = () => global.SolArchiveOut;

  const HAS = ['fresh', 'amber', 'red', 'unreadable'];
  const holds = (now) => stars().parts(now).some((part) => HAS.some((kind) => part[kind]));

  function foot(now) {
    const link = (url, id) => `<a class="archive-button" href="${esc(url)}" data-archive-look>${text(id)}</a>`;
    const all = [
      now.reason && now.reason.code === 'lost_drive' && now.reason.count ? link(global.SolArchiveLost.at(), 'journal.window.archive.lost.title.several') : '',
      holds(now) ? link(out().askAt({ all: '1' }), 'journal.window.archive.out.go.all') : '',
      stars().parts(now).length ? link('/app/archive/?page=off', 'journal.window.archive.off.go') : '',
    ].join('');
    return all && `<div class="archive-actions">${all}</div>`;
  }

  function mount(box, ctx, host) {
    box.innerHTML = '<div data-zone="main"></div><div data-zone="outs"></div><div data-zone="foot"></div><div data-zone="earn"></div>';
    const canvas = look.canvas(box);
    const outs = out().watch(ctx, { of: (one) => ['everything', 'lost'].includes(one.what), changed: draw });

    function draw() {
      const now = host.now();
      canvas.put('main', global.SolArchivePage.kept(now));
      canvas.put('outs', outs.html());
      canvas.put('foot', foot(now));
      canvas.put('earn', global.SolArchivePage.earn());
      host.drawn();
    }

    draw();
    return {
      draw,
      ready: () => Boolean(outs.all),
      tick: outs.tick,
      title: () => look.plain('journal.window.archive.kept.title'),
      finished: () => false,
      go: outs.go,
    };
  }

  global.SolArchiveKept = { mount, holds };
})(typeof window !== 'undefined' ? window : globalThis);
