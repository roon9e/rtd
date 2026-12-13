//! Rich-message builders.
//!
//! Telegram rich messages are a tree of [`PageBlock`]s containing [`RichText`].
//! The server can also accept the raw HTML/Markdown form
//! (`inputRichMessageHTML`/`inputRichMessageMarkdown`), which [`RichMessage`]
//! exposes directly.

use rtd_tg::{
    InputRichMessage, PageBlock, PageListItem, PageListOrderedItem, PageTableCell, PageTableRow,
    RichText,
};

/// Builds a plain rich-text node.
#[must_use]
pub fn text(value: impl Into<String>) -> RichText {
    RichText::TextPlain { text: value.into() }
}

/// Builds a bold rich-text node.
#[must_use]
pub fn bold(value: RichText) -> RichText {
    RichText::TextBold {
        text: Box::new(value),
    }
}

/// Builds an italic rich-text node.
#[must_use]
pub fn italic(value: RichText) -> RichText {
    RichText::TextItalic {
        text: Box::new(value),
    }
}

/// Builds a monospaced rich-text node.
#[must_use]
pub fn fixed(value: RichText) -> RichText {
    RichText::TextFixed {
        text: Box::new(value),
    }
}

/// Builds a link rich-text node.
#[must_use]
pub fn link(value: RichText, url: impl Into<String>) -> RichText {
    RichText::TextUrl {
        text: Box::new(value),
        url: url.into(),
        webpage_id: 0,
    }
}

/// Concatenates rich-text nodes.
#[must_use]
pub fn concat(nodes: Vec<RichText>) -> RichText {
    RichText::TextConcat { texts: nodes }
}

/// Builds an inline math node carrying LaTeX `source` (`textMath`).
#[must_use]
pub fn math(source: impl Into<String>) -> RichText {
    RichText::TextMath {
        source: source.into(),
    }
}

/// Builds a strikethrough rich-text node.
#[must_use]
pub fn strike(value: RichText) -> RichText {
    RichText::TextStrike {
        text: Box::new(value),
    }
}

/// Builds an underlined rich-text node.
#[must_use]
pub fn underline(value: RichText) -> RichText {
    RichText::TextUnderline {
        text: Box::new(value),
    }
}

/// Builds a spoiler rich-text node.
#[must_use]
pub fn spoiler(value: RichText) -> RichText {
    RichText::TextSpoiler {
        text: Box::new(value),
    }
}

/// Builds a highlighted (marked) rich-text node.
#[must_use]
pub fn marked(value: RichText) -> RichText {
    RichText::TextMarked {
        text: Box::new(value),
    }
}

/// Builds a subscript rich-text node.
#[must_use]
pub fn subscript(value: RichText) -> RichText {
    RichText::TextSubscript {
        text: Box::new(value),
    }
}

/// Builds a superscript rich-text node.
#[must_use]
pub fn superscript(value: RichText) -> RichText {
    RichText::TextSuperscript {
        text: Box::new(value),
    }
}

/// Builds a mention rich-text node.
#[must_use]
pub fn mention(value: RichText) -> RichText {
    RichText::TextMention {
        text: Box::new(value),
    }
}

/// Builds a hashtag rich-text node.
#[must_use]
pub fn hashtag(value: RichText) -> RichText {
    RichText::TextHashtag {
        text: Box::new(value),
    }
}

/// Builds a cashtag rich-text node.
#[must_use]
pub fn cashtag(value: RichText) -> RichText {
    RichText::TextCashtag {
        text: Box::new(value),
    }
}

/// Builds a bot-command rich-text node.
#[must_use]
pub fn bot_command(value: RichText) -> RichText {
    RichText::TextBotCommand {
        text: Box::new(value),
    }
}

/// Builds an email rich-text node with its explicit `email` address.
#[must_use]
pub fn email(value: RichText, email: impl Into<String>) -> RichText {
    RichText::TextEmail {
        text: Box::new(value),
        email: email.into(),
    }
}

/// Builds a phone rich-text node with its explicit `phone` number.
#[must_use]
pub fn phone(value: RichText, phone: impl Into<String>) -> RichText {
    RichText::TextPhone {
        text: Box::new(value),
        phone: phone.into(),
    }
}

/// Builds an anchor rich-text node that links to `name`.
#[must_use]
pub fn anchor(value: RichText, name: impl Into<String>) -> RichText {
    RichText::TextAnchor {
        text: Box::new(value),
        name: name.into(),
    }
}

/// Builds a paragraph page block.
#[must_use]
pub fn paragraph(value: RichText) -> PageBlock {
    PageBlock::PageBlockParagraph {
        text: Box::new(value),
    }
}

