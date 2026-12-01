# Tasks

## 1. Schema

- [x] 1.1 Import `layer-234.tl` and set `canonical_layer` 234 in the manifest and `rtd.json`
- [x] 1.2 Enable layers 225–234 and confirm `td`'s 313-entry `policy.json` is unchanged

## 2. Generation

- [x] 2.1 Regenerate `rtd-tg`/`rtd-tlprofile` for the tenth profile
- [x] 2.2 Confirm the sidecar stays within the locked budget (15,235,696 bytes / 467,035 lines;
      no ceiling change needed)
- [x] 2.3 Update pinned fixtures/tests (canonical layer, enabled set, `Config.fpnv_allowed`,
      invariant-terminal behavior, Layer 234 optional-field drop)
- [x] 2.4 Update docs and the `multi-layer-tl` spec to 234

## 3. Verification

- [x] 3.1 Confirm schema/policy/manifest parity with `td`
- [x] 3.2 `rtd-codegen verify` and `generate` report canonical 234
- [x] 3.3 Full workspace gate (`fmt`, `clippy -D warnings`, `test --locked`, generation freshness)
