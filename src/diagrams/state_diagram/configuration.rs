//! State diagram configuration.

mod builder;
use alloc::string::ToString;
use core::fmt::{self, Display};

pub use builder::StateDiagramConfigurationBuilder;

use crate::{
    errors::ConfigError,
    shared::generic_configuration::{
        Direction, GenericConfiguration, GenericConfigurationBuilder, Look, Renderer, Theme,
    },
    traits::{Configuration, ConfigurationBuilder},
};
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Configuration for a state diagram.
pub struct StateDiagramConfiguration {
    generic: GenericConfiguration,
}

impl Configuration for StateDiagramConfiguration {
    type Builder = StateDiagramConfigurationBuilder;
    fn title(&self) -> Option<&str> {
        self.generic.title()
    }
    fn renderer(&self) -> Renderer {
        self.generic.renderer()
    }
    fn direction(&self) -> Direction {
        self.generic.direction()
    }
    fn theme(&self) -> Theme {
        self.generic.theme()
    }
    fn look(&self) -> Look {
        self.generic.look()
    }
}

impl StateDiagramConfiguration {
    /// Returns whether the configuration sets any key that only a root diagram
    /// writes.
    pub(crate) fn has_front_matter(&self) -> bool {
        self.generic.has_front_matter()
    }
}

impl Display for StateDiagramConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.generic, f)
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::*;
    use crate::{
        NodeError,
        diagrams::state_diagram::{StateDiagramBuilder, StateNodeBuilder},
        traits::DiagramBuilder,
    };

    #[test]
    fn theme_and_look_are_rendered_and_rejected_when_nested() -> Result<(), crate::Error> {
        for config in [
            StateDiagramConfigurationBuilder::default().theme(Theme::Forest),
            StateDiagramConfigurationBuilder::default().look(Look::HandDrawn),
        ] {
            let diagram = StateDiagramBuilder::default().configuration(config)?;
            assert!(matches!(
                StateNodeBuilder::default().inner_diagram(diagram.into()),
                Err(NodeError::NestedStateConfiguration)
            ));
        }
        let config = StateDiagramConfigurationBuilder::default()
            .theme(Theme::Forest)
            .look(Look::HandDrawn)
            .build()?;
        assert_eq!(config.to_string(), "---\nconfig:\n  theme: forest\n  look: handDrawn\n---\n");
        Ok(())
    }
}