/// Builds a heading page block of level `1..=6` (clamped).
#[must_use]
pub fn heading(level: u8, value: RichText) -> PageBlock {
    match level.clamp(1, 6) {
        1 => PageBlock::PageBlockHeading1 {
            text: Box::new(value),
        },
        2 => PageBlock::PageBlockHeading2 {
            text: Box::new(value),
        },
        3 => PageBlock::PageBlockHeading3 {
            text: Box::new(value),
        },
        4 => PageBlock::PageBlockHeading4 {
            text: Box::new(value),
        },
        5 => PageBlock::PageBlockHeading5 {
            text: Box::new(value),
        },
        _ => PageBlock::PageBlockHeading6 {
            text: Box::new(value),
        },
    }
}

/// Builds a preformatted (code) page block.
#[must_use]
pub fn preformatted(value: RichText, language: impl Into<String>) -> PageBlock {
    PageBlock::PageBlockPreformatted {
        text: Box::new(value),
        language: language.into(),
    }
}

/// Builds a block-quote page block.
#[must_use]
pub fn quote(value: RichText) -> PageBlock {
    PageBlock::PageBlockBlockquote {
        flags: 0,
        collapsed: false,
        text: Box::new(value),
        caption: Box::new(RichText::TextEmpty),
    }
}

/// Builds a divider page block.
#[must_use]
pub fn divider() -> PageBlock {
    PageBlock::PageBlockDivider
}

/// Builds a collapsible details block.
#[must_use]
pub fn details(title: RichText, blocks: Vec<PageBlock>, open: bool) -> PageBlock {
    PageBlock::PageBlockDetails {
        flags: 0,
        open,
        blocks,
        title: Box::new(title),
    }
}

/// Builds a list page block from items.
#[must_use]
pub fn list(items: Vec<PageListItem>) -> PageBlock {
    PageBlock::PageBlockList { items }
}

/// Builds a text list item.
#[must_use]
pub fn list_item(value: RichText) -> PageListItem {
    PageListItem::PageListItemText {
        flags: 0,
        checkbox: false,
        checked: false,
        text: Box::new(value),
    }
}

/// Builds a footer page block.
#[must_use]
pub fn footer(value: RichText) -> PageBlock {
    PageBlock::PageBlockFooter {
        text: Box::new(value),
    }
}

/// Builds a header page block.
#[must_use]
pub fn header(value: RichText) -> PageBlock {
    PageBlock::PageBlockHeader {
        text: Box::new(value),
    }
}

/// Builds a subheader page block.
#[must_use]
pub fn subheader(value: RichText) -> PageBlock {
    PageBlock::PageBlockSubheader {
        text: Box::new(value),
    }
}

/// Builds a subtitle page block.
#[must_use]
pub fn subtitle(value: RichText) -> PageBlock {
    PageBlock::PageBlockSubtitle {
        text: Box::new(value),
    }
}

/// Builds a title page block.
#[must_use]
pub fn title(value: RichText) -> PageBlock {
    PageBlock::PageBlockTitle {
        text: Box::new(value),
    }
}

/// Builds a kicker page block.
#[must_use]
pub fn kicker(value: RichText) -> PageBlock {
    PageBlock::PageBlockKicker {
        text: Box::new(value),
    }
}

/// Builds a display math page block carrying LaTeX `source` (`pageBlockMath`).
#[must_use]
pub fn math_block(source: impl Into<String>) -> PageBlock {
    PageBlock::PageBlockMath {
        source: source.into(),
    }
}

/// Builds a thinking page block.
#[must_use]
pub fn thinking(value: RichText) -> PageBlock {
    PageBlock::PageBlockThinking {
        text: Box::new(value),
    }
}

/// Builds a pull quote page block with a caption.
#[must_use]
pub fn pullquote(value: RichText, caption: RichText) -> PageBlock {
    PageBlock::PageBlockPullquote {
        text: Box::new(value),
        caption: Box::new(caption),
    }
}

/// Builds an anchor page block targeting `name`.
#[must_use]
pub fn anchor_block(name: impl Into<String>) -> PageBlock {
    PageBlock::PageBlockAnchor { name: name.into() }
}

/// Builds an author-date page block.
#[must_use]
pub fn author_date(author: RichText, published_date: i32) -> PageBlock {
    PageBlock::PageBlockAuthorDate {
        author: Box::new(author),
        published_date,
    }
}

/// Builds a monospaced rich-text node for a Markdown table cell that is not a header.
#[must_use]
pub fn table_cell(value: RichText) -> PageTableCell {
    cell(value, false)
}

