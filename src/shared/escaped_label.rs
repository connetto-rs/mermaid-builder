//! Submodule writing user text into Mermaid labels with entity codes.

use core::fmt::{self, Display};

/// Label text with every character that Mermaid label syntax reserves written
/// as a Mermaid entity code such as `#quot;`.
pub(crate) struct EscapedLabel<'label>(pub(crate) &'label str);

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

impl Display for EscapedLabel<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut start = 0;
        for (position, character) in self.0.char_indices() {
            if let Some(code) = entity_code(character) {
                f.write_str(&self.0[start..position])?;
                f.write_str(code)?;
                start = position + character.len_utf8();
            }
        }
        f.write_str(&self.0[start..])
    }
}
