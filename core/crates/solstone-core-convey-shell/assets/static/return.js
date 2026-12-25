// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The way back to a task the owner left by a link: "return to suggestions
// 4 of 7". The router decides when there is one and what it does. This draws it.
(function (global) {
  const words = (id, args) => global.JournalI18n.render(id, args);

  function part(tag, className) {
    const node = document.createElement(tag);
    node.className = className;
    return node;
  }

  function build() {
    const button = part('button', 'sol-return');
    button.type = 'button';
    const mark = part('span', 'sol-return-mark');
    mark.setAttribute('aria-hidden', 'true');
    // One run of text, so a long name and its count wrap as a sentence does. The space
    // is also what keeps the two apart when they are read out.
    const line = part('span', 'sol-return-words');
    line.append(part('span', 'sol-return-label'), ' ', part('span', 'sol-return-position'));
    button.append(mark, line);
    return button;
  }

  // `detour`: `{ view, label, position: { at, of } | null, onReturn }`, or null to
  // take it away. A place that is out of date is worse than none, so a count that
  // doesn't add up isn't shown. The same button is kept, and so is focus on it.
  function render(slot, detour) {
    if (!detour) {
      slot.replaceChildren();
      return;
    }
    let button = slot.querySelector('.sol-return');
    if (!button) {
      button = build();
      slot.replaceChildren(button);
    }
    const { at, of } = detour.position || {};
    const counted = Number.isInteger(at) && Number.isInteger(of) && at >= 1 && at <= of;
    const position = button.querySelector('.sol-return-position');
    button.setAttribute('data-return-view', detour.view);
    button.querySelector('.sol-return-label').textContent = words('journal.window.shared.return.label', [['view', detour.label]]);
    position.textContent = counted
      ? words('journal.window.shared.return.position', [['position', String(at)], ['total', String(of)]])
      : '';
    position.hidden = !counted;
    button.onclick = () => detour.onReturn();
  }

  global.SolReturn = { render };
})(window);
