# Design

## Decision record: canonical layer 233 → 234

Canonical-layer bumps are accepted only as their own change with a checked-in decision record and
green cross-implementation tests. This is that record.

## Source

- Repository: `https://github.com/telegramdesktop/tdesktop.git`, source
  `Telegram/SourceFiles/mtproto/scheme/api.tl`, default-branch (`dev`) commit
  `cfcbbde709c87f4043b2cd12c4a758b592bb801e` (git blob
  `b9c404bb5d20379226a79b10d2c6900a2d074e9a`, normalized SHA-256
  `4f9282f98a5c4044abcbec290143e62ba744a0dcb48b2f5d2f37f7af15b7d454`). The `ready` branch used as
  the provenance ref for 229–233 no longer exists upstream, so this import pins `dev`.
- `td`'s review lives at `_schema/layers/LAYER234_REVIEW.md`. `rtd`'s `schema/layers/layer-234.tl`,
  the manifest commit/blob/SHA-256 per layer and `policy.json` match the `td` reference
  byte-for-byte.

## Schema delta (relative to 233)

29 definitions added, 20 changed. No field is removed or retyped and no `Update` constructor is
added.

Three constructors keep their wire ID and only add optional flags:

- `config#cc1a241e` gains `fpnv_allowed:flags.17?true`.
- `payments.getResaleStarGifts#7a5fa236` gains `ton_only:flags.6?true`, `fragment_only:flags.7?true`.
- `walletTransaction#952dc143` gains `suspected_spam:flags.8?true`.

The other seventeen are retagged and add optional flags or lists, including the `topics`
`Vector<ForumTopic>` now carried by `messages.dialogs`/`dialogsSlice`/`peerDialogs` and the four
`updates.*Difference*` results. New families: AI-compose (`aicompose.setChatStyle`,
`inputAiComposeStyle`), the onchain star-gift `payments.*` family, `walletOnchainGiftAction*` plus
`walletTransactionPeerOnchainGift`, transcription models, and the
`messageActionBotInvite`/`messageActionStarGiftOnchainOffer` actions. Because every added member is
optional and each reused ID already carries a `flags:#` word, a historical reader ignores the new
bits and the sparse codec projects them away for 225–233.

## Compatibility decisions (reviewed in `LAYER234_REVIEW.md`, adopted verbatim)

- New optional flags and lists on existing constructors → **drop** for 225–233 (generic
  optional-field default). Layout, transcription, AI-compose, onchain-sale or anti-spam metadata
  with no permission, consent, credential or PTS meaning.
- Retagged canonical constructors in 225–233 → decoded through the generic body mapping; the
  canonical encoder emits the historical ID. No alias and no byte bridge.
- New canonical-only definitions (onchain star-gift, wallet onchain-action, AI-compose,
  transcription models, new actions) → **unavailable** in 225–233.
- `help.getConfig` drops out of the wire-invariant terminal set because `Config` gains
  `fpnv_allowed`; an unprofiled admission now requires an exact profile, and the invariant path is
  exercised by `help.getNearestDc`, which is wire-identical across 225–234.

Policy: 313 entries retained unchanged (zero stale, zero new). No hook is added or removed.

## Budget

The generated sidecar measures **15,235,696 bytes / 467,035 lines** with the tenth exact profile,
within the existing 16 MiB / 500k-line ceiling, so no budget change is needed. (`td` adds its
tenth profile while keeping the byte budget; `rtd` also keeps its line ceiling.)

## Verification

- Schema/policy parity with `td`: layer files 225–234 and `policy.json` hash-equal; manifest
  commit/blob/SHA-256 per layer equal; canonical 234 in both.
- `rtd-codegen verify` and `generate` report `canonical=234 enabled=[225..234]` and accept the
  policy with no stale or unresolved obligation.
- `cargo fmt`, `clippy -D warnings`, `workspace test --locked`, and the generation-freshness check
  are green.

## Risks / Trade-offs

- [Version skew] A gramsrv core pinned to `td v1.7.0` (229) is unaffected; the edge keeps its
  configured layer. Only the client default rises to 234.
- [Budget] A tenth profile plus a larger canonical layer is the largest regeneration so far; the
  line ceiling is raised deliberately, not the byte ceiling.
