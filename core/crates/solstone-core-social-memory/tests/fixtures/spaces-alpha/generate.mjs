// Emit the fixture on stdout. Run beside the pinned upstream packages.
// @atproto/crypto and @atproto/space: 0.0.0-spaces-alpha-20261124235736.
// Keys are deliberately small public test scalars. Each exchange gets its own.
import assert from 'node:assert/strict'
import { lexStringify } from '@atproto/lex-json'
import { P256Keypair } from '@atproto/crypto'
import {
  COMMIT_MAC_PROFILE, RECORD_MAC_PROFILE, LtHash, RepoCommit,
  createCommitMacHeaders, createRecordMacHeaders, decapsulate, formatMacRequest,
  parseMacRequest, serializeRecord, verifyCommit, verifyRecord, verifyRepoStarFull,
  writeRepoStar,
} from '@atproto/space'

const hex = bytes => Buffer.from(bytes).toString('hex')
const base64 = bytes => Buffer.from(bytes).toString('base64')
const scalar = n => n.toString(16).padStart(64, '0')
const importKey = n => P256Keypair.import(Buffer.from(scalar(n), 'hex'))
const writerKey = await importKey(1)
const repo = 'did:plc:bbbbbbbbbbbbbbbbbbbbbbbb'
const space = 'at:space/did:plc:aaaaaaaaaaaaaaaaaaaaaaaa/app.solstone.memory.shared/3n2wamhgx6k2n'
const collection = 'app.solstone.memory.experience'
const rkey = '3n2wb4k7m2c2a'
const uri = [space, repo, collection, rkey].join('/')
const first = {
  $type: collection,
  startedAt: '2026-01-01T10:00:00Z',
  createdAt: '2026-01-01T11:00:00Z',
  title: 'Garden walk',
}
const final = { ...first, title: 'Winter garden walk' }
const removed = await serializeRecord(collection, '3n2wb4k7m2c2b', first)
const old = await serializeRecord(collection, rkey, first)
const current = await serializeRecord(collection, rkey, final)

const ops = [
  { rev: '3n2wb4k7m2c2c', collection, rkey, cid: old.cid, prev: null },
  { rev: '3n2wb4k7m2c2d', collection, rkey: removed.rkey, cid: removed.cid, prev: null },
  { rev: '3n2wb4k7m2c2e', collection, rkey, cid: current.cid, prev: old.cid, value: final },
  { rev: '3n2wb4k7m2c2f', collection, rkey: removed.rkey, cid: null, prev: removed.cid },
]
const head = { repo, space, rev: ops.at(-1).rev }
const accumulator = new LtHash()
const commit = new RepoCommit(accumulator).applyOps(ops).toCommit(head)
assert.ok(RepoCommit.fromRecords([current]).matches(commit))

async function macVector(profile, n, sign, verify) {
  const reader = await importKey(n)
  const keyShare = reader.did()
  const sharedSecret = decapsulate(writerKey, keyShare)
  const request = formatMacRequest(profile, keyShare)
  const negotiated = parseMacRequest(request, profile)
  const { headers } = sign({ ...negotiated, sharedSecret })
  const noncanonicalHeaders = {
    ...headers, [profile]: headers[profile].replaceAll(', ', ',   '),
  }
  for (const variant of [headers, noncanonicalHeaders]) {
    await verify({ keyShare, sharedSecret, headers: new Headers(variant) })
  }
  return {
    ephemeralScalarHex: scalar(n), ephemeralDidKey: keyShare,
    exporterHex: hex(sharedSecret), acceptSignature: request,
    responseHeaders: headers, equivalentHeaders: noncanonicalHeaders,
  }
}

const opsMac = await macVector(COMMIT_MAC_PROFILE, 2,
  params => createCommitMacHeaders(commit, params),
  params => verifyCommit(commit, { ...head, ...params }),
)
const response = { uri, cid: current.cid.toString(), value: final }
const recordMac = await macVector(RECORD_MAC_PROFILE, 3,
  params => createRecordMacHeaders(uri, current.cid, params),
  params => verifyRecord(response, { ...params, uri }),
)
const frames = []
for await (const chunk of writeRepoStar(commit, [current])) frames.push(chunk)
const archive = Buffer.concat(frames)
const starMac = await macVector(COMMIT_MAC_PROFILE, 4,
  params => createCommitMacHeaders(commit, params),
  async params => {
    const verified = await verifyRepoStarFull([archive], { ...head, ...params })
    assert.equal(verified.records.length, 1)
    assert.equal(verified.records[0].cid.toString(), response.cid)
  },
)

const fixture = {
  generatorVersion: '0.0.0-spaces-alpha-20261124235736',
  writerKem: { scalarHex: scalar(1), didKey: writerKey.did() },
  collection, rkey, repo, space,
  listRepoOps: {
    response: {
      ops: ops.map(op => ({
        ...op, cid: op.cid?.toString() ?? null, prev: op.prev?.toString() ?? null,
      })),
      commit: JSON.parse(lexStringify(commit)),
    },
    mac: opsMac,
    initialDigestHex: hex(new LtHash().digest()),
    finalStateBase64: base64(accumulator.state()),
    finalDigestHex: hex(commit.data),
  },
  getRecord: { response, recordCborHex: hex(current.bytes), mac: recordMac },
  getRepo: { starBase64: base64(archive), mac: starMac },
}
console.log(JSON.stringify(fixture, null, 2))
