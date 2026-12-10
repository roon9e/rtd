# agent-cli Specification

## Purpose
Defines `rtd-tg`, a non-GUI command surface that performs Telegram account actions
(auth, reading, sending, media, administration, secret chats, calls) for scripts and
people, emitting structured output.

## Requirements

### Requirement: Non-interactive command surface

The CLI SHALL perform each account action as a single non-interactive invocation and SHALL emit
machine-readable JSON on stdout by default, with a human-readable rendering only when requested.

#### Scenario: JSON is the default output
- **WHEN** a command completes successfully
- **THEN** its result is written to stdout as a single JSON document

#### Scenario: Human rendering on request
- **WHEN** a command is invoked with the human flag
- **THEN** the result is rendered as readable text instead of JSON

### Requirement: Universal method access

The CLI SHALL allow invoking any Telegram API method from named JSON (a method name and a
parameter object with a `@type` discriminator for nested values), without the caller supplying
wire-level constructor identifiers or encoded bodies.

#### Scenario: An arbitrary method is invoked from named JSON
- **WHEN** a command names a method and supplies its parameters as named JSON
- **THEN** the corresponding request is built and sent, and its structured result is returned

#### Scenario: Nested values are named, not encoded
- **WHEN** a parameter is a constructor-typed value
- **THEN** it is given as a JSON object with its own `@type` rather than an encoded body

### Requirement: Authentication flows

The CLI SHALL support logging in by phone code with optional 2FA password, by bot token, by
importing an existing session, and by QR code, and SHALL report which step (code, password) is
required next.

#### Scenario: Phone login needs a code
- **WHEN** a login is started with a phone number
- **THEN** a login code is requested and the command reports that a code is required

#### Scenario: Imported session is reused
- **WHEN** a login imports an existing session file
- **THEN** subsequent commands run without a fresh login

### Requirement: Single-account session persistence

The CLI SHALL persist one account's authorization to a session file and reuse it, treating the
credentials and session path as configurable from the environment or config file.

#### Scenario: Session survives restarts
- **WHEN** the CLI runs again after a successful login
- **THEN** it reuses the stored session without logging in again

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

### Requirement: Message history and search

The CLI SHALL return the most recent N messages of a private chat, group, channel or forum topic,
and SHALL search within a chat or globally, returning structured message records with stable
pagination cursors.

#### Scenario: Topic history
- **WHEN** history is requested for a group with a topic selected
- **THEN** messages of that topic are returned

#### Scenario: Paginated continuation
- **WHEN** a result carries a continuation cursor
- **THEN** passing it back returns the next page

### Requirement: Dialog and topic listing

The CLI SHALL list the account's dialogs (with folder/filter selection) and SHALL list the topics
of a forum, including each topic's identifier and title.

#### Scenario: Dialogs are listed
- **WHEN** dialogs are requested
- **THEN** each returned entry names its peer, unread state and top message

### Requirement: Sending messages

The CLI SHALL send text and rich-text (HTML or Markdown) messages, optionally into a forum topic,
as a reply, silently, scheduled, repeating, with an effect, or on behalf of another send-as peer.

#### Scenario: Send into a topic
- **WHEN** a send specifies a forum topic
- **THEN** the message is posted in that topic

#### Scenario: Scheduled send
- **WHEN** a send specifies a schedule time
- **THEN** the message is scheduled for that time instead of sent immediately

### Requirement: Scheduled and saved messages

The CLI SHALL send to Saved Messages (including scheduled), SHALL list scheduled messages for a
peer, and SHALL list or resend saved messages.

#### Scenario: Scheduled saved message is listed
- **WHEN** scheduled messages are requested for Saved Messages
- **THEN** the scheduled entries are returned

### Requirement: Message mutation

The CLI SHALL edit a message's text, caption or media, delete one or many messages (optionally for
everyone), forward or copy messages, and pin or unpin messages.

#### Scenario: Bulk delete
- **WHEN** delete is given multiple message identifiers
- **THEN** all listed messages are deleted

### Requirement: Reactions, read state, typing and drafts

The CLI SHALL add or remove a reaction, mark a chat read, send a typing/chat action, and save a
draft for a peer.

#### Scenario: Reaction is added
- **WHEN** a reaction is sent for a message
- **THEN** the reaction is applied to that message

### Requirement: Media input and output

The CLI SHALL upload and send photos, documents and other media types (including albums), download
or stream media to a path, reuse a cached media reference, and resolve a file-id, routing the
transfer to the datacenter that stores the media.

#### Scenario: Download routes to the storing datacenter
- **WHEN** a file method answers with a file-migrate error
- **THEN** the transfer is retried on the indicated datacenter

#### Scenario: A local file is sent as a document
- **WHEN** `send-file` is given a peer and a local path
- **THEN** the file is uploaded and sent to the peer as a document with the given caption

