# Tasks

## 1. Schema

- [x] 1.1 Import `layer-237.tl` and set `canonical_layer` 237 in the manifest and `rtd.json`
- [x] 1.2 Enable layers 225–237 and adopt `td`'s 381-entry `policy.json`

## 2. Generation

- [x] 2.1 Support a `default` required-field obligation on a concrete class (the empty
      `FeedSettings`) in the profile decoder
- [x] 2.2 Regenerate `rtd-tg`/`rtd-tlprofile`/`rtd-json` for the thirteenth profile
- [x] 2.3 Raise the sidecar byte ceiling 16 → 20 MiB (line ceiling unchanged); confirm the sidecar
      fits (17,153,255 bytes / 537,376 lines)
- [x] 2.4 Update pinned fixtures/tests (canonical layer, enabled set, policy size)

## 3. Robustness

- [x] 3.1 Make `Object`/`Method` `decode_with_id` a thin per-id dispatch so the generated
      dispatcher frame is small
- [x] 3.2 Confirm a nine-deep `invokeWithLayer` chain decodes within the default 2 MiB test stack

## 4. Verification

- [x] 4.1 Confirm schema/policy/manifest parity with `td`
- [x] 4.2 `rtd-codegen verify` and `generate` report canonical 237
- [x] 4.3 Full workspace gate (`fmt`, `clippy -D warnings`, `test --locked`, generation freshness)
