# Spec Delta

## REMOVED Requirements

### Requirement: Canonical layer 233

## ADDED Requirements

### Requirement: Canonical layer 234

The system SHALL use canonical layer 234, with exact profiles 225 through 234 generated, and
SHALL admit a request only against an exact supported profile.

#### Scenario: Canonical is 234
- **WHEN** the generator runs
- **THEN** it reports canonical 234 with layers 225–234 enabled and accepts the reviewed policy

#### Scenario: New optional fields are canonical-only
- **WHEN** a canonical constructor carrying a Layer 234 optional field or list is encoded for 225–233
- **THEN** the field or list is dropped
