//! Rendered Mermaid output of the public builders.

use mermaid_builder::{
    EdgeError, Error, NodeError, StyleClassError,
    diagrams::{
        class_diagram::{
            ClassDiagramConfigurationBuilder,
            class_edge::multiplicity::Multiplicity,
            class_node::{Argument, ClassMethod},
        },
        entity_relationship::EntityRelationshipAttribute,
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

#[test]
fn flowchart_link_style_uses_the_edge_index() -> Result<(), Error> {
    let mut builder = FlowchartBuilder::default();
    let first = builder.node(FlowchartNodeBuilder::default().label("A")?)?;
    let second = builder.node(FlowchartNodeBuilder::default().label("B")?)?;
    builder.edge(
        FlowchartEdgeBuilder::default()
            .source(first)?
            .destination(second)?
            .style_property(StyleProperty::StrokeWidth(Unit::Pixel(4)))?,
    )?;
    assert!(Flowchart::from(builder).to_string().contains("\n  linkStyle 0 stroke-width: 4px"));
    Ok(())
}

#[test]
fn flowchart_subgraph_keeps_its_style_class() -> Result<(), Error> {
    let mut builder = FlowchartBuilder::default();
    let class = builder.style_class(hot_class()?)?;
    let inner = builder.node(FlowchartNodeBuilder::default().label("inner")?)?;
    builder.node(
        FlowchartNodeBuilder::default().label("group")?.subnode(inner)?.style_class(class)?,
    )?;
    assert!(Flowchart::from(builder).to_string().contains("\n  class v1 hot\n"));
    Ok(())
}

#[test]
fn flowchart_title_is_a_quoted_yaml_string() -> Result<(), Error> {
    let builder = FlowchartBuilder::default()
        .configuration(FlowchartConfigurationBuilder::default().title("Plan: \"one\"")?)?;
    assert!(Flowchart::from(builder).to_string().contains("\ntitle: \"Plan: \\\"one\\\"\"\n"));
    Ok(())
}

#[test]
fn er_title_is_a_quoted_yaml_string() -> Result<(), Error> {
    let builder = ERDiagramBuilder::default()
        .configuration(ERDiagramConfigurationBuilder::default().title("Plan: one")?)?;
    assert!(ERDiagram::from(builder).to_string().contains("\ntitle: \"Plan: one\"\n"));
    Ok(())
}

#[test]
fn class_title_is_a_quoted_yaml_string() -> Result<(), Error> {
    let builder = ClassDiagramBuilder::default()
        .configuration(ClassDiagramConfigurationBuilder::default().title("Plan: one")?)?;
    assert!(ClassDiagram::from(builder).to_string().contains("\ntitle: \"Plan: one\"\n"));
    Ok(())
}

#[test]
fn titles_escape_only_what_yaml_requires() -> Result<(), Error> {
    let builder = FlowchartBuilder::default().configuration(
        FlowchartConfigurationBuilder::default().title("Deploy ❤\u{fe0f} C:\\x\u{7f}")?,
    )?;
    assert!(
        Flowchart::from(builder)
            .to_string()
            .contains("\ntitle: \"Deploy ❤\u{fe0f} C:\\\\x\\u007F\"\n")
    );
    Ok(())
}

#[test]
fn stroke_dasharray_values_are_space_separated() -> Result<(), Error> {
    let mut builder = FlowchartBuilder::default();
    builder.node(
        FlowchartNodeBuilder::default()
            .label("A")?
            .style_property(StyleProperty::StrokeDasharray(5, 2))?,
    )?;
    assert!(Flowchart::from(builder).to_string().contains("stroke-dasharray: 5 2"));
    Ok(())
}

#[test]
fn class_diagram_output() -> Result<(), Error> {
    let mut builder = ClassDiagramBuilder::default();
    let class = builder.style_class(hot_class()?)?;
    let animal = builder.node(
        ClassNodeBuilder::default()
            .label("Animal")?
            .style_class(class)?
            .style_property(StyleProperty::Stroke(Color::from((0, 0, 255))))?,
    )?;
    let dog = builder.node(ClassNodeBuilder::default().label("Dog")?.method(ClassMethod::new(
        "void",
        "bark",
        vec![Argument::new("int", "times")],
    )))?;
    builder.edge(
        ClassEdgeBuilder::default()
            .source(animal)?
            .destination(dog)?
            .label("owns")?
            .left_multiplicity(Multiplicity::One)
            .right_multiplicity(Multiplicity::Many)
            .right_arrow_shape(ArrowShape::Normal)?,
    )?;
    let expected = r#"---
config:
  class:
    hideEmptyMembersBox: false
---
classDiagram
  direction LR
  classDef hot fill: #ff0000
  class v0["Animal"] {
  }
  cssClass "v0" hot
  style v0 stroke: #0000ff
  class v1["Dog"] {
      +bark(times: int): void
  }
  v0 "1" --> "*" v1 : owns
"#;
    assert_eq!(ClassDiagram::from(builder).to_string(), expected);
    Ok(())
}

#[test]
fn class_diagram_hides_empty_members_box_when_asked() -> Result<(), Error> {
    let builder = ClassDiagramBuilder::default()
        .configuration(ClassDiagramConfigurationBuilder::default().hide_empty_members_box(true))?;
    assert!(ClassDiagram::from(builder).to_string().contains("\n    hideEmptyMembersBox: true\n"));
    Ok(())
}

#[test]
fn er_diagram_output() -> Result<(), Error> {
    let mut builder = ERDiagramBuilder::default();
    builder.node(
        ERNodeBuilder::default()
            .label("CUSTOMER")?
            .attribute(EntityRelationshipAttribute::new("string", "username")?)
            .style_property(StyleProperty::Fill(Color::from((255, 0, 0))))?,
    )?;
    let expected = r#"erDiagram
  direction LR
  v0["CUSTOMER"] {
      string username
  }
  style v0 fill: #ff0000
"#;
    assert_eq!(ERDiagram::from(builder).to_string(), expected);
    Ok(())
}

#[test]
fn labels_escape_quotes_and_hashes_as_entity_codes() -> Result<(), Error> {
    let mut builder = FlowchartBuilder::default();
    builder.node(FlowchartNodeBuilder::default().label("say \"hi\" #1")?)?;
    assert!(Flowchart::from(builder).to_string().contains("label: \"say #quot;hi#quot; #35;1\""));
    Ok(())
}

#[test]
fn labels_escape_every_reserved_character() -> Result<(), Error> {
    let mut builder = ClassDiagramBuilder::default();
    let first = builder.node(ClassNodeBuilder::default().label("A")?)?;
    let second = builder.node(ClassNodeBuilder::default().label("B")?)?;
    builder.edge(
        ClassEdgeBuilder::default()
            .source(first)?
            .destination(second)?
            .label("C:\\data; 100% `done`")?,
    )?;
    assert!(
        ClassDiagram::from(builder)
            .to_string()
            .contains(" : C#58;#92;data#59; 100#37; #96;done#96;\n")
    );
    Ok(())
}

#[test]
fn labels_escape_html_markup_characters() -> Result<(), Error> {
    let mut builder = FlowchartBuilder::default();
    builder.node(FlowchartNodeBuilder::default().label("x<y> &lt;")?)?;
    assert!(Flowchart::from(builder).to_string().contains("label: \"x#60;y#62; #38;lt#59;\""));
    Ok(())
}

#[test]
fn flowchart_configuration_emits_curve_and_label_options() -> Result<(), Error> {
    let builder = FlowchartBuilder::default().configuration(
        FlowchartConfigurationBuilder::default()
            .curve_style(CurveStyle::Linear)
            .html_labels(false)
            .markdown_auto_wrap(true),
    )?;
    let output = Flowchart::from(builder).to_string();
    assert!(output.contains("\n  htmlLabels: false\n  markdownAutoWrap: true\n"));
    assert!(output.contains("\n    curve: linear\n"));
    Ok(())
}
