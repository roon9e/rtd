# Spec Delta

## MODIFIED Requirements

### Requirement: Peer addressing

The CLI SHALL accept a target peer given as a username, a `t.me` link (including a private-post
link), a numeric id, a phone number, or the account itself, and SHALL resolve it to an actionable
reference, caching resolved peers for reuse.

#### Scenario: Username resolution
- **WHEN** a command targets `@someuser`
- **THEN** the peer is resolved and the command acts on it

#### Scenario: Self target
- **WHEN** a command targets the account itself
- **THEN** it acts on the Saved Messages peer

#### Scenario: Private chat link resolution
- **WHEN** a command targets `https://t.me/c/2941121338/179705`
- **THEN** the channel is resolved from the private-post link and the command acts on that chat

## ADDED Requirements

### Requirement: Linked message fetch

The CLI SHALL fetch the message a private-post link points at, resolving the channel from the link
and returning the referenced post as a curated message record.

#### Scenario: A linked post is fetched
- **WHEN** a command is given a private-post link that includes a post id
- **THEN** the referenced message of the linked channel is returned as a record

#### Scenario: A link without a post id is rejected
- **WHEN** a command is given a private-post link that has no post id
- **THEN** the command reports that a message id is required
