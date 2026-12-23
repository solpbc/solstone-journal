// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The addresses a view says it needs before it can open at `href`, in the
// order it asks. The page hands the view those answers by address, so each has
// to be, to the character, one the mounted view then asks for itself.
module.exports.firstReads = async function firstReads(needs, href, { entry = null, answer = () => ({}) } = {}) {
  const { pathname, search, hash } = new URL(href, 'https://journal.example');
  const [, , view, segment] = pathname.split('/');
  const asked = [];
  const read = async (url) => {
    asked.push(url);
    return answer(url);
  };
  await needs({ view, pathname, search, hash, day: /^\d{8}$/.test(segment || '') ? segment : null, entry }, read);
  return asked;
};
