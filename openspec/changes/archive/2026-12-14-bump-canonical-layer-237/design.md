# Design

## Decision record: canonical layer 236 → 237

Canonical-layer bumps are accepted only as their own change with a checked-in decision record and
green cross-implementation tests. This is that record.

## Source

- Repository: `https://github.com/telegramdesktop/tdesktop.git`, source
  `Telegram/SourceFiles/mtproto/scheme/api.tl`, default branch (`dev`):
  - Layer 237 commit `0828b3c121778001ff9402e18473d1d5f9d8d20d` (blob
    `ccd931442cfd1e79ec3b2130a189f33163f94dbd`, normalized SHA-256
    `8d4e3e6ff6ab3c1ff76673d61b8c8d7070d99b62400c0d72a3954a742cdcdf63`).
- `td`'s review lives at `_schema/layers/LAYER237_REVIEW.md`. `rtd`'s `schema/layers/layer-237.tl`,
  the manifest commit/blob/SHA-256 per layer and `policy.json` match the `td` reference
  byte-for-byte.

## Schema delta (relative to 236)

Retags three definitions, keeps one wire id while adding an optional flag, and adds the SIM-bind
and feed-settings surface including two `Update` constructors.

- `authorization#ad01d61d` keeps its id and adds an optional `sim_bind_primary:flags.6?true`.
- `feed.feedMessagesNotModified#db1a3503 → #c7a196e2` and `feed.feedMessages#dcf754b9 → #b5704d14`
  add a required `settings:FeedSettings`.
- `feed.getFeed#7e76d7d3 → #9be28f71` adds optional `settings:flags.4?FeedSourcesSettings`.
- New SIM-bind family: `updateSimBindState`, `inputSimInfo`,
  `inputSimBindDiagnosticSubscription/-Event`, `account.simBindState/-Challenge`,
  `account.requestSimBind/-Outbound`, `account.confirmSimBind/-Outbound`, `account.getSimBindState`,
  `account.reportSimState`, `account.reportSimBindDiagnostics`.
- New feed-settings family: `updateForYouSettings`, `feedSourcesSettings`, `feedSettings`,
  `inputFeedPost/Text`, `feed.hiddenChannel(s)`, `feed.getSettings`, `feed.setSelectedTab`,
  `feed.setExpandedView`, `feed.setForYouSettings`, `feed.translatePosts`,
  `feed.getHiddenChannels`, `feed.setChannelHidden`.

## Compatibility decisions (reviewed in `LAYER237_REVIEW.md`, adopted verbatim)

- `updateSimBindState` and `updateForYouSettings` → **drop** for 225–236 by the generic non-wallet
  update-projection default.
- `authorization.sim_bind_primary` and `feed.getFeed.settings` → **drop** for the historical
  profiles by the generic optional-field default.
- `feed.feedMessages.settings` / `feed.feedMessagesNotModified.settings` → **default** to the empty
  `FeedSettings` for 235–236: those clients implied the filterless feed, so rejecting would leave
  them unable to load it.
- Retagged `feed.feedMessages` / `feed.feedMessagesNotModified` / `feed.getFeed` → decoded through
  the generic body mapping; the canonical encoder emits the historical id. No alias, no byte
  bridge.
- New SIM-bind and feed-settings definitions → **unavailable** in the historical profiles.

Policy: 353 → **381 entries** (24 update drops and four required-field defaults); no key becomes
stale. No `Update`'s `pts`/`pts_count` changes and the MTProto transport schema is unchanged.

## Codegen changes

- A `default` required-field obligation whose canonical field type is a concrete
  single-constructor class previously failed closed ("no scalar default"). The generator now
  builds the class's zero-value struct literal (`class_defaults`) and substitutes it; scalars,
  strings/bytes and vectors keep their existing zeros, and a non-representable field (a union,
  `Object`, `Method`, a cycle) still fails closed.
- `Object::decode_with_id` and `Method::decode_with_id` are now a thin table of calls to
  per-constructor helpers. Inlining every constructor's temporaries into the dispatcher made its
  debug-build stack frame ~204 KiB, so a nine-deep `invokeWithLayer` chain overflowed the default
  2 MiB test-thread stack once Layer 237 enlarged the match. The frame is now a few dozen bytes.

## Budget

The generated sidecar measures **17,153,255 bytes / 537,376 lines** with the thirteenth exact
profile. The byte ceiling rises **16 → 20 MiB**; the line ceiling stays 550k.

## Verification

- Schema/policy parity with `td`: layer files 225–237 and `policy.json` hash-equal; manifest
  commit/blob/SHA-256 per layer equal; canonical 237 in both.
- `rtd-codegen verify` and `generate` report `canonical=237 enabled=[225..237]` and accept the
  policy with no stale or unresolved obligation.
- `cargo fmt --check`, `clippy -D warnings`, `workspace test --locked`, and the
  generation-freshness check are green.

## Risks / Trade-offs

- [Version skew] A gramsrv core pinned to an older `td` is unaffected; the frozen edge keeps its
  configured layer. Only the client default rises to 237.
- [Budget] A thirteenth exact profile plus larger canonical layers pushes bytes past 16 MiB; the
  byte ceiling is raised deliberately.
