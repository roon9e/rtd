# Spec Delta

## REMOVED Requirements

### Requirement: Canonical layer 236

## ADDED Requirements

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
