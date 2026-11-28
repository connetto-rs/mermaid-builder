//! Submodule writing user text as a YAML double-quoted scalar.

use core::fmt::{self, Display, Write};

/// Text written as a YAML double-quoted scalar, quotes included.
pub(crate) struct YamlString<'text>(pub(crate) &'text str);

impl Display for YamlString<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char('"')?;
        for character in self.0.chars() {
            match character {
                '"' => f.write_str("\\\"")?,
                '\\' => f.write_str("\\\\")?,
                control if control.is_control() => {
                    write!(f, "\\u{:04X}", u32::from(control))?;
                }
                other => f.write_char(other)?,
            }
        }
        f.write_char('"')
    }
}
