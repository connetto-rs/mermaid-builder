//! Enumeration of events associated with a click action on a node in a Mermaid
//! diagram.

mod navigation;
use core::fmt::Display;

pub use navigation::Navigation;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Action triggered by a click on a node.
pub enum ClickEvent {
    /// Navigates to a link, optionally in a new tab.
    Navigation(Navigation),
}

impl Display for ClickEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ClickEvent::Navigation(nav) => write!(f, "{nav}"),
        }
    }
}