/// Builds a header rich-text node for a Markdown table cell.
#[must_use]
pub fn table_header(value: RichText) -> PageTableCell {
    cell(value, true)
}

/// Builds a table cell, marking it as a header when `header`.
fn cell(value: RichText, header: bool) -> PageTableCell {
    PageTableCell {
        flags: 0,
        header,
        align_center: false,
        align_right: false,
        valign_middle: false,
        valign_bottom: false,
        text: Some(Box::new(value)),
        colspan: None,
        rowspan: None,
    }
}

/// Builds a table row from cells.
#[must_use]
pub fn table_row(cells: Vec<PageTableCell>) -> PageTableRow {
    PageTableRow { cells }
}

/// Builds a bordered, striped table page block from rows of cells.
#[must_use]
pub fn table(rows: Vec<Vec<RichText>>) -> PageBlock {
    table_with(rows, true, true)
}

/// Builds a table page block from rows of cells, with explicit styling.
#[must_use]
pub fn table_with(rows: Vec<Vec<RichText>>, bordered: bool, striped: bool) -> PageBlock {
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(row, cells)| {
            let header = row == 0;
            table_row(cells.into_iter().map(|value| cell(value, header)).collect())
        })
        .collect();
    PageBlock::PageBlockTable {
        flags: 0,
        bordered,
        striped,
        compact: false,
        title: Box::new(RichText::TextEmpty),
        rows,
    }
}

/// Builds a text item for a list or ordered list.
#[must_use]
pub fn ordered_item(value: RichText) -> PageListOrderedItem {
    PageListOrderedItem::PageListOrderedItemText {
        flags: 0,
        checkbox: false,
        checked: false,
        num: None,
        text: Box::new(value),
        value: None,
        type_: None,
    }
}

/// Builds an ordered-list page block from items.
#[must_use]
pub fn ordered_list(items: Vec<PageListOrderedItem>) -> PageBlock {
    PageBlock::PageBlockOrderedList {
        flags: 0,
        reversed: false,
        items,
        start: None,
        type_: None,
    }
}

/// A rich message to attach to a send or edit.
#[derive(Debug, Clone, PartialEq)]
pub enum RichMessage {
    /// Raw rich HTML, parsed by the server.
    Html(String),
    /// Raw rich Markdown, parsed by the server.
    Markdown(String),
    /// A structured block tree.
    Blocks(Vec<PageBlock>),
}

impl RichMessage {
    /// Creates a rich message from raw HTML.
    #[must_use]
    pub fn html(source: impl Into<String>) -> Self {
        Self::Html(source.into())
    }

    /// Creates a rich message from raw Markdown.
    #[must_use]
    pub fn markdown(source: impl Into<String>) -> Self {
        Self::Markdown(source.into())
    }

    /// Creates a rich message from a block tree.
    #[must_use]
    pub fn blocks(blocks: Vec<PageBlock>) -> Self {
        Self::Blocks(blocks)
    }

    /// Creates a rich message with a single paragraph.
    #[must_use]
    pub fn paragraph(value: RichText) -> Self {
        Self::Blocks(vec![PageBlock::PageBlockParagraph {
            text: Box::new(value),
        }])
    }

    /// Creates a rich message with a single heading of level `1..=6`.
    ///
    /// Levels outside `1..=6` are clamped.
    #[must_use]
    pub fn heading(level: u8, value: RichText) -> Self {
        let block = match level.clamp(1, 6) {
            1 => PageBlock::PageBlockHeading1 {
                text: Box::new(value),
            },
            2 => PageBlock::PageBlockHeading2 {
                text: Box::new(value),
            },
            3 => PageBlock::PageBlockHeading3 {
                text: Box::new(value),
            },
            4 => PageBlock::PageBlockHeading4 {
                text: Box::new(value),
            },
            5 => PageBlock::PageBlockHeading5 {
                text: Box::new(value),
            },
            _ => PageBlock::PageBlockHeading6 {
                text: Box::new(value),
            },
        };
        Self::Blocks(vec![block])
    }

