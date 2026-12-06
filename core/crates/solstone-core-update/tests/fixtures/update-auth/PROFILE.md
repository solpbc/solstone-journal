# solpbc-update-auth/1 — wire profile

Version 1 · December 2026 · sol pbc

An update authorization: a post-quantum signature, in addition to each platform's existing native signature, that names exactly which bytes may be installed for one product, lane and release. This document is byte-exact. The reference codec is `src/cbor.rs` and `src/profile.rs`. The conformance fixture is described in `fixture/README.md`.

## 1. Encoding

- **CBOR, deterministic** (RFC 8949 §4.2.1): shortest-form integers and lengths, definite lengths only, map keys sorted bytewise by their encoding.
- Permitted items: unsigned integer, negative integer (only the COSE `alg` value), byte string, UTF-8 text string, array, map, and tag 18 (only on the outer COSE_Sign1). No floats, simple values, other tags or indefinite lengths.
- **A verifier decodes strictly and refuses any input that is not exactly its own deterministic re-encoding.** It also refuses duplicate map keys and trailing bytes.
- Bounds are checked before or during decoding: nesting depth 16, at most 16,384 decoded items, and the per-document byte limits in § 9.
- Payload maps carry **exactly** the keys listed below, no more and no fewer. An extension is a new `v`.

## 2. COSE_Sign1

```
18([ protected: bstr .cbor { 1: -49, 4: kid, 16: typ },
     unprotected: {},
     payload: bstr .cbor <payload map>,
     signature: bstr .size 3309 ])
```

- `1` alg = **−49**, ML-DSA-65 (RFC 9964). `4` kid = 32-byte key ID (§ 3). `16` typ (RFC 9596). The protected header holds exactly these three entries.

| document | typ | signed by |
|---|---|---|
| offer | `application/vnd.solpbc.update-offer.v1+cbor` | a release signer named in the current policy |
| policy | `application/vnd.solpbc.update-policy.v1+cbor` | the current root |
| root transition | `application/vnd.solpbc.update-root-transition.v1+cbor` | old root **and** new root (§ 6) |
| ceremony proof | `application/vnd.solpbc.update-ceremony-proof.v1+text` | the key being proven; never valid as any other document |

- The unprotected header is the empty map. Nothing is read from it.
- The signing input is the RFC 9052 §4.4 `Sig_structure`: `["Signature1", protected, h'', payload]`, deterministically encoded. **External AAD is empty and the ML-DSA context is empty (pure FIPS 204).**
- The payload is used exactly as embedded. A detached payload is refused.

## 3. Keys and key IDs

- Public key: the raw 1,952-byte FIPS 204 ML-DSA-65 encoding. **No SPKI.**
- **kid = SHA-256(raw public key)**, 32 bytes. A kid only selects among keys the verifier already trusts and never conveys trust.
- Private key at rest: the 32-byte FIPS 204 seed ξ.

## 4. Policy payload (root-signed)

| key | type | rule |
|---|---|---|
| `v` | uint | 1 |
| `root_generation` | uint ≥ 1 | the generation of the signing root (the compiled root is 1) |
| `root_kid` | bstr 32 | equals the header kid and the trusted root's kid |
| `generation` | uint ≥ 1 | never decreases |
| `issued` | uint | Unix seconds |
| `expires` | uint | `issued < expires ≤ issued + 90 days` (**hard maximum**) |
| `signers` | array 1..16 | sorted by `kid`, unique |
| `revoked` | array 0..256 of bstr 32 | sorted, unique, disjoint from `signers[].kid` and `root_kid` |

Each signer: `{ "kid": bstr 32 = SHA-256(public_key), "public_key": bstr 1952, "role": "release", "scopes": [...] }`. A signer kid never equals `root_kid`. `scopes` is an array of 1..16, sorted by product, with unique products.

Each scope: `{ "arches": [...], "lanes": [...], "product": text }`. `lanes` has 1..8 tokens and `arches` holds `aarch64` and/or `x86_64`. Both are sorted and unique. Tokens match `[a-z0-9][a-z0-9._-]{0,63}`.

## 5. Offer payload (signer-issued)

