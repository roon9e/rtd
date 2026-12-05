# Tasks

## 1. Schema

- [x] 1.1 Import `layer-235.tl` and `layer-236.tl` and set `canonical_layer` 236 in the manifest and
      `rtd.json`
- [x] 1.2 Enable layers 225–236 and adopt `td`'s 353-entry `policy.json`

## 2. Generation

- [x] 2.1 Regenerate `rtd-tg`/`rtd-tlprofile` for the twelfth profile
- [x] 2.2 Raise the sidecar line ceiling to 550k (byte ceiling unchanged); confirm the sidecar fits
      (16,565,539 bytes / 515,895 lines)
- [x] 2.3 Update pinned fixtures/tests (canonical layer, enabled set, policy size, `joinChannel`
      `for_news` drop)
- [x] 2.4 Update the hand-written `rtd-client::message::join_channel` helper and docs/specs to 236

## 3. Verification

- [x] 3.1 Confirm schema/policy/manifest parity with `td`
- [x] 3.2 `rtd-codegen verify` and `generate` report canonical 236
- [x] 3.3 Full workspace gate (`fmt`, `clippy -D warnings`, `test --locked`, generation freshness)
