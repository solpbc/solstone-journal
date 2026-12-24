#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Qualify owner-managed encrypted backup through the app's normal backup routes.

The phone runs the ordinary serving composition. Every backup step goes through the
owner backup API; the mac reads the repository independently with restic and the
owner's recovery key, never the phone's daily key.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import threading
import time
import wave

from qualify_audio import multipart
from qualify_serving import Client, Phone, native, provenance, body_for, reconcile, record_uri, RECORDS, SOURCE, DAY

ROUTE = '/app/backup'
SETUP_RESTORE = '/init/api/restore'


def owner_raw(phone, method, uri, body=None):
    reply = phone.control('serve-owner', json.dumps({
        'method': method, 'uri': uri, 'body': '' if body is None else json.dumps(body)}))
    value = native(reply)
    text = value['body']
    return value['status'], (json.loads(text) if text else None)


def owner(phone, method, uri, body=None):
    status, value = owner_raw(phone, method, uri, body)
    assert 200 <= status < 300, (uri, status, value)
    return value


class Restic:
    """Independent repository reader using only the recovery key."""

    def __init__(self, args, repository, credentials, private):
        self.args = args
        self.repository = repository
        self.env = {**os.environ, 'AWS_ACCESS_KEY_ID': credentials['access_key_id'],
                    'AWS_SECRET_ACCESS_KEY': credentials['secret_access_key'],
                    'AWS_DEFAULT_REGION': credentials['region'], 'RESTIC_CACHE_DIR': str(private / 'cache')}
        if credentials.get('session_token'):
            self.env['AWS_SESSION_TOKEN'] = credentials['session_token']
        else:
            self.env.pop('AWS_SESSION_TOKEN', None)
        self.private = private

    def run(self, name, password, *argv, check=True):
        secret = self.private / f'password-{name}'
        descriptor = os.open(secret, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        with os.fdopen(descriptor, 'w') as stream:
            stream.write(password)
        try:
            result = subprocess.run([str(self.args.restic), '-r', self.repository, '--password-file', str(secret),
                                     *argv], env=self.env, capture_output=True, text=True, timeout=600)
        finally:
            secret.unlink()
        (self.args.output / f'restic-{name}.log').write_text(
            json.dumps({'argv': list(argv), 'exit': result.returncode, 'stdout': result.stdout[-65536:],
                        'stderr': result.stderr[-16384:]}, indent=2))
        if check:
            assert result.returncode == 0, (name, result.returncode, result.stderr[-2000:])
        return result

    def snapshots(self, name, key):
        return json.loads(self.run(name, key, 'snapshots', '--json', '--no-lock').stdout)

    def locks(self, name, key):
        return self.run(name, key, 'list', 'locks', '--no-lock').stdout.split()


def noise_wav(path, mib):
    with wave.open(str(path), 'wb') as audio:
        audio.setnchannels(1)
        audio.setsampwidth(2)
        audio.setframerate(16000)
        audio.writeframes(os.urandom(mib * 1024 * 1024))


TERMINAL = ('done', 'error', 'degraded', 'needs_subscription', 'refused')


def operate(phone, uri, body=None, kind=None, seconds=600):
    """Start an owner operation and return its HTTP status plus terminal view."""
    status, value = owner_raw(phone, 'POST', ROUTE + uri, body)
    if not 200 <= status < 300:
        return {'http': status, 'body': value}
    deadline = time.monotonic() + seconds
    while True:
        operation = (value or {}).get('operation')
        if operation is None and kind is None:
            return {'http': status, 'body': value}
        if operation and (kind is None or operation.get('kind') == kind) and operation.get('phase') in TERMINAL:
            return {'http': status, 'operation': operation}
        assert time.monotonic() < deadline, ('operation did not settle', uri, value)
        time.sleep(2)
        value = owner(phone, 'GET', ROUTE + '/status')


def last_backup(phone):
    return owner(phone, 'GET', ROUTE + '/status').get('last_backup') or {}


def canonical_key(display):
    return ''.join(c for c in display.upper() if c.isalnum()).replace('I', '1').replace('L', '1').replace('O', '0')


def key_listing(restic, name, key):
    rows = json.loads(restic.run(name, key, 'key', 'list', '--json', '--no-lock').stdout)
    assert rows and all(len(r['id']) == 64 and all(c in '0123456789abcdef' for c in r['id']) for r in rows), rows
    assert len({r['id'] for r in rows}) == len(rows), rows
    current = [r['id'] for r in rows if r.get('current') is True]
    assert len(current) == 1, rows
    return {r['id'] for r in rows}, current[0]


def daily_backup_proof(phone, restic, canonical, name):
    before = {row['id'] for row in restic.snapshots(name + '-before', canonical)}
    previous = last_backup(phone).get('time')
    owner(phone, 'POST', ROUTE + '/backup-now')
    daily = wait_backup(phone, previous)
    assert daily.get('status') == 'ok', daily
    reported = daily.get('snapshot_id') or ''
    assert 8 <= len(reported) <= 64 and all(c in '0123456789abcdef' for c in reported), daily
    after = restic.snapshots(name + '-after', canonical)
    matches = [row['id'] for row in after if row['id'].startswith(reported)]
    assert len(matches) == 1 and matches[0] not in before, (daily, before, matches)
    snapshot = json.loads(restic.run(name + '-read', canonical, 'cat', 'snapshot',
                                    matches[0], '--no-lock').stdout)
    assert snapshot.get('tree'), snapshot
    return {'daily_backup': daily, 'independent_snapshot_id': matches[0],
            'snapshot_ids': [row['id'] for row in after]}


def rotate_phase(args, phone, restic, canonical, check):
    """Exercise actual owner rotation, exact old-key revocation and daily backup."""
    identity = owner(phone, 'GET', '/app/network/api/identity')
    for index in range(args.rotations):
        name = f'rotation-{index + 1}'
        before, original = key_listing(restic, name + '-before', canonical)
        operation = operate(phone, '/recovery-key/rotate', kind='rotate')
        check(name, {'operation': operation, 'original_key_id': original})
        assert operation.get('operation', {}).get('phase') == 'done', operation
        display = owner(phone, 'POST', ROUTE + '/recovery-key/reveal')['recovery_key_display']
        replacement = canonical_key(display)
        assert replacement != canonical
        (args.output / 'private' / 'recovery-key').write_text(display)
        after, current = key_listing(restic, name + '-after', replacement)
        revoked = restic.run(name + '-revoked', canonical, 'cat', 'config', '--no-lock', check=False)
        assert revoked.returncode == 12, (name, revoked.returncode)
        assert after == before - {original} | {current} and current not in before, (before, after, original, current)
        owner(phone, 'POST', ROUTE + '/confirm', {'recovery_key': display})
        check(name, {'operation': operation, 'original_key_id': original, 'replacement_key_id': current,
                     'old_key_exit': revoked.returncode, 'remaining_key_ids': sorted(after)})
        canonical = replacement
    daily = daily_backup_proof(phone, restic, canonical, 'rotation-daily')
    phone.launch()
    assert owner(phone, 'GET', '/app/network/api/identity') == identity
    assert canonical_key(owner(phone, 'POST', ROUTE + '/recovery-key/reveal')['recovery_key_display']) == canonical
    restic.run('rotation-integrity', canonical, 'check')
    check('rotation-restart', {**daily, 'identity': identity})
    return canonical


def rotation_publication_fault_phase(args, phone, restic, canonical, check):
    """Lose directory-sync confirmation, then resume the same intent after relaunch."""
    identity = owner(phone, 'GET', '/app/network/api/identity')
    before, original = key_listing(restic, 'publication-before', canonical)
    previous_key = args.output / 'private' / 'recovery-before-publication-fault'
    descriptor = os.open(previous_key, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(descriptor, 'w') as stream:
        stream.write(canonical)
    armed = native(phone.control('serve-rotation-fault-arm'))
    assert armed.get('armed') is True and armed.get('checkpoint') == 'parent_sync', armed
    uncertain = operate(phone, '/recovery-key/rotate', kind='rotate')
    observed = native(phone.control('serve-rotation-fault-status'))
    check('rotation-publication-uncertain', {'operation': uncertain, 'fault': observed,
                                           'original_key_id': original})
    assert uncertain.get('operation', {}).get('phase') == 'error', uncertain
    assert observed == {'armed': False, 'fired': True}, observed
    display = owner(phone, 'POST', ROUTE + '/recovery-key/reveal')['recovery_key_display']
    candidate = canonical_key(display)
    assert candidate != canonical, 'replacement was not visibly published'
    after, replacement = key_listing(restic, 'publication-candidate', candidate)
    old_access, old_current = key_listing(restic, 'publication-original', canonical)
    assert old_current == original and old_access == after == before | {replacement}
    assert replacement not in before
    (args.output / 'private' / 'recovery-key').write_text(display)
    phone.launch()
    assert canonical_key(owner(phone, 'POST', ROUTE + '/recovery-key/reveal')['recovery_key_display']) == candidate
    resumed = operate(phone, '/recovery-key/rotate', kind='rotate')
    check('rotation-publication-resumed', {'operation': resumed, 'original_key_id': original,
                                         'replacement_key_id': replacement})
    assert resumed.get('operation', {}).get('phase') == 'done', resumed
    assert canonical_key(owner(phone, 'POST', ROUTE + '/recovery-key/reveal')['recovery_key_display']) == candidate
    settled, current = key_listing(restic, 'publication-settled', candidate)
    assert current == replacement and settled == before - {original} | {replacement}
    revoked = restic.run('publication-revoked', canonical, 'cat', 'config', '--no-lock', check=False)
    assert revoked.returncode == 12, revoked.returncode
    owner(phone, 'POST', ROUTE + '/confirm', {'recovery_key': display})
    assert owner(phone, 'GET', '/app/network/api/identity') == identity
    daily = daily_backup_proof(phone, restic, candidate, 'publication-recovered-daily')
    check('rotation-publication-recovered', {'remaining_key_ids': sorted(settled),
                                           'old_key_exit': revoked.returncode, 'identity': identity,
                                           **daily})
    return candidate


def wait_backup(phone, previous_time, seconds=900):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        current = last_backup(phone)
        if current.get('time') not in (None, previous_time):
            return current
        time.sleep(3)
    raise AssertionError('backup did not record a new outcome')


def restore_phase(args, phone, restic, repository, storage, canonical, wrong, snapshots, expected, check):
    """A7 and A8: setup on a separate fresh journal refuses a wrong key, then restores the latest snapshot.

    Only setup restores a whole journal, so this one is never finished first. It
    comes back set up, with the backup's own settings.
    """
    source_identity = owner(phone, 'GET', '/app/network/api/identity')
    phone.control('serve-stop')
    args.suite = args.restore_suite
    phone.launch()
    credentials = {'access_key_id': storage['access_key_id'], 'secret_access_key': storage['secret_access_key']}
    body = {'repository': repository, 'backend': 's3', 'credentials': credentials}
    refused = owner_raw(phone, 'POST', SETUP_RESTORE + '/find', {**body, 'recovery_key': wrong})
    check('A8_restore_wrong_key', {'http': refused[0], 'body': refused[1]})
    assert refused[0] == 409 and refused[1].get('reason_code') == 'auth_failed', refused
    found = owner(phone, 'POST', SETUP_RESTORE + '/find', {**body, 'recovery_key': canonical})['backups']
    latest = max(snapshots, key=lambda row: row['time'])['id']
    chosen = next(row for row in found if row['id'] == latest)
    # Setup answers when the restore ends. The phone control waits about five minutes.
    restored = owner_raw(phone, 'POST', SETUP_RESTORE + '/start', {
        **body, 'recovery_key': canonical, 'snapshot_id': chosen['id'], 'subtree': chosen['subtree']})
    assert restored[0] == 200, restored
    status = owner(phone, 'GET', ROUTE + '/status')
    check('A7_restore', {'restore': restored[1], 'chosen': chosen,
                         'last_restore': status.get('last_restore'), 'source_identity': source_identity,
                         'snapshots': [s['id'] for s in snapshots]})
    assert status['last_restore'].get('status') == 'ok', status['last_restore']
    for anchor, body_value in expected.items():
        reconcile(owner(phone, 'GET', record_uri(anchor)), body_value)
    restored_identity = owner(phone, 'GET', '/app/network/api/identity')
    phone.control('serve-index')
    hits = owner(phone, 'GET', '/app/search/api/search?q=lanservingqual%20backupchanged&limit=100')
    phone.launch()
    relaunched_identity = owner(phone, 'GET', '/app/network/api/identity')
    reconcile(owner(phone, 'GET', record_uri('backupchanged')), expected['backupchanged'])
    check('A7_restored', {'restored_identity': restored_identity, 'relaunched_identity': relaunched_identity,
                          'search_total': hits.get('total'),
                          'search_paths': [h['path'] for d in hits.get('days', []) for h in d['results']]})
    assert hits.get('total') == 1, hits
    assert relaunched_identity == restored_identity, (relaunched_identity, restored_identity)


def main():
    # Console evidence includes revealed recovery material.
    os.umask(0o077)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--device', required=True)
    parser.add_argument('--host', required=True, help='Phone Wi-Fi IPv4 address')
    parser.add_argument('--port', type=int, default=37657)
    parser.add_argument('--suite', required=True, help='Fresh synthetic journal namespace')
    parser.add_argument('--client', type=Path, required=True)
    parser.add_argument('--restic', type=Path, required=True, help='Independent restic reader on this mac')
    parser.add_argument('--storage', type=Path, required=True,
                        help='Private JSON: endpoint, region, bucket, access_key_id, secret_access_key')
    parser.add_argument('--prefix', required=True, help='Fresh repository prefix inside the owned bucket')
    parser.add_argument('--bulk-mib', type=int, default=24)
    parser.add_argument('--bulk-files', type=int, default=4)
    parser.add_argument('--restore-suite', help='Fresh second journal for the separate restore phase')
    parser.add_argument('--rotations', type=int, default=1, help='Successful owner rotations; use 17 to exceed retained-password capacity')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    assert 1 <= args.rotations <= 32
    args.output.mkdir(parents=True, mode=0o700, exist_ok=False)
    private = args.output / 'private'
    private.mkdir(mode=0o700)
    provenance(args)
    storage = json.loads(args.storage.read_text())
    host = storage['endpoint'].removeprefix('https://').rstrip('/')
    repository = f"s3:https://{host}/{storage['bucket']}/{args.prefix.strip('/')}"
    restic = Restic(args, repository, storage, private)
    prior_threads = set(threading.enumerate())
    phone, client = Phone(args), Client(args)
    results = {'suite': args.suite, 'repository': repository, 'checks': {}}

    def check(name, value):
        results['checks'][name] = value
        (args.output / 'result.json').write_text(json.dumps(results, indent=2))

    try:
        phone.launch()
        check('A1_startup', [r['value'] for r in phone.rows if r.get('event') == 'backup.admission'])
        admission = results['checks']['A1_startup']
        assert admission and admission[-1].get('admitted') is True, admission
        mark = owner(phone, 'GET', '/init/mark')
        owner(phone, 'POST', '/init/mark/lock', {'proposal_id': mark['proposal_id']})
        owner(phone, 'POST', '/init/finalize', {'name': 'Synthetic iOS backup', 'timezone': 'America/Denver'})
        owner(phone, 'POST', '/app/settings/api/facet', {'title': 'Work'})
        status = native(phone.control('serve-status'))
        assert status['door_address'] == f'{args.host}:{args.port}', status

        # A2: keys, independent recovery key, wrong confirmation, correct confirmation.
        owner(phone, 'POST', ROUTE + '/keys/generate')
        revealed = owner(phone, 'POST', ROUTE + '/recovery-key/reveal')
        recovery = revealed['recovery_key_display']
        canonical = canonical_key(recovery)
        (private / 'recovery-key').write_text(recovery)
        (private / 'recovery-key').chmod(0o600)
        wrong = ('2' if canonical[0] != '2' else '3') + canonical[1:]
        refused = owner_raw(phone, 'POST', ROUTE + '/confirm', {'recovery_key': wrong})
        assert refused[0] == 400, refused
        owner(phone, 'POST', ROUTE + '/confirm', {'recovery_key': recovery})

        destination = owner(phone, 'POST', ROUTE + '/destination', {
            'repository': repository, 'backend': 's3',
            'credentials': {'access_key_id': storage['access_key_id'],
                            'secret_access_key': storage['secret_access_key']}})
        check('destination', destination)
        reach = destination.get('destination_status') or {}
        assert reach.get('reachable') is True and reach.get('repo_exists') is False, reach
        enabled = operate(phone, '/enable', kind='enable')
        check('A2_enable', enabled)
        assert enabled.get('operation', {}).get('phase') == 'done', enabled
        assert restic.run('config-recovery', canonical, 'cat', 'config', '--no-lock').returncode == 0
        wrong_read = restic.run('config-wrong', wrong, 'cat', 'config', '--no-lock', check=False)
        check('A4_wrong_key', {'restic_exit': wrong_read.returncode})
        assert wrong_read.returncode != 0

        # A3: original and changed snapshots, read back independently.
        suite_root = next(row['value']['reply']['root'] for row in phone.rows if row['event'] == 'serve.open')
        first = body_for('backuporiginal')
        owner(phone, 'POST', RECORDS, first)
        previous = last_backup(phone).get('time')
        owner(phone, 'POST', ROUTE + '/backup-now')
        original = wait_backup(phone, previous)
        assert original.get('status') == 'ok', original
        changed_body = body_for('backupchanged')
        owner(phone, 'POST', RECORDS, changed_body)
        owner(phone, 'POST', ROUTE + '/backup-now')
        changed = wait_backup(phone, original['time'])
        assert changed.get('status') == 'ok', changed
        snapshots = restic.snapshots('snapshots-a3', canonical)
        ids = [s['id'] for s in snapshots]
        assert original['snapshot_id'] in ids or any(i.startswith(original['snapshot_id']) for i in ids), (original, ids)
        path = f'{suite_root}/{SOURCE}'
        dumps = {}
        for name, snapshot in (('original', original), ('changed', changed)):
            listed = restic.run(f'find-{name}', canonical, 'find', '--no-lock', '--snapshot',
                                snapshot['snapshot_id'], '--json', f'{DAY}.jsonl').stdout
            matches = [m['path'] for group in json.loads(listed or '[]') for m in group.get('matches', [])]
            assert matches, (name, listed)
            dumps[name] = restic.run(f'dump-{name}', canonical, 'dump', '--no-lock',
                                     snapshot['snapshot_id'], matches[0]).stdout
        assert 'backuporiginal' in dumps['original'] and 'backupchanged' not in dumps['original'], dumps
        assert 'backupchanged' in dumps['changed'] and 'backuporiginal' in dumps['changed'], dumps
        check('A3_snapshots', {'original': original, 'changed': changed, 'remote_ids': ids,
                               'record_path': path})

        # A5: Stop through the app's owner ingress while a backup holds the repository.
        link = owner(phone, 'POST', '/app/network/pair-start', {'device_label': 'ios-backup-laptop'})
        assert client.call('pair', link=link['pair_link'], label='ios-backup-laptop')['ok']
        media = args.output / 'bulk'
        media.mkdir()
        for index in range(args.bulk_files):
            wav = media / f'bulk{index}_audio.wav'
            noise_wav(wav, args.bulk_mib)
            fields = multipart(media, f'13{index:02d}00_15', wav)
            reply = client.call('request', **fields)
            assert reply['ok'] and reply['value']['status'] == 200, reply
            wav.unlink()
        held_before = last_backup(phone)
        owner(phone, 'POST', ROUTE + '/backup-now')
        deadline = time.monotonic() + 300
        locks = []
        while time.monotonic() < deadline and not locks:
            locks = restic.locks('locks-held', canonical)
            if not locks:
                assert last_backup(phone).get('time') == held_before.get('time'), 'backup finished before Stop'
                time.sleep(0.5)
        assert locks, 'no repository lock observed while backup ran'
        stop_sent = time.time()
        stop_reply = phone.control('serve-stop')
        stop_returned = time.time()
        locks_after = restic.locks('locks-after-stop', canonical)
        after_stop = restic.snapshots('snapshots-after-stop', canonical)
        check('A5_stop_held', {'lock_seen': locks, 'stop_seconds': round(stop_returned - stop_sent, 3),
                               'stop_reply': stop_reply, 'locks_after': locks_after,
                               'snapshots_after': len(after_stop), 'snapshots_before': len(snapshots)})
        assert native(stop_reply).get('stopped') is True, stop_reply
        assert not locks_after, locks_after
        assert len(after_stop) == len(snapshots), 'cancelled backup published a snapshot'

        # A6: serving restarts in place, then the host process restarts; backup resumes.
        phone.control('serve-start', count=args.port)
        resumed_prior = last_backup(phone)
        check('A6_after_stop_status', resumed_prior)
        owner(phone, 'POST', ROUTE + '/backup-now')
        resumed = wait_backup(phone, resumed_prior.get('time'), seconds=1800)
        assert resumed.get('status') == 'ok', resumed
        phone.launch()
        after_launch = last_backup(phone)
        assert after_launch.get('snapshot_id') == resumed.get('snapshot_id'), (after_launch, resumed)
        owner(phone, 'POST', ROUTE + '/backup-now')
        relaunched = wait_backup(phone, after_launch.get('time'))
        assert relaunched.get('status') == 'ok', relaunched
        integrity = restic.run('check', canonical, 'check')
        final = restic.snapshots('snapshots-final', canonical)
        check('A6_restart', {'resumed': resumed, 'relaunched': relaunched, 'check_exit': integrity.returncode,
                             'snapshots': [s['id'] for s in final]})
        canonical = rotate_phase(args, phone, restic, canonical, check)
        canonical = rotation_publication_fault_phase(args, phone, restic, canonical, check)
        final = restic.snapshots('snapshots-after-rotation', canonical)
        # Unsupported actions remain last so accidental admission cannot hide earlier results.
        keys_before, _ = key_listing(restic, 'keys-before-refusals', canonical)
        refusals = {}
        refusals['/offload/enable'] = owner_raw(phone, 'POST', ROUTE + '/offload/enable')
        assert refusals['/offload/enable'][0] == 400, refusals['/offload/enable']
        assert (refusals['/offload/enable'][1] or {}).get('reason_code') == 'unsupported_platform', refusals['/offload/enable']
        offload = owner(phone, 'GET', ROUTE + '/status').get('offload') or {}
        assert offload.get('enabled') is not True, offload
        keys_after, _ = key_listing(restic, 'keys-after-refusals', canonical)
        check('A8_refusals', {'responses': refusals, 'keys_unchanged': keys_before == keys_after})
        assert keys_before == keys_after
        assert len(restic.snapshots('snapshots-a8', canonical)) == len(final)

        if args.restore_suite:
            restore_phase(args, phone, restic, repository, storage, canonical, wrong, final,
                          {'backuporiginal': first, 'backupchanged': changed_body}, check)
        results['passed'] = True
    except BaseException as error:
        results['passed'] = False
        results['error'] = repr(error)[:4000]
        raise
    finally:
        cleanup_errors = []
        try:
            stopped = phone.control('serve-stop')
            assert native(stopped).get('stopped') is True, stopped
            results['final_stop'] = stopped
        except Exception as error:
            cleanup_errors.append({'step': 'serve-stop', 'error_type': type(error).__name__})
        for process in phone.processes:
            try:
                # devicectl forwards catchable signals to the app; its console
                # controller can be killed only after the app's joined Stop.
                if process.poll() is None:
                    process.kill()
                process.wait(timeout=30)
            except Exception as error:
                cleanup_errors.append({'step': 'phone-controller', 'pid': process.pid,
                                       'error_type': type(error).__name__})
        try:
            client.process.stdin.close()
            try:
                client.process.wait(timeout=30)
            except subprocess.TimeoutExpired:
                client.process.kill()
                client.process.wait(timeout=30)
                cleanup_errors.append({'step': 'client', 'error_type': 'TimeoutExpired'})
        except Exception as error:
            cleanup_errors.append({'step': 'client', 'error_type': type(error).__name__})
        captures = set(threading.enumerate()) - prior_threads
        for thread in captures:
            thread.join(timeout=10)
            if thread.is_alive():
                cleanup_errors.append({'step': 'console-capture', 'error_type': 'JoinTimeout'})
        if not any(thread.is_alive() for thread in captures):
            phone.log.close()
        client.log.close()
        results['cleanup_errors'] = cleanup_errors
        if cleanup_errors:
            results['passed'] = False
        (args.output / 'result.json').write_text(json.dumps(results, indent=2))
        if cleanup_errors and sys.exc_info()[0] is None:
            raise AssertionError(('qualification cleanup failed', cleanup_errors))


if __name__ == '__main__':
    main()
