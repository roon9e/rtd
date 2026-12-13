# Spec Delta

## ADDED Requirements

### Requirement: Native rich message tools

The server SHALL expose operations that send and edit a rich message from inline Markdown, inline
HTML or a structured block tree, and an operation that sends a local Markdown file as rich text,
so an agent produces headings, lists, tables and LaTeX formulas without building TL or a raw
`tl.call`.

#### Scenario: Rich message is sent from Markdown
- **WHEN** the rich-send tool is invoked with a peer and a Markdown body
- **THEN** the message is sent as `inputRichMessageMarkdown` and the server parses it

#### Scenario: Inline math renders
- **WHEN** the Markdown body contains an inline `$...$` formula
- **THEN** the sent message carries a math node for it

#### Scenario: Rich message is edited
- **WHEN** the rich-edit tool is invoked with a peer, a message id and a rich body
- **THEN** the message is replaced with the rich content

#### Scenario: A Markdown file is sent
- **WHEN** the Markdown-file tool is invoked with a peer and a path to a local `.md` file
- **THEN** the file is read and sent as one or more rich messages, and the number of parts and
  their message ids are returned

#### Scenario: A long Markdown file is split
- **WHEN** the Markdown file is longer than the safe rich-message size
- **THEN** it is sent as several rich messages, split on block boundaries, without breaking a
  formula

#### Scenario: A non-Markdown body is rejected
- **WHEN** the rich-send tool names no source, or more than one of Markdown, HTML and blocks
- **THEN** the server returns an error result without sending a message

#### Scenario: A missing Markdown file is rejected
- **WHEN** the Markdown-file tool names a path that does not exist or cannot be read
- **THEN** the server returns an error result without sending a message
