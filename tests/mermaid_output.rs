//! Rendered Mermaid output of the public builders.

use mermaid_builder::{
    EdgeError, Error, NodeError, StyleClassError,
    diagrams::class_diagram::{
        ClassDiagramConfigurationBuilder,
        class_node::{Argument, ClassMethod},
    },
    prelude::*,
};

fn hot_class() -> Result<StyleClassBuilder, StyleClassError> {
    StyleClassBuilder::default()
        .name("hot")?
        .property(StyleProperty::Fill(Color::from((255, 0, 0))))
}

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

#[test]
fn automatic_node_id_skips_explicit_ids() -> Result<(), Error> {
    let mut builder = FlowchartBuilder::default();
    builder.node(FlowchartNodeBuilder::default().label("explicit")?.id(1))?;
    let automatic = builder.node(FlowchartNodeBuilder::default().label("automatic")?)?;
    assert_eq!(automatic.id(), 2);
    Ok(())
}

#[test]
fn duplicate_node_id_is_rejected() -> Result<(), Error> {
    let mut builder = FlowchartBuilder::default();
    builder.node(FlowchartNodeBuilder::default().label("first")?.id(1))?;
    let duplicate = builder.node(FlowchartNodeBuilder::default().label("second")?.id(1));
    assert_eq!(duplicate, Err(Error::Node(NodeError::DuplicateNode("second".to_owned()))));
    Ok(())
}

#[test]
fn automatic_node_id_after_the_largest_id_is_a_duplicate() -> Result<(), Error> {
    let mut builder = FlowchartBuilder::default();
    builder.node(FlowchartNodeBuilder::default().label("last")?.id(u64::MAX))?;
    let next = builder.node(FlowchartNodeBuilder::default().label("next")?);
    assert_eq!(next, Err(Error::Node(NodeError::DuplicateNode("next".to_owned()))));
    Ok(())
}

#[test]
fn style_class_rejects_a_second_property_of_the_same_kind() -> Result<(), Error> {
    let second_fill = hot_class()?.property(StyleProperty::Fill(Color::from((0, 0, 255))));
    assert_eq!(
        second_fill,
        Err(StyleClassError::DuplicateProperty(StyleProperty::Fill(Color::from((0, 0, 255)))))
    );
    Ok(())
}

#[test]
fn class_edges_reject_thick_lines() -> Result<(), Error> {
    let mut builder = ClassDiagramBuilder::default();
    let first = builder.node(ClassNodeBuilder::default().label("A")?)?;
    let second = builder.node(ClassNodeBuilder::default().label("B")?)?;
    let thick = builder.edge(
        ClassEdgeBuilder::default()
            .source(first)?
            .destination(second)?
            .line_style(LineStyle::Thick),
    );
    assert_eq!(thick, Err(Error::Edge(EdgeError::IncompatibleLineStyle(LineStyle::Thick))));
    Ok(())
}

#[test]
fn er_edges_reject_thick_lines() -> Result<(), Error> {
    let mut builder = ERDiagramBuilder::default();
    let first = builder.node(ERNodeBuilder::default().label("A")?)?;
    let second = builder.node(ERNodeBuilder::default().label("B")?)?;
    let thick = builder.edge(
        EREdgeBuilder::default().source(first)?.destination(second)?.line_style(LineStyle::Thick),
    );
    assert_eq!(thick, Err(Error::Edge(EdgeError::IncompatibleLineStyle(LineStyle::Thick))));
    Ok(())
}