#### Scenario: A message's media is downloaded to a path
- **WHEN** `download-media` is given a message id and a destination path
- **THEN** the message's document or photo media is downloaded and written to that path

#### Scenario: Media that cannot be downloaded is reported
- **WHEN** `download-media` is given a message that carries no downloadable document or photo
- **THEN** the command reports that the message has no downloadable media and writes nothing

### Requirement: Chat and channel administration

The CLI SHALL create groups and channels, join or leave, change title, description, photo and
username, set permissions, promote, restrict, ban or kick members, read the admin log, list
members, manage invite links and join requests, and archive or mute chats.

#### Scenario: Member is promoted
- **WHEN** a member is promoted with admin rights
- **THEN** the member gains those rights in the chat

### Requirement: Contacts and profile

The CLI SHALL list, search, add, import and delete contacts, block or unblock a user, list common
chats, and update the account's profile, username, profile photo and emoji status.

#### Scenario: Contact is added
- **WHEN** a contact is added for a user
- **THEN** the user appears in the account's contacts

### Requirement: Forum topic management

The CLI SHALL create, edit, close, reopen and pin forum topics, and SHALL toggle a group's forum
mode.

#### Scenario: Topic is closed
- **WHEN** a topic is closed
- **THEN** the topic is marked closed for further messages

### Requirement: Stories

The CLI SHALL post a story, list stories, mark them read, and react to a story.

#### Scenario: Story is posted
- **WHEN** a story is sent with media
- **THEN** it is published on the account's profile

### Requirement: Business features

The CLI SHALL read and update business work hours, greeting and away messages, quick replies,
business chat links, and the list of connected bots.

#### Scenario: Quick replies are listed
- **WHEN** quick replies are requested
- **THEN** the configured quick replies are returned

### Requirement: Secret chats

The CLI SHALL establish an end-to-end encrypted secret chat, send and receive encrypted text and
media, and manage the chat's self-destruct timer, typing and read state.

#### Scenario: Secret chat message round-trips
- **WHEN** an encrypted message is sent in a secret chat
- **THEN** it is encrypted with the chat's key before sending and decrypted on receipt

### Requirement: Calls

The CLI SHALL place, answer and end one-to-one calls and SHALL join or leave a group call.

#### Scenario: Call is placed
- **WHEN** a call is placed to a peer
- **THEN** the call is signaled and its state is reported

### Requirement: New-message digests and catch-up

The CLI SHALL report messages received since a stored cursor (including while the client was
offline) and SHALL summarize unread chats, mentions and reactions.

#### Scenario: Catch-up after downtime
- **WHEN** new-message retrieval runs after the client was offline
- **THEN** messages received since the stored cursor are returned and the cursor advances

### Requirement: Datacenter routing

The CLI SHALL discover endpoints, follow login-time and per-operation migration errors, transfer
authorization to a non-home datacenter when required, and select datacenters from the server
configuration rather than a fixed set.

#### Scenario: Login follows a phone migration
- **WHEN** a login is answered with a phone-migrate error
- **THEN** the login is completed on the indicated datacenter

### Requirement: Structured errors and flood control

The CLI SHALL surface server errors as structured results, including a retry-after value for
flood-wait, and SHALL avoid exceeding the server's rate limits.

#### Scenario: Flood wait is reported
- **WHEN** the server answers a call with a flood-wait error
- **THEN** the result includes the required retry-after duration

### Requirement: Safe by default

The CLI SHALL allow a dry run that reports what a mutating command would do without performing it,
and SHALL reuse a stable message identifier so a retried send is not duplicated.

#### Scenario: Dry run performs no mutation
- **WHEN** a mutating command is invoked as a dry run
- **THEN** no state is changed and the intended action is reported

### Requirement: Gifts and NFT gifts

The CLI SHALL list the gift catalog and the account's saved gifts, read unique (NFT) gift
details and collections, and perform gift actions such as save, convert, transfer and upgrade.

#### Scenario: Saved gifts are listed
- **WHEN** saved gifts are requested
- **THEN** the account's owned gifts are returned

#### Scenario: A unique gift is read
- **WHEN** a unique gift is requested by its slug and id
- **THEN** its details and value information are returned

#### Scenario: A gift is transferred
- **WHEN** a saved gift is transferred to a peer
- **THEN** the transfer request is sent

### Requirement: Linked message fetch

The CLI SHALL fetch the message a private-post link points at, resolving the channel from the link
and returning the referenced post as a curated message record.

#### Scenario: A linked post is fetched
- **WHEN** a command is given a private-post link that includes a post id
- **THEN** the referenced message of the linked channel is returned as a record

#### Scenario: A link without a post id is rejected
- **WHEN** a command is given a private-post link that has no post id
- **THEN** the command reports that a message id is required
