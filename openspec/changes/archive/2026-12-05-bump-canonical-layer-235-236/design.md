# Design

## Decision record: canonical layer 234 → 236

Canonical-layer bumps are accepted only as their own change with a checked-in decision record and
green cross-implementation tests. This is that record. Layers 235 and 236 arrive together from the
same `td` review window, so they are one change.

## Source

- Repository: `https://github.com/telegramdesktop/tdesktop.git`, source
  `Telegram/SourceFiles/mtproto/scheme/api.tl`, default branch (`dev`):
  - Layer 235 commit `38dc2f5bb8ddbf4ff94bbbab86147df1b642a581` (blob
    `067dfb1d894e8975b604da1495e24cb3ccb367f4`, normalized SHA-256
    `01fecf7edd1d863bd590d77e9c549cf705c41ebfd8082916d7825abb79e40db7`).
  - Layer 236 commit `69d6e8cecd1ce6f8c8064e7805009fdf9c8bbd03` (blob
    `225fb5a7082b687ab4654c2b2b6d6b2947d9fd42`, normalized SHA-256
    `8a1c4c46f42ec4dc4ce837284494a98b019ae6e8cbcfcf710a39fccdb21dcf41`).
- `td`'s review lives at `_schema/layers/LAYER235_REVIEW.md` and `LAYER236_REVIEW.md`. `rtd`'s
  `schema/layers/layer-235.tl`, `layer-236.tl`, the manifest commit/blob/SHA-256 per layer and
  `policy.json` match the `td` reference byte-for-byte.

## Schema delta

### Layer 235 (relative to 234)

Adds the feed, bot-profile-widget, voip and resale-merged families and changes six definitions. No
field is removed or retyped.

- Same wire ID, optional flags only: `dialog#fc89f7f3` gains `spam:flags.7?true`;
  `peerSettings#2441c84b` gains `spam:flags.21?true`; `starGift#313a9547` gains `new:flags.14?true`.
- Retagged with optional fields: `userFull#b90c2afd → #12c774ad` gains
  `bot_profile_widget:flags2.28?BotProfileWidget`; `inputMessageReadMetric#402b4495 → #ea8fc40d`
  gains the `recommendation_*`/`surface`/`event_time` fields; `channels.joinChannel#7f6a1e22 →
  #416cb50c` gains `for_news:flags.0?true`.
- Four new updates: `updateBotProfileWidgetQuery`, `updateBotProfileWidgetData`,
  `updateBotProfileWidget`, `updateReadFeed`.

### Layer 236 (relative to 235)

Adds wallet-staking and `feed.getSponsoredMessages` and retags one definition:
`messages.sponsoredMessages#ffda656d → #9aa4ce9f` gains `first_after_posts:flags.3?int`. It adds no
`Update` constructor and no required request field.

## Compatibility decisions (reviewed in `LAYER235_REVIEW.md` / `LAYER236_REVIEW.md`, adopted verbatim)

- New optional fields and lists on existing constructors → **drop** for the historical profiles by
  the generic optional-field default. Anti-spam, layout, recommendation and ad-placement metadata
  with no permission, consent, credential or PTS meaning.
- Four Layer 235 updates → **drop** for 225–234 (canonical-only, no PTS/QTS meaning a historical
  client can apply), matching every non-wallet update since Layer 230.
- `channels.joinChannel` keeps its Layer 225 result adapters
  (`layerAdaptChatInviteJoinResultToUpdates` / `layerAdaptUpdatesToChatInviteJoinResult`) re-keyed
  to the new canonical shape; `for_news` drops for 225–234.
- Retagged canonical constructors in historical profiles → decoded through the generic body
  mapping; the canonical encoder emits the historical ID. No alias and no byte bridge.
- New canonical-only definitions (feed, bot-profile-widget, voip, resale-merged, wallet-staking,
  feed-sponsored) → **unavailable** in the historical profiles.

Policy: 313 → **353 entries** (40 update drops and two re-keyed `joinChannel` result adapters; two
old result keys become stale). No `Update`'s `pts`/`pts_count` changes and the MTProto transport
schema is unchanged.

## Budget

The generated sidecar measures **16,565,539 bytes / 515,895 lines** with the twelfth exact profile.
Bytes stay within the existing 16 MiB ceiling; the line ceiling is raised **500k → 550k**. (`td`
adds its profiles while keeping the byte budget; `rtd` keeps the byte ceiling and raises only the
line ceiling.)

## Verification

- Schema/policy parity with `td`: layer files 225–236 and `policy.json` hash-equal; manifest
  commit/blob/SHA-256 per layer equal; canonical 236 in both.
- `rtd-codegen verify` and `generate` report `canonical=236 enabled=[225..236]` and accept the
  policy with no stale or unresolved obligation.
- `cargo fmt`, `clippy -D warnings`, `workspace test --locked`, and the generation-freshness check
  are green.

## Risks / Trade-offs

- [Version skew] A gramsrv core pinned to `td v1.7.0` (229) is unaffected; the edge keeps its
  configured layer. Only the client default rises to 236.
- [Budget] A twelfth exact profile plus two larger canonical layers is the largest regeneration so
  far; the line ceiling is raised deliberately, not the byte ceiling.
