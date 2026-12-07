# client-media-helpers Specification

## Purpose
Defines file-id, thumbnail and deep-link helpers for the client.

## Requirements

### Requirement: File ids

The client SHALL encode and decode Bot-API/TDLib file ids and convert them to input file
locations.

#### Scenario: File id round-trips
- **WHEN** a file id is decoded and re-encoded
- **THEN** the bytes are identical to the original

### Requirement: Thumbnail expansion

The client SHALL reconstruct a displayable JPEG from a stripped thumbnail.

#### Scenario: Stripped thumbnail expands
- **WHEN** a stripped thumbnail is expanded
- **THEN** the result is a valid JPEG with the stripped bytes reinserted

### Requirement: Deep links

The client SHALL parse Telegram deep links into typed referrals.

#### Scenario: A resolve link parses
- **WHEN** a `t.me/<username>` link is parsed
- **THEN** the result is a `Resolve` referral

### Requirement: Private post links

The client SHALL parse the private-post deep-link forms (`https://t.me/c/<channel_id>[/<post_id>]`
and `tg://privatepost?channel=<channel_id>&post=<post_id>`) into a typed referral carrying the
numeric channel id and the optional post id, leaving username and invite resolution unchanged.

#### Scenario: A private post link parses
- **WHEN** a `https://t.me/c/2941121338/179705` link is parsed
- **THEN** the result is a private-post referral with channel id `2941121338` and post id `179705`

#### Scenario: A channel-only link parses
- **WHEN** a `https://t.me/c/2941121338` link is parsed
- **THEN** the result is a private-post referral with channel id `2941121338` and no post id

#### Scenario: A `tg://` private post link parses
- **WHEN** a `tg://privatepost?channel=2941121338&post=179705` link is parsed
- **THEN** the result is a private-post referral with channel id `2941121338` and post id `179705`

#### Scenario: Username links are unaffected
- **WHEN** a `https://t.me/durov` link is parsed
- **THEN** the result is still a username `Resolve` referral
