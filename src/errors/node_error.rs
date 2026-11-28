//! Submodule providing an enumeration of possible errors that can occur in the
//! nodes of diagrams in Mermaid syntax.

use alloc::string::String;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Error)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
/// Enum representing errors related to nodes in Mermaid diagrams.
pub enum NodeError {
    /// The provided node label is empty.
    #[error("Node label cannot be empty.")]
    EmptyLabel,
    /// The provided node ID is empty.
    #[error("Node ID cannot be empty.")]
    EmptyId,
    /// The provided node ID contains invalid characters.
    #[error("Node ID `{0}` contains invalid characters.")]
    InvalidId(String),
    /// The provided node already exists in the diagram.
    #[error("Node `{0}` already exists.")]
    DuplicateNode(String),
    /// The node ID is missing.
    #[error("Node ID is missing.")]
    MissingId,
    /// The node label is missing.
    #[error("Node label is missing.")]
    MissingLabel,
    /// The subnodes are missing (required for subgraph with direction).
    #[error("Subnodes are missing.")]
    MissingSubnodes,
    /// The provided entity-relationship attribute type is not one Mermaid
    /// attribute word.
    #[error("Attribute type `{0}` is not one Mermaid entity relationship attribute word.")]
    InvalidAttributeType(String),
    /// The provided entity-relationship attribute name is not one Mermaid
    /// attribute word.
    #[error("Attribute name `{0}` is not one Mermaid entity relationship attribute word.")]
    InvalidAttributeName(String),
    /// The provided entity-relationship attribute comment cannot be read back
    /// as one Mermaid comment.
    #[error("Attribute comment `{0}` is not one Mermaid entity relationship comment.")]
    InvalidAttributeComment(String),
    /// A nested state diagram contains root-only configuration.
    #[error("Nested state diagrams cannot set title, renderer, theme, or look.")]
    NestedStateConfiguration,
    /// A special state has incompatible nesting or styling.
    #[error("Special state kind is incompatible with nesting or styling.")]
    InvalidStateKind,
}
