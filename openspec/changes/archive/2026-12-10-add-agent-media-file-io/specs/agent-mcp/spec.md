# Spec Delta

## ADDED Requirements

### Requirement: Native file transfer tools

The server SHALL expose operations that send a local file to a peer and download a message's media
to a local path, so an agent transfers files by path without supplying pre-uploaded file
references or hosting the bytes elsewhere.

#### Scenario: A local file is sent
- **WHEN** the send-file tool is invoked with a peer and an existing local path
- **THEN** the file is uploaded and sent to the peer, and the resulting message is returned

#### Scenario: Media is downloaded to a path
- **WHEN** the download tool is invoked with a message reference and a destination path
- **THEN** the message's media is fetched and written to that path, and the written size is
  returned

#### Scenario: Media stored on another datacenter is downloaded
- **WHEN** the download tool names a message whose media is stored on a datacenter other than the
  account's home datacenter
- **THEN** the transfer is routed to the storing datacenter and the file is still written

#### Scenario: A missing local file is rejected
- **WHEN** the send-file tool names a path that does not exist or cannot be read
- **THEN** the server returns an error result without sending a message

#### Scenario: A message without downloadable media is rejected
- **WHEN** the download tool names a message that carries no document or photo
- **THEN** the server returns an error result without writing a file
