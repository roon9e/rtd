# Spec Delta

## REMOVED Requirements

### Requirement: Canonical layer 234

## ADDED Requirements

### Requirement: Canonical layer 236

The system SHALL use canonical layer 236, with exact profiles 225 through 236 generated, and
SHALL admit a request only against an exact supported profile.

#### Scenario: Canonical is 236
- **WHEN** the generator runs
- **THEN** it reports canonical 236 with layers 225–236 enabled and accepts the reviewed policy

#### Scenario: New optional fields are canonical-only
- **WHEN** a canonical constructor carrying a Layer 235/236 optional field or list is encoded for
  the historical profiles
- **THEN** the field or list is dropped

#### Scenario: Layer 235 updates drop for historical profiles
- **WHEN** a Layer 235 update constructor is encoded for 225–234
- **THEN** the update fails closed rather than being projected

#### Scenario: joinChannel for_news drops for historical profiles
- **WHEN** a canonical `channels.joinChannel` carrying `for_news` is encoded for 225–234
- **THEN** the flag is dropped and the historical wire ID is emitted
