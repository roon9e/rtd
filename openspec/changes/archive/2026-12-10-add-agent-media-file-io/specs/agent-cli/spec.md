# Spec Delta

## MODIFIED Requirements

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
