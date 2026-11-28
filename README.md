# Mermaid Builder

[![CI](https://github.com/connetto-rs/mermaid-builder/workflows/Rust%20CI/badge.svg)](https://github.com/connetto-rs/mermaid-builder/actions)
[![Security Audit](https://github.com/connetto-rs/mermaid-builder/workflows/Security%20Audit/badge.svg)](https://github.com/connetto-rs/mermaid-builder/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Codecov](https://codecov.io/gh/connetto-rs/mermaid-builder/branch/main/graph/badge.svg)](https://codecov.io/gh/connetto-rs/mermaid-builder)
[![Crates.io](https://img.shields.io/crates/v/mermaid-builder.svg)](https://crates.io/crates/mermaid-builder)
[![Docs.rs](https://docs.rs/mermaid-builder/badge.svg)](https://docs.rs/mermaid-builder)

**Mermaid Builder** is a Rust crate that provides a type-safe, builder-pattern-based API for generating [Mermaid](https://mermaid.js.org/) diagram syntax. It allows you to define diagrams programmatically in Rust and export them as strings that can be rendered by Mermaid tools.

The crate is [`no_std`](https://docs.rust-embedded.org/book/intro/no-std.html) compatible, using the `alloc` crate for dynamic memory allocation.

## Examples

### Flowchart

Flowcharts represent workflows or processes using nodes (shapes) and edges (arrows).

For more details on the Rust implementation, check the documentation for [`FlowchartBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/flowchart/struct.FlowchartBuilder.html), [`FlowchartNodeBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/flowchart/struct.FlowchartNodeBuilder.html), [`FlowchartEdgeBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/flowchart/struct.FlowchartEdgeBuilder.html), and [`Flowchart`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/flowchart/struct.Flowchart.html).

For more information about the Mermaid syntax, please refer to the [Mermaid Flowchart documentation](https://mermaid.js.org/syntax/flowchart.html).

```rust
use mermaid_builder::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = FlowchartBuilder::default();

    // Create nodes
    let node1 = builder
        .node(FlowchartNodeBuilder::default().label("Start")?)?;
    let node2 = builder
        .node(FlowchartNodeBuilder::default().label("End")?)?;

    // Create edge
    builder
        .edge(
            FlowchartEdgeBuilder::default()
                .source(node1)?
                .destination(node2)?
                .right_arrow_shape(ArrowShape::Normal)?
        )?;

    // Build the flowchart
    let flowchart = Flowchart::from(builder);

    // Print the mermaid syntax
    println!("{}", flowchart);

    let expected = r#"---
config:
  theme: default
  look: classic
  htmlLabels: true
  markdownAutoWrap: true
  flowchart:
    defaultRenderer: "dagre"
    curve: basis
---
flowchart LR
  v0@{shape: rect, label: "Start"}
  v1@{shape: rect, label: "End"}
  v0 ---> v1
"#;
    assert_eq!(flowchart.to_string(), expected);
    Ok(())
}
```

Output:

```mermaid
---
config:
  theme: default
  look: classic
  htmlLabels: true
  markdownAutoWrap: true
  flowchart:
    defaultRenderer: "dagre"
    curve: basis
---
flowchart LR
  v0@{shape: rect, label: "Start"}
  v1@{shape: rect, label: "End"}
  v0 ---> v1
```

### Class Diagram

Class diagrams describe the structure of a system by showing classes, their attributes, methods, and relationships.

For more details on the Rust implementation, check the documentation for [`ClassDiagramBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/class_diagram/type.ClassDiagramBuilder.html), [`ClassNodeBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/class_diagram/class_node/struct.ClassNodeBuilder.html), [`ClassEdgeBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/class_diagram/class_edge/builder/struct.ClassEdgeBuilder.html), and [`ClassDiagram`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/class_diagram/type.ClassDiagram.html).

For more information about the Mermaid syntax, please refer to the [Mermaid Class Diagram documentation](https://mermaid.js.org/syntax/classDiagram.html).

```rust
use mermaid_builder::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = ClassDiagramBuilder::default();

    // Create class nodes
    let animal = builder
        .node(ClassNodeBuilder::default().label("Animal")?)?;
    let dog = builder
        .node(ClassNodeBuilder::default().label("Dog")?)?;

    // Create inheritance edge
    builder
        .edge(
            ClassEdgeBuilder::default()
                .source(animal)?
                .destination(dog)?
                .right_arrow_shape(ArrowShape::Triangle)?
        )?;

    let class_diagram = ClassDiagram::from(builder);
    println!("{}", class_diagram);

    let expected = r#"---
config:
  class:
    hideEmptyMembersBox: false
---
classDiagram
  direction LR
  class v0["Animal"] {
  }
  class v1["Dog"] {
  }
  v0 --|> v1
"#;
    assert_eq!(class_diagram.to_string(), expected);
    Ok(())
}
```

Output:

```mermaid
---
config:
  class:
    hideEmptyMembersBox: false
---
classDiagram
  direction LR
  class v0["Animal"] {
  }
  class v1["Dog"] {
  }
  v0 --|> v1
```

### Entity Relationship Diagram

Entity Relationship (ER) diagrams model entities and the relationships between them. They are commonly used to design database schemas.

For more details on the Rust implementation, check the documentation for [`ERDiagramBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/entity_relationship/type.ERDiagramBuilder.html), [`ERNodeBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/entity_relationship/entity_relationship_node/struct.ERNodeBuilder.html), [`EREdgeBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/entity_relationship/entity_relationship_edge/type.EREdgeBuilder.html), and [`ERDiagram`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/entity_relationship/type.ERDiagram.html).

For more information about the Mermaid syntax, please refer to the [Mermaid Entity Relationship Diagram documentation](https://mermaid.js.org/syntax/entityRelationshipDiagram.html).

```rust
use mermaid_builder::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = ERDiagramBuilder::default();

    let customer = builder
        .node(ERNodeBuilder::default().label("CUSTOMER")?)?;
    let order = builder
        .node(ERNodeBuilder::default().label("ORDER")?)?;

    // Create relationship
    builder
        .edge(EREdgeBuilder::one_or_more(customer, order))?;

    let er_diagram = ERDiagram::from(builder);
    println!("{}", er_diagram);

    let expected = r#"erDiagram
  direction LR
  v0["CUSTOMER"]
  v1["ORDER"]
  v0 }|--|{ v1 : ""
"#;
    assert_eq!(er_diagram.to_string(), expected);
    Ok(())
}
```

Output:

```mermaid
erDiagram
  direction LR
  v0["CUSTOMER"]
  v1["ORDER"]
  v0 }|--|{ v1 : ""
```

### State Diagram

State diagrams describe the states of a system and the transitions between them. A state can hold a nested state diagram, and [`StateKind`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/state_diagram/enum.StateKind.html) marks start, end, choice, fork and join states.

For more details on the Rust implementation, check the documentation for [`StateDiagramBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/state_diagram/struct.StateDiagramBuilder.html), [`StateNodeBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/state_diagram/struct.StateNodeBuilder.html), [`StateEdgeBuilder`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/state_diagram/struct.StateEdgeBuilder.html), and [`StateDiagram`](https://docs.rs/mermaid-builder/latest/mermaid_builder/diagrams/state_diagram/struct.StateDiagram.html).

For more information about the Mermaid syntax, please refer to the [Mermaid State Diagram documentation](https://mermaid.js.org/syntax/stateDiagram.html).

```rust
use mermaid_builder::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = StateDiagramBuilder::default();

    let start = builder.node(StateNodeBuilder::default().kind(StateKind::Start))?;
    let ready = builder.node(StateNodeBuilder::default().label("Ready to run")?)?;
    let end = builder.node(StateNodeBuilder::default().kind(StateKind::End))?;

    builder.edge(StateEdgeBuilder::default().source(start)?.destination(ready.clone())?)?;
    builder.edge(StateEdgeBuilder::default().source(ready)?.destination(end)?.label("Done")?)?;

    let state_diagram = StateDiagram::from(builder);
    println!("{}", state_diagram);

    let expected = r#"stateDiagram-v2
    direction LR
    state "Ready to run" as S1
    [*] --> S1
    S1 --> [*] : Done
"#;
    assert_eq!(state_diagram.to_string(), expected);
    Ok(())
}
```

Output:

```mermaid
stateDiagram-v2
    direction LR
    state "Ready to run" as S1
    [*] --> S1
    S1 --> [*] : Done
```

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License.
