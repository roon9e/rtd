# Spec Delta

## ADDED Requirements

### Requirement: Math rich-text and math block builders

The client SHALL provide builders for inline math (`textMath`) and display math
(`pageBlockMath`), each carrying the LaTeX source unchanged so the server's math renderer can
typeset it.

#### Scenario: Inline formula is built
- **WHEN** a math rich-text node is built from a LaTeX source
- **THEN** a `textMath` carrying that source is produced

#### Scenario: Display formula is built
- **WHEN** a math page block is built from a LaTeX source
- **THEN** a `pageBlockMath` carrying that source is produced

### Requirement: Extended rich-text node builders

The client SHALL provide builders for the remaining chat rich-text nodes: strike, underline,
spoiler, marked, subscript, superscript, mention, hashtag, cashtag, bot command, email, phone and
anchor, each wrapping or naming an inner node.

#### Scenario: Spoiler text is built
- **WHEN** a spoiler node is built around inner text
- **THEN** a `textSpoiler` carrying the inner node is produced

### Requirement: Table and structured list block builders

The client SHALL provide builders for a table page block from rows of cells, an ordered list, and
the remaining chat-oriented blocks (thinking, kicker, pullquote, anchor, title, author date), so a
rich message with a formula-bearing table needs no raw TL.

#### Scenario: Table is built from rows
- **WHEN** a table block is built from rows of cells
- **THEN** a `pageBlockTable` carrying the rows is produced

#### Scenario: Ordered list is built
- **WHEN** an ordered list is built from items
- **THEN** a `pageBlockOrderedList` carrying the items is produced
