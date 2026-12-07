# Spec Delta

## ADDED Requirements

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
