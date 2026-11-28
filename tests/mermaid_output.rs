//! Rendered Mermaid output of the public builders.

use mermaid_builder::{
    Error,
    diagrams::class_diagram::{
        ClassDiagramConfigurationBuilder,
        class_node::{Argument, ClassMethod},
    },
    prelude::*,
};

#[test]
fn flowchart_theme_look_and_click_event_are_public() -> Result<(), Error> {
    let mut builder = FlowchartBuilder::default().configuration(
        FlowchartConfigurationBuilder::default()
            .theme(Theme::Forest)
            .look(Look::HandDrawn)
            .title("Links")?,
    )?;
    builder.node(
        FlowchartNodeBuilder::default()
            .label("link")?
            .click_event(ClickEvent::Navigation(Navigation::new("https://example.com"))),
    )?;
    let output = Flowchart::from(builder).to_string();
    assert!(output.contains("\n  theme: forest\n  look: handDrawn\n"));
    assert!(output.contains("\n  click v0 href \"https://example.com\"\n"));
    Ok(())
}

#[test]
fn class_diagram_configuration_and_method_arguments_are_public() -> Result<(), Error> {
    let mut builder = ClassDiagramBuilder::default().configuration(
        ClassDiagramConfigurationBuilder::default().theme(Theme::Dark).look(Look::Classic),
    )?;
    builder.node(ClassNodeBuilder::default().label("Dog")?.method(ClassMethod::new(
        "void",
        "bark",
        vec![Argument::new("int", "times")],
    )))?;
    assert!(ClassDiagram::from(builder).to_string().contains("\n      +bark(times: int): void\n"));
    Ok(())
}

#[test]
fn class_click_events_use_href() -> Result<(), Error> {
    let mut builder = ClassDiagramBuilder::default();
    builder.node(ClassNodeBuilder::default().label("A")?.click_event(ClickEvent::Navigation(
        Navigation::new("https://example.com").new_tab(true),
    )))?;
    assert!(
        ClassDiagram::from(builder)
            .to_string()
            .contains("\n  click v0 href \"https://example.com\" _blank\n")
    );
    Ok(())
}
