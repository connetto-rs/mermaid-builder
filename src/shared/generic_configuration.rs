//! Submodule defining the configuration options which are applied at the top
//! level of a Mermaid diagram.

mod renderers;
use alloc::string::{String, ToString};
use core::fmt::Display;

pub use renderers::Renderer;
mod direction;
pub use direction::Direction;
mod theme;
pub use theme::Theme;
mod look;
pub use look::Look;

use crate::{
    errors::ConfigError,
    traits::{Configuration, ConfigurationBuilder},
};

#[derive(Default, Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Represents the configuration options for a Mermaid diagram.
pub struct GenericConfiguration {
    /// The title of the diagram.
    title: Option<String>,
    /// The renderer to use for the diagram, if the caller set one.
    renderer: Option<Renderer>,
    /// The direction of the flowchart.
    direction: Direction,
    /// The theme to use for the diagram, if the caller set one.
    theme: Option<Theme>,
    /// The look to use for the diagram, if the caller set one.
    look: Option<Look>,
}

impl Configuration for GenericConfiguration {
    type Builder = GenericConfigurationBuilder;

    fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    fn renderer(&self) -> Renderer {
        self.renderer.unwrap_or_default()
    }

    fn direction(&self) -> Direction {
        self.direction
    }

    fn theme(&self) -> Theme {
        self.theme.unwrap_or_default()
    }

    fn look(&self) -> Look {
        self.look.unwrap_or_default()
    }
}

impl GenericConfiguration {
    /// Returns whether the configuration writes a front matter block, which
    /// happens once any of its keys is set.
    pub(crate) fn has_front_matter(&self) -> bool {
        self.title.is_some() || self.has_config()
    }

    /// Returns whether any key of the front matter `config` map is set.
    fn has_config(&self) -> bool {
        self.renderer.is_some() || self.theme.is_some() || self.look.is_some()
    }
}

impl Display for GenericConfiguration {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if !self.has_front_matter() {
            return Ok(());
        }
        writeln!(f, "---")?;
        if self.has_config() {
            writeln!(f, "config:")?;
        }
        if let Some(renderer) = self.renderer {
            writeln!(f, "  layout: {renderer}")?;
        }
        if let Some(theme) = self.theme {
            writeln!(f, "  theme: {theme}")?;
        }
        if let Some(look) = self.look {
            writeln!(f, "  look: {look}")?;
        }
        if let Some(title) = &self.title {
            writeln!(f, "title: {}", crate::shared::YamlString(title))?;
        }
        writeln!(f, "---")?;

        Ok(())
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Builder for creating a `GenericConfiguration`.
pub struct GenericConfigurationBuilder {
    /// The title of the diagram.
    title: Option<String>,
    /// The renderer to use for the diagram, if the caller set one.
    renderer: Option<Renderer>,
    /// The direction of the flowchart.
    direction: Direction,
    /// The theme to use for the diagram, if the caller set one.
    theme: Option<Theme>,
    /// The look to use for the diagram, if the caller set one.
    look: Option<Look>,
}

impl TryFrom<GenericConfigurationBuilder> for GenericConfiguration {
    type Error = ConfigError;

    fn try_from(builder: GenericConfigurationBuilder) -> Result<Self, Self::Error> {
        Ok(GenericConfiguration {
            title: builder.title,
            renderer: builder.renderer,
            direction: builder.direction,
            theme: builder.theme,
            look: builder.look,
        })
    }
}

impl ConfigurationBuilder for GenericConfigurationBuilder {
    type Configuration = GenericConfiguration;
    type Error = ConfigError;

    fn build(self) -> Result<Self::Configuration, Self::Error> {
        self.try_into()
    }

    fn title<S: ToString>(mut self, title: S) -> Result<Self, Self::Error> {
        let title = title.to_string();
        if title.is_empty() {
            return Err(ConfigError::EmptyTitle);
        }
        self.title = Some(title);
        Ok(self)
    }

    fn renderer(mut self, renderer: Renderer) -> Self {
        self.renderer = Some(renderer);
        self
    }

    fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }
}

impl GenericConfigurationBuilder {
    /// Sets the theme to use for the diagram.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Sets the look to use for the diagram.
    #[must_use]
    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use super::*;

    #[test]
    fn test_generic_configuration_display_writes_nothing_when_unset() {
        let config = GenericConfiguration::default();
        assert_eq!(format!("{config}"), "");
    }

    #[test]
    fn test_generic_configuration_display_writes_only_set_keys() -> Result<(), ConfigError> {
        let config = GenericConfigurationBuilder::default().theme(Theme::Default).build()?;
        assert_eq!(format!("{config}"), "---\nconfig:\n  theme: default\n---\n");

        let config = GenericConfigurationBuilder::default().title("Plan")?.build()?;
        assert_eq!(format!("{config}"), "---\ntitle: \"Plan\"\n---\n");
        Ok(())
    }

    #[test]
    fn test_generic_configuration_display_writes_every_set_key() -> Result<(), ConfigError> {
        let builder = GenericConfigurationBuilder::default()
            .title("Plan")?
            .renderer(Renderer::EclipseLayoutKernel)
            .theme(Theme::Dark)
            .look(Look::HandDrawn);
        let config = builder.build()?;
        assert_eq!(
            format!("{config}"),
            "---\nconfig:\n  layout: elk\n  theme: dark\n  look: handDrawn\ntitle: \"Plan\"\n---\n"
        );
        Ok(())
    }

    #[test]
    fn test_generic_configuration_builder() -> Result<(), ConfigError> {
        let config = GenericConfigurationBuilder::default()
            .title("My Diagram")?
            .renderer(Renderer::EclipseLayoutKernel)
            .direction(Direction::TopToBottom)
            .theme(Theme::Forest)
            .look(Look::HandDrawn)
            .build()?;

        assert_eq!(config.title(), Some("My Diagram"));
        assert_eq!(config.renderer(), Renderer::EclipseLayoutKernel);
        assert_eq!(config.direction(), Direction::TopToBottom);
        assert_eq!(config.theme(), Theme::Forest);
        assert_eq!(config.look(), Look::HandDrawn);
        Ok(())
    }

    #[test]
    fn test_generic_configuration_builder_errors() {
        let builder = GenericConfigurationBuilder::default();
        assert!(matches!(builder.title(""), Err(ConfigError::EmptyTitle)));
    }
}