    /// Converts the message into its wire form.
    #[must_use]
    pub fn into_input(self) -> InputRichMessage {
        match self {
            Self::Html(html) => InputRichMessage::InputRichMessageHTML {
                flags: 0,
                rtl: false,
                noautolink: false,
                html,
                files: None,
            },
            Self::Markdown(markdown) => InputRichMessage::InputRichMessageMarkdown {
                flags: 0,
                rtl: false,
                noautolink: false,
                markdown,
                files: None,
            },
            Self::Blocks(blocks) => InputRichMessage::InputRichMessage {
                flags: 0,
                rtl: false,
                noautolink: false,
                blocks,
                photos: None,
                documents: None,
                users: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use rtd_tg::{InputRichMessage, PageBlock, RichText};

    use super::{RichMessage, bold, text};

    #[test]
    fn html_and_markdown_map_to_their_input_variants() {
        assert!(matches!(
            RichMessage::html("<b>x</b>").into_input(),
            InputRichMessage::InputRichMessageHTML { .. }
        ));
        assert!(matches!(
            RichMessage::markdown("**x**").into_input(),
            InputRichMessage::InputRichMessageMarkdown { .. }
        ));
    }

    #[test]
    fn heading_builds_a_block() {
        let message = RichMessage::heading(2, bold(text("Title")));
        match message.into_input() {
            InputRichMessage::InputRichMessage { blocks, .. } => {
                assert_eq!(blocks.len(), 1);
                match &blocks[0] {
                    PageBlock::PageBlockHeading2 { text } => {
                        assert!(matches!(**text, RichText::TextBold { .. }));
                    }
                    other => panic!("unexpected block: {other:?}"),
                }
            }
            _ => panic!("expected inputRichMessage"),
        }
        // A plain paragraph is `PageBlockParagraph` over `TextBold`.
        let RichMessage::Blocks(blocks) = RichMessage::paragraph(bold(text("p"))) else {
            panic!("expected blocks");
        };
        match &blocks[0] {
            PageBlock::PageBlockParagraph { text } => {
                assert!(matches!(**text, RichText::TextBold { .. }));
            }
            other => panic!("unexpected block: {other:?}"),
        }
    }

    #[test]
    fn builds_math_and_extended_text_nodes() {
        use super::{
            anchor, email, marked, math, spoiler, strike, subscript, superscript, underline,
        };

        assert!(matches!(math("x^2"), RichText::TextMath { source } if source == "x^2"));
        assert!(matches!(strike(text("s")), RichText::TextStrike { .. }));
        assert!(matches!(
            underline(text("u")),
            RichText::TextUnderline { .. }
        ));
        assert!(matches!(spoiler(text("s")), RichText::TextSpoiler { .. }));
        assert!(matches!(marked(text("m")), RichText::TextMarked { .. }));
        assert!(matches!(
            subscript(text("2")),
            RichText::TextSubscript { .. }
        ));
        assert!(matches!(
            superscript(text("2")),
            RichText::TextSuperscript { .. }
        ));
        assert!(matches!(
            anchor(text("a"), "top"),
            RichText::TextAnchor { .. }
        ));
        assert!(
            matches!(email(text("a@b"), "a@b"), RichText::TextEmail { email, .. } if email == "a@b")
        );
    }

    #[test]
    fn builds_math_table_and_ordered_list_blocks() {
        use super::{math_block, ordered_item, ordered_list, table, table_with, thinking};

        assert!(
            matches!(math_block("E=mc^2"), PageBlock::PageBlockMath { source } if source == "E=mc^2")
        );
        assert!(matches!(
            thinking(text("hmm")),
            PageBlock::PageBlockThinking { .. }
        ));
        match table(vec![vec![text("A"), text("B")], vec![text("1"), text("2")]]) {
            PageBlock::PageBlockTable {
                bordered,
                striped,
                rows,
                ..
            } => {
                assert!(bordered && striped);
                assert_eq!(rows.len(), 2);
                assert!(rows[0].cells[0].header);
                assert!(!rows[1].cells[0].header);
                assert_eq!(rows[0].cells.len(), 2);
            }
            other => panic!("unexpected block: {other:?}"),
        }
        assert!(matches!(
            table_with(vec![], false, false),
            PageBlock::PageBlockTable {
                bordered: false,
                striped: false,
                ..
            }
        ));
        match ordered_list(vec![ordered_item(text("first"))]) {
            PageBlock::PageBlockOrderedList { items, .. } => assert_eq!(items.len(), 1),
            other => panic!("unexpected block: {other:?}"),
        }
    }

    #[test]
    fn builds_block_kinds() {
        use super::{divider, list, list_item, preformatted, quote, subheader};

        assert!(matches!(divider(), PageBlock::PageBlockDivider));
        assert!(matches!(
            preformatted(text("x"), "rust"),
            PageBlock::PageBlockPreformatted { .. }
        ));
        assert!(matches!(
            quote(text("q")),
            PageBlock::PageBlockBlockquote { .. }
        ));
        assert!(matches!(
            subheader(text("s")),
            PageBlock::PageBlockSubheader { .. }
        ));
        match list(vec![list_item(text("a"))]) {
            PageBlock::PageBlockList { items } => {
                assert_eq!(items.len(), 1);
            }
            other => panic!("unexpected block: {other:?}"),
        }
    }
}
