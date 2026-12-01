# Proposal

## Why

The `td` reference advanced its canonical schema to **TL layer 234** (the `ready` branch used for
229–233 no longer exists upstream, so the import pins TDesktop `dev@cfcbbde`). `rtd` mirrors `td`'s
canonical layer, and that layer gates admission, per-profile encoding and the client's
`invokeWithLayer`, so `rtd` must track it.

## What Changes

- Import `layer-234.tl` (locked commit/blob/SHA-256) and move `canonical_layer` to 234 in
  `schema/layers/manifest.json` and `schema/rtd.json`; enable 225–234.
- Keep `td`'s reviewed `policy.json` unchanged (313 entries; layer 234 adds no `Update`
  constructor and no required request field, so there are no new obligations).
- Regenerate `rtd-tg` and `rtd-tlprofile`; keep the tenth exact profile within the locked budget
  and update the pinned fixtures.

## Capabilities

### Modified Capabilities

- `multi-layer-tl`: canonical layer becomes 234.

## Impact

- **Crates**: `rtd-codegen`, `rtd-tg`, `rtd-tlprofile` (generated), `rtd-client`/`rtd-server`/`rtd-edge`
  tests that pin the canonical layer.
- **Non-goals**: the frozen edge keeps its configured layer; the MTProto service schema (`mt.tl`) is
  unchanged in 234.
