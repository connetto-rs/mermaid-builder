//! Submodule writing user text into Mermaid labels with entity codes.

use core::fmt::{self, Display};

/// Label text with every character that Mermaid label syntax reserves written
/// as a Mermaid entity code such as `#quot;`.
pub(crate) struct EscapedLabel<'label>(pub(crate) &'label str);

/// Entity relationship attribute comment text written as an [`EscapedLabel`],
/// with `~` also written as `#126;` because the attribute lexer reads a run
/// such as `a~b~` as an attribute word before it reads a comment.
pub(crate) struct EscapedAttributeComment<'comment>(pub(crate) &'comment str);

/// Returns the Mermaid entity code for a character reserved in some label
/// syntax.
fn entity_code(character: char) -> Option<&'static str> {
    Some(match character {
        '"' => "#quot;",
        '#' => "#35;",
        '%' => "#37;",
        '&' => "#38;",
        ':' => "#58;",
        ';' => "#59;",
        '<' => "#60;",
        '>' => "#62;",
        '\\' => "#92;",
        '`' => "#96;",
        _ => return None,
    })
}

/// Returns the Mermaid entity code for a character reserved in entity
/// relationship attribute comments.
fn attribute_comment_entity_code(character: char) -> Option<&'static str> {
    if character == '~' { Some("#126;") } else { entity_code(character) }
}

/// Writes `text` with every character that `entity_code` maps written as its
/// code.
fn write_escaped(
    f: &mut fmt::Formatter<'_>,
    text: &str,
    entity_code: fn(char) -> Option<&'static str>,
) -> fmt::Result {
    let mut start = 0;
    for (position, character) in text.char_indices() {
        if let Some(code) = entity_code(character) {
            f.write_str(&text[start..position])?;
            f.write_str(code)?;
            start = position + character.len_utf8();
        }
    }
    f.write_str(&text[start..])
}

impl Display for EscapedLabel<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_escaped(f, self.0, entity_code)
    }
}

impl Display for EscapedAttributeComment<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_escaped(f, self.0, attribute_comment_entity_code)
    }
}
