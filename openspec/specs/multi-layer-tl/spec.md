# Multi-Layer TL Specification

## Purpose

Defines the runtime behavior of the multi-layer TL model: how inbound requests are
matched to an exact supported layer, how results are encoded back for that layer, and
how unsupported layers are refused without silent coercion.

## Requirements

### Requirement: Exact-profile admission
The system SHALL admit an inbound request only against an exact supported layer
profile. A layer the system does not support SHALL produce an explicit error and SHALL
NOT be treated as, clamped to, or served with the canonical layer.

#### Scenario: Unsupported layer is refused
- **WHEN** a request selects a layer that is not in the supported set
- **THEN** admission fails with an error identifying the unsupported layer and no canonical substitution occurs

#### Scenario: Supported layer is served exactly
- **WHEN** a request selects a supported layer
- **THEN** the request is decoded using that layer's definition and reported as the effective profile

### Requirement: Profile selection through wrappers
The system SHALL determine the request's layer from the innermost layer-selecting
wrapper. Wrappers that do not select a layer SHALL be consumed without changing the
profile. A request whose selectors disagree SHALL be rejected.

#### Scenario: Layer selector sets the profile
- **WHEN** a request is wrapped by a layer-selecting wrapper naming a supported layer
- **THEN** that layer becomes the effective profile for the request

#### Scenario: Conflicting selectors are rejected
- **WHEN** a request carries two layer-selecting wrappers naming different layers
- **THEN** the request is rejected with a conflict error

### Requirement: Layer-independent semantic identity
Each TL definition SHALL have a semantic identity that is stable across layers and
independent of its wire identifier, so that the same definition is recognizable even
when its wire identifier differs between layers.

#### Scenario: Identity survives an identifier change
- **GIVEN** a definition whose wire identifier differs between two supported layers
- **WHEN** both are resolved
- **THEN** they report the same semantic identity and their respective wire identifiers

### Requirement: Per-profile result and update encoding
Results and updates SHALL be encoded for the negotiated profile of the receiving
session. The system SHALL NOT fall back to a canonical encoding when the negotiated
profile cannot represent a value; it SHALL fail closed instead.

#### Scenario: Result encoded for the client's layer
- **WHEN** a handler returns a value for a session that negotiated a non-canonical supported layer
- **THEN** the value is encoded using that session's layer profile and its wire identifiers

#### Scenario: Unrepresentable value fails closed
- **WHEN** a value cannot be represented in the session's negotiated layer
- **THEN** encoding fails with an explicit error rather than emitting a canonical fallback

### Requirement: Freezing and fan-out of values
The system SHALL support freezing a canonical value once and encoding it into any
supported layer profile, producing a per-profile encoding for each target session.

#### Scenario: One value, several profiles
- **GIVEN** one canonical value and two sessions on different supported layers
- **WHEN** the value is fanned out
- **THEN** each session receives an encoding valid for its own layer

### Requirement: Bounded admission
Admission SHALL enforce declared limits on wire size, vector element count, aggregate
element count and nesting depth, and SHALL bound expansion of compressed payloads.

#### Scenario: Oversized request is rejected
- **WHEN** an inbound request exceeds a declared admission limit
- **THEN** admission fails with an error identifying the exceeded limit

#### Scenario: Compression expansion is bounded
- **WHEN** a compressed payload would expand beyond the declared bound
- **THEN** admission fails rather than allocating beyond the bound

### Requirement: Wire-invariant operations
Operations whose wire representation is identical in every supported layer SHALL be
admissible without a negotiated profile.

#### Scenario: Invariant terminal needs no profile
- **WHEN** a request consists solely of a wire-invariant operation
- **THEN** it is admitted and handled without requiring any layer profile

### Requirement: Present-family non-direct route execution
The system SHALL admit and execute a non-direct route — retag, rewrite or policy — when
the definition is present in both the target layer and the canonical layer, producing a
value valid for the target profile per the reviewed conversion. A target-only route SHALL
be served through its registered `old-only` hook when one exists, and SHALL fail closed
otherwise. A route with no representation in the target layer SHALL fail closed.

