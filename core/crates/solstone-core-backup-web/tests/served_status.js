// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const fs = require('fs');
const path = require('path');

// What each operation means to the owner. The journal's own tests hold it to
// this same table.
const standings = JSON.parse(fs.readFileSync(path.join(__dirname, 'operation_standings.json'), 'utf8'));

function standingOf({ phase, reason_code: reason }) {
  const rows = standings.filter(row => row.phase === phase);
  return (rows.find(row => row.reason_code === (reason ?? null)) ?? rows[rows.length - 1])?.standing ?? 'running';
}

// The journal sends its own verdicts beside the facts. A test about one of them
// gives it; the others get the one these plain facts lead to.
function served(body) {
  if (!body || typeof body !== 'object') return body;
  const filled = { ...body };
  if ('last_backup' in body && !('answer' in body)) {
    const { status: result, error_reason: reason } = body.last_backup || {};
    if (result === 'cleared_superseded') filled.answer = 'taken_over';
    else if (!body.enabled) filled.answer = 'off';
    else if (body.paused_at) filled.answer = 'paused';
    else if (result === 'ok') filled.answer = reason === 'incomplete' ? 'partly_copied' : 'working';
    else filled.answer = result === 'error' ? 'try_failed' : 'never_ran';
  }
  if (body.operation && !body.operation.standing) {
    filled.operation = { ...body.operation, standing: standingOf(body.operation) };
  }
  return filled;
}

module.exports = { served, standings };
