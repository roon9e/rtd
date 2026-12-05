# Proposal

## Why

The `td` reference advanced its canonical schema through **TL layer 235 and layer 236**
(`feat/canonical-layer-235-236`: `c8cfd1707` "upgrade canonical schema to Layer 236", followed by
`5cafa397c` wire oracles and `ba0f4eb05` review notes). `rtd` mirrors `td`'s canonical layer, and
that layer gates admission, per-profile encoding and the client's `invokeWithLayer`, so `rtd` must
track it.

## What Changes

- Import `layer-235.tl` and `layer-236.tl` (locked commit/blob/SHA-256) and move `canonical_layer`
  to 236 in `schema/layers/manifest.json` and `schema/rtd.json`; enable 225–236.
- Adopt `td`'s reviewed policy: 313 → **353 entries** (Layer 235 adds 40 update drops and two
  re-keyed `channels.joinChannel` result adapters, dropping two stale result keys; Layer 236 adds
  none).
- Regenerate `rtd-tg` and `rtd-tlprofile`; the twelfth exact profile raises the sidecar line
  ceiling (500k → 550k), the byte ceiling is unchanged.
- Update the hand-written `rtd-client::message::join_channel` helper for the new required
  `for_news` flag.

## Capabilities

### Modified Capabilities

- `multi-layer-tl`: canonical layer becomes 236.
- `tl-codegen`: the enabled set becomes 225–236.

## Impact

- **Crates**: `rtd-codegen`, `rtd-tg`, `rtd-tlprofile` (generated), `rtd-client` (hand-written
  `join_channel`).
- **Non-goals**: the frozen edge keeps its configured layer; the MTProto service schema (`mt.tl`)
  is unchanged in 235/236.