#### Scenario: Retag route is served
- **WHEN** a request selects an enabled layer whose route re-tags a canonical definition present in that layer
- **THEN** the request is admitted and decoded, and results are encoded with the layer's wire identifier

#### Scenario: Rewrite route re-encodes
- **WHEN** a route's body layout differs between the layer and canonical for the same definition
- **THEN** the value is re-encoded in the layer's field layout

#### Scenario: Policy route converts
- **WHEN** a request's route requires a reviewed conversion between the layer and canonical shapes
- **THEN** the conversion is applied and the value is valid for the negotiated layer

#### Scenario: Absent or target-only route fails closed
- **WHEN** a definition has no route in the selected layer, or exists only in the selected layer with no registered `old-only` hook
- **THEN** admission or encoding fails with an explicit error and no canonical fallback is emitted

#### Scenario: Target-only route is served through its hook
- **WHEN** a definition exists only in the selected layer and a registered `old-only` hook maps it to the canonical class
- **THEN** it is decoded into that canonical value and a matching canonical value is encoded back, with no canonical route fallback

### Requirement: Per-layer coverage over the enabled set
The system SHALL support every present-in-both definition on any enabled layer whose route is
not unavailable, without clamping to the canonical layer.

#### Scenario: Older layer is served
- **WHEN** a request selects an enabled non-canonical layer with a servable route
- **THEN** the request is served on that layer rather than refused or clamped

### Requirement: Required-field route defaulting

The system SHALL admit a historical `channels.toggleForum` request that cannot express the
required `sidebar` field and SHALL default `sidebar` to `false`, and SHALL drop `sidebar` when
encoding the canonical method for 225–232.

#### Scenario: Historical toggle-forum defaults sidebar
- **WHEN** a 225–232 request selects `channels.toggleForum`
- **THEN** it is admitted with `sidebar=false` rather than rejected

### Requirement: Family media projection

The system SHALL project a canonical `messageMediaWidget` to `messageMediaUnsupported` when
encoding it for an exact profile before 233, instead of dropping the media.

#### Scenario: Widget media projects to unsupported
- **WHEN** a canonical message media widget is encoded for a profile in 225–232
- **THEN** a `messageMediaUnsupported` is emitted

#### Scenario: Widget media survives at 233
- **WHEN** a canonical message media widget is encoded for profile 233
- **THEN** the widget is emitted unchanged

### Requirement: Canonical layer 237

The system SHALL use canonical layer 237, with exact profiles 225 through 237 generated, and
SHALL admit a request only against an exact supported profile.

#### Scenario: Canonical is 237
- **WHEN** the generator runs
- **THEN** it reports canonical 237 with layers 225–237 enabled and accepts the reviewed policy

#### Scenario: New optional fields are canonical-only
- **WHEN** a canonical constructor carrying a Layer 237 optional field (for example
  `authorization.sim_bind_primary` or `feed.getFeed.settings`) is encoded for the historical
  profiles
- **THEN** the field is dropped

#### Scenario: Layer 237 updates drop for historical profiles
- **WHEN** a Layer 237 update constructor (`updateSimBindState` or `updateForYouSettings`) is
  encoded for 225–236
- **THEN** the update fails closed rather than being projected

#### Scenario: feedMessages settings defaults for historical profiles
- **WHEN** a profile 235–236 `feed.feedMessages` or `feed.feedMessagesNotModified` is admitted
  without the Layer 237 required `settings` field
- **THEN** the empty `FeedSettings` is supplied so the historical client keeps loading the
  filterless feed

#### Scenario: joinChannel for_news drops for historical profiles
- **WHEN** a canonical `channels.joinChannel` carrying `for_news` is encoded for 225–234
- **THEN** the flag is dropped and the historical wire ID is emitted
