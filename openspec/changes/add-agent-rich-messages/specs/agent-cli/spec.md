# Spec Delta

## MODIFIED Requirements

### Requirement: Sending messages

The CLI SHALL send text and rich-text (HTML or Markdown) messages, optionally into a forum topic,
as a reply, silently, scheduled, repeating, with an effect, or on behalf of another send-as peer,
and SHALL send a local Markdown file as rich text, splitting a long file into several rich
messages without breaking a formula.

#### Scenario: Send into a topic
- **WHEN** a send specifies a forum topic
- **THEN** the message is posted in that topic

#### Scenario: Scheduled send
- **WHEN** a send specifies a schedule time
- **THEN** the message is scheduled for that time instead of sent immediately

#### Scenario: Rich message is sent
- **WHEN** a send is given a rich Markdown or HTML body
- **THEN** it is sent as a rich message and the server parses it

#### Scenario: Markdown file is sent
- **WHEN** a send is given a local Markdown file path
- **THEN** the file is read and sent as one or more rich messages
