//! Submodule defining the struct to represent an entity-relationship node
//! for the entity-relationship diagram in Mermaid syntax.

use alloc::vec::Vec;
use core::fmt::Display;

pub mod attribute;
mod builder;
use attribute::EntityRelationshipAttribute;
pub use builder::ERNodeBuilder;

use crate::{
    shared::{GenericNode, LineStyle, NODE_LETTER, StyleClass, StyleProperty},
    traits::Node,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Struct representing an entity-relationship node in an ER diagram.
///
/// # Examples
///
/// ```
/// use mermaid_builder::{
///     NodeError,
///     diagrams::entity_relationship::{
///         ERNodeBuilder, EntityRelationshipAttribute, EntityRelationshipKey,
///     },
///     traits::{Node, NodeBuilder},
/// };
///
/// fn main() -> Result<(), NodeError> {
///     let node = ERNodeBuilder::default()
///         .label("USER")?
///         .id(1)
///         .attribute(
///             EntityRelationshipAttribute::new("string", "username")?
///                 .with_key(EntityRelationshipKey::UniqueKey),
///         )
///         .build()?;
///
///     assert_eq!(node.label(), "USER");
///     assert_eq!(node.to_string(), "v1[\"USER\"] {\n    string username UK\n}\n");
///     Ok(())
/// }
/// ```
pub struct ERNode {
    /// Underlying node structure.
    node: GenericNode,
    /// Attributes of the entity-relationship node.
    attributes: Vec<EntityRelationshipAttribute>,
}

impl Node for ERNode {
    type Builder = ERNodeBuilder;

    fn label(&self) -> &str {
        self.node.label()
    }

    fn id(&self) -> u64 {
        self.node.id()
    }

    fn styles(&self) -> impl Iterator<Item = &StyleProperty> {
        self.node.styles()
    }

    fn classes(&self) -> impl Iterator<Item = &StyleClass> {
        self.node.classes()
    }

    fn is_compatible_arrow_shape(shape: crate::shared::ArrowShape) -> bool {
        matches!(
            shape,
            crate::shared::ArrowShape::OneOrMore
                | crate::shared::ArrowShape::ExactlyOne
                | crate::shared::ArrowShape::ZeroOrOne
                | crate::shared::ArrowShape::ZeroOrMore
        )
    }

    fn is_compatible_line_style(style: LineStyle) -> bool {
        matches!(style, LineStyle::Solid | LineStyle::Dashed)
    }
}

impl Display for ERNode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use crate::traits::TabbedDisplay;
        self.fmt_tabbed(f, 0)
    }
}

impl crate::traits::TabbedDisplay for ERNode {
    fn fmt_tabbed(&self, f: &mut core::fmt::Formatter<'_>, tab_count: usize) -> core::fmt::Result {
        let indent = " ".repeat(tab_count * 2);
        write!(f, "{indent}{NODE_LETTER}{}[\"{}\"]", self.id(), self.label())?;

        if self.attributes.is_empty() {
            writeln!(f)?;
        } else {
            writeln!(f, " {{")?;

            for attr in &self.attributes {
                writeln!(f, "{indent}    {attr}")?;
            }
            writeln!(f, "{indent}}}")?;
        }

        for class in self.classes() {
            writeln!(f, "{indent}class {NODE_LETTER}{} {}", self.id(), class.name())?;
        }

        if self.has_styles() {
            write!(f, "{indent}style {NODE_LETTER}{} ", self.id())?;
            for (style_number, style) in self.styles().enumerate() {
                if style_number > 0 {
                    write!(f, ",")?;
                }
                write!(f, "{style}")?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}
