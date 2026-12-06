# solpbc-update-auth/1 conformance fixture

**Test authority only.** Every key here is derived from a published label (`seed = SHA-256("solpbc-update-auth/1 TEST KEY <name>")`), and its seed is listed in `vectors.json`. No production build may trust these keys.

`vectors/vectors.json` lists:

- `keys`: name, seed label, seed (hex) and kid for `root-1`, `root-2`, `leaf-1`, `leaf-2` and `other`. Raw 1,952-byte public keys are in `vectors/keys/`.
- `cases`: each gives `root_pub` (always `keys/root-1.pub`, generation 1), a trust `bundle`, an optional `offer`, the `product` and `lane` the client asks for, `now` (Unix seconds) and `expect`.
- `byte_cases`: an offer, a target `path`, the `staged` bytes to check against it, and `expect`.

`expect` is `accept`, `refuse` or `refuse:<code>`. The codes are the reference implementation's and are informative only. Another verifier need only agree on accept versus refuse.

Coverage:
- **Accepted:** the baseline; leaf rotation by a newer policy; root transition 1→2 followed by a policy under root 2.
- **Refused, policy and root:** a revoked leaf; an expired, future-dated or over-90-day policy; a policy signed by a leaf; root 2 without its transition. Transitions that are single-signed, have the wrong second signer, have mismatched payloads, or do not start from the trusted root.
- **Refused, offers:**
  - wrong lane or product asked; signer out of scope for the lane or arch; signed by the root; unknown signer;
  - a tampered payload or signature; over-30-day validity; future-dated; naming a newer policy; a Linux revision of 0;
  - a non-empty unprotected header; ML-DSA-44's alg; the wrong typ; a validly signed but non-deterministic payload; an unknown field;
  - path traversal; a duplicate target; a coordinate that disagrees with its tuple; sequence 0.
- **Bytes:** matching target, matching advisory, mismatched bytes.

The fixture is regenerated with `make fixture`. The generator (`examples/vectors.rs`) asserts every expectation against the reference verifier before writing `vectors.json`. Signatures are randomized, so a regeneration changes the signature bytes but not the expectations.