| key | type | rule |
|---|---|---|
| `v` | uint | 1 |
| `product` | token | equals what the client asked for |
| `lane` | token | equals what the client asked for |
| `policy_generation` | uint ≥ 1 | ≤ the verifier's accepted policy generation |
| `sequence` | uint ≥ 1 | strictly increasing per (product, lane) |
| `issued` | uint | Unix seconds |
| `expires` | uint | `issued < expires ≤ issued + 30 days` (**hard maximum**) |
| `release` | map | `{ "coordinate": text, "revision": uint, "version": [uint, uint, uint] }` |
| `targets` | array 1..256 | sorted by `path`, unique paths |
| `advisories` | array 0..1 | the signed security advisory this offer was issued with |

- `coordinate` is `"{a}.{b}.{c}"` when `revision` is 0, otherwise `"{a}.{b}.{c}-r{revision}"`. Releases order numerically by `(version, revision)`. For product `solstone-linux-tree`, `revision ≥ 1`.
- Each target is `{ "arch", "kind", "length", "path", "sha256" }`:
  - `path`: at most 255 bytes, relative to the update origin root, with no leading `/`. It is made of `/`-separated segments of `[A-Za-z0-9._+-]+`, none `.` or `..`.
  - `kind`: a token whose meaning is the verifier's.
  - `arch`: `any`, `x86_64` or `aarch64`. Every non-`any` arch must be in the signer's scope.
  - `length` and `sha256` (bstr 32) describe the exact bytes.
- Each advisory is `{ "length", "path", "sequence" ≥ 1, "sha256" }`. Its path is a safe relative path and is not also a target path. The release targets are fixed per coordinate. The advisory may advance between issuances of the same release.

## 6. Root transition

A transition is a CBOR **array of exactly two** COSE_Sign1 objects, both typ transition, with **byte-identical payloads**. The first is signed by the old root (header kid = `from_kid`), the second by the new root (header kid = `to_kid`).

| key | type | rule |
|---|---|---|
| `v` | uint | 1 |
| `from_generation` | uint ≥ 1 | the trusted root's generation |
| `to_generation` | uint | `from_generation + 1` |
| `from_kid` | bstr 32 | |
| `to_kid` | bstr 32 | SHA-256 of `to_public_key`, ≠ `from_kid` |
| `to_public_key` | bstr 1952 | |
| `issued` | uint | Unix seconds |

The root has **no expiry**. A transition is historical continuity and does not expire. Only a current policy grants admission.

## 7. Trust bundle (unsigned container)

`{ "policy": bstr, "transitions": [bstr, ...], "v": 1 }`. Each bstr holds one exact encoded document. `transitions` is the complete chain from generation 1, in order, at most 64 entries. The container has no authority of its own.

## 8. Verification (normative)

1. **Root.** Start from the persisted highest accepted root, or the compiled generation-1 root. Every transition entry must be well formed, with two signatures, the transition type and identical payloads, and the entries must run contiguously from `from_generation` 1. Skip entries below the current generation. For the rest, both signatures must verify (old root, then `to_public_key`) and `from_kid` must match. Persist the new root.
2. **Policy.** It verifies under the current root, and its `root_kid` and `root_generation` match. `generation` is at least the persisted one (if equal, the bytes are identical). `issued ≤ now + 300 s` and `now < expires`.
3. **Offer.**
   - The header kid is a policy signer that is not revoked and is not the root. Its scope covers the product, the lane and every target arch, and the signature verifies.
   - `issued ≤ now + 300 s`, `now < expires`, and `policy_generation ≤ policy.generation`.
   - `sequence` is at least the persisted one (if equal, the bytes are identical). On a managed update the release is not lower than the installed floor.
4. **Bytes.** Before first use, the exact bytes match the `length` and `sha256` of the target at that path, and the target's arch is `any` or the host's. The native signature check still runs.

## 9. Limits

| item | limit |
|---|---|
| offer | 131,072 B |
| policy | 65,536 B |
| transition | 16,384 B |
| trust bundle | 1,048,576 B |
| ceremony proof | 16,384 B |
| decoded CBOR items per document | 16,384 |
| nesting depth | 16 |
