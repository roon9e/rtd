# Proposal

## Why

The `td` reference advanced its canonical schema to **TL layer 237**
(`feat/canonical-layer-237`: `067220c6e` "upgrade canonical schema to Layer 237"). `rtd` mirrors
`td`'s canonical layer, and that layer gates admission, per-profile encoding and the client's
`invokeWithLayer`, so `rtd` must track it.

## What Changes

- Import `layer-237.tl` (locked commit/blob/SHA-256) and move `canonical_layer` to 237 in
  `schema/layers/manifest.json` and `schema/rtd.json`; enable 225–237.
- Adopt `td`'s reviewed policy: 353 → **381 entries** (24 update drops and 4 required-field
  defaults).
- Regenerate `rtd-tg` and `rtd-tlprofile`; the thirteenth exact profile raises the sidecar byte
  ceiling (16 → 20 MiB); the line ceiling is unchanged.
- Add the generator support the new compound required-field default needs: a `default` obligation
  whose canonical field type is a concrete class now substitutes that class's zero literal.
- Shrink the generated `Object`/`Method` decoders to a thin per-id dispatch so a deeply nested
  `invokeWithLayer` chain no longer overflows the stack in a debug build.

## Capabilities

### Modified Capabilities

- `multi-layer-tl`: canonical layer becomes 237.
- `tl-codegen`: the enabled set becomes 225–237.

## Impact

- **Crates**: `rtd-codegen`, `rtd-tg`, `rtd-tlprofile` (generated), `rtd-json` (generated).
- **Non-goals**: the frozen edge keeps its configured layer; the MTProto service schema (`mt.tl`)
  is unchanged in 237.
