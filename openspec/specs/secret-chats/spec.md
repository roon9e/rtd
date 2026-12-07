# secret-chats Specification

## Purpose
Defines a generated end-to-end (secret chat) value model.

## Requirements

### Requirement: Secret-chat schema is generated

The generator SHALL import `_schema/encrypted.tl` and emit committed Rust codecs for its types,
including `DecryptedMessage`, its media and actions, and `DocumentAttribute`.

#### Scenario: A decrypted message round-trips
- **WHEN** a `DecryptedMessage` is encoded and decoded
- **THEN** the decoded value equals the original

#### Scenario: Generation is fresh
- **WHEN** the generator is re-run
- **THEN** it produces no diff

### Requirement: Secret chat establishment

The client SHALL request and accept a secret chat, performing the Diffie-Hellman exchange with the
peer and deriving a shared key and its fingerprint, and SHALL reject a key whose fingerprint does
not match.

#### Scenario: Shared key is derived
- **WHEN** a secret chat request is accepted
- **THEN** the client derives the shared key and records its fingerprint

#### Scenario: Mismatched key is rejected
- **WHEN** the peer supplies a key whose fingerprint does not match the expected value
- **THEN** the client refuses to use it

### Requirement: Encrypted message exchange

The client SHALL send and receive encrypted text, media and service messages in a secret chat,
encrypting outgoing payloads and decrypting incoming ones with the chat's shared key.

#### Scenario: Text round-trips
- **WHEN** an encrypted text message is sent and the peer replies
- **THEN** both messages are encrypted on the wire and decrypted on receipt

#### Scenario: Media is encrypted
- **WHEN** an encrypted file message is sent
- **THEN** the file content is encrypted with a per-file key before upload

### Requirement: Secret chat lifecycle

The client SHALL manage a secret chat's self-destruct timer, exchange typing and read state, and
report when a chat is closed or discarded.

#### Scenario: Self-destruct timer is set
- **WHEN** a self-destruct timer is set for a secret chat
- **THEN** subsequent messages carry that expiry

#### Scenario: Closed chat is reported
- **WHEN** the peer discards a secret chat
- **THEN** the client reports the chat as closed
