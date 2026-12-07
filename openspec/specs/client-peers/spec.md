# client-peers Specification

## Purpose
Defines peer resolving, caching and member management.

## Requirements

### Requirement: Peer resolution and caching

The client SHALL resolve users, chats and channels to entities carrying an access hash and SHALL
cache them, refreshing the cache from updates.

#### Scenario: Username resolves
- **WHEN** a caller resolves a username
- **THEN** the manager returns an entity with a usable `InputPeer`

#### Scenario: Update refreshes a peer
- **WHEN** an update changes a cached peer
- **THEN** the cached entity is replaced

### Requirement: Member management

The client SHALL provide channel/chat member iteration and right checks.

#### Scenario: Members are iterated
- **WHEN** a caller iterates channel members
- **THEN** pages of members are returned via the query iterators

### Requirement: Private channel resolution by id

The client SHALL resolve a numeric private-channel id to an entity carrying a usable
`InputPeerChannel`, returning the cached entity when present and otherwise populating the cache
from the account's dialogs (`messages.getDialogs`), and SHALL fail rather than invent an access
hash when the account has no access to the channel.

#### Scenario: A cached channel resolves directly
- **WHEN** a private channel id is resolved and its entity is already cached
- **THEN** the cached `InputPeerChannel` with its access hash is returned without a dialog fetch

#### Scenario: A channel is found in the account's dialogs
- **WHEN** the channel id is not cached but the channel appears in the account's dialogs
- **THEN** its access hash is taken from the dialogs and a usable `InputPeerChannel` is returned

#### Scenario: An inaccessible channel fails
- **WHEN** the channel id is not cached and the account has no dialog for that channel
- **THEN** resolution fails with an error instead of guessing an access hash
