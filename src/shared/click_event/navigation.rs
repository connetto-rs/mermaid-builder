//! Submodule handling navigation click events in Mermaid diagrams, which
//! link to external resources or internal sections, with or without opening
//! in a new tab.

use alloc::string::String;
use core::fmt::Display;

use crate::shared::EscapedLabel;

/// Represents a navigation event triggered by a click on a node in a Mermaid
/// diagram. This links to a URL, optionally with a tooltip and opening in a
/// new tab.
///
/// # Example
///
/// Some example of mermaid syntax for a navigation event:
///
/// ```mermaid
/// click A href "https://www.github.com" _blank
/// click B href "https://www.github.com" "Open this in a new tab" _blank
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Navigation {
    /// The URL to navigate to when the node is clicked.
    url: String,
    /// Whether to open the link in a new tab.
    new_tab: bool,
    /// Descriptive tooltip for the navigation link.
    tooltip: Option<String>,
}

impl Navigation {
    /// Creates a new navigation event.
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into(), new_tab: false, tooltip: None }
    }

    /// Sets whether to open the link in a new tab.
    #[must_use]
    pub fn new_tab(mut self, new_tab: bool) -> Self {
        self.new_tab = new_tab;
        self
    }

    /// Sets the tooltip for the navigation link.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
}

impl Display for Navigation {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // The `click {node_name}` prefix is written by the node.
        write!(f, "href \"")?;
        let mut rest = self.url.as_str();
        while let Some(position) = rest.find('"') {
            write!(f, "{}%22", &rest[..position])?;
            rest = &rest[position + 1..];
        }
        write!(f, "{rest}\"")?;

        if let Some(tooltip) = &self.tooltip {
            write!(f, " \"{}\"", EscapedLabel(tooltip))?;
        }

        if self.new_tab {
            write!(f, " _blank")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use super::*;

    #[test]
    fn test_navigation_display() {
        let nav = Navigation::new("https://example.com");
        assert_eq!(format!("{nav}"), "href \"https://example.com\"");

        let nav = Navigation::new("https://example.com").new_tab(true);
        assert_eq!(format!("{nav}"), "href \"https://example.com\" _blank");

        let nav =
            Navigation::new("https://example.com/?q=\"a\"").new_tab(true).tooltip("say \"hi\"");
        assert_eq!(
            format!("{nav}"),
            "href \"https://example.com/?q=%22a%22\" \"say #quot;hi#quot;\" _blank"
        );
    }
}
