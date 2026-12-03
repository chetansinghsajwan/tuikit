//! Tests for reading types, traits and impls, linking them and drawing the graph.

use crate::discover;
use crate::dot;
use crate::link::{self, Edge, EdgeKind};
use crate::model::{Cardinality, Crate, Kind};
use crate::scan::items_in;
use crate::types;
use std::fs;

/// The boxes in `source` the way the generator reads a crate's root module.
fn nodes(source: &str) -> Vec<crate::model::Node> {
    items_in(source, &[], false).unwrap().nodes
}

/// A crate of what `source` declares.
fn krate(source: &str) -> Crate {
    let items = items_in(source, &[], false).unwrap();
    Crate { name: "sample".into(), nodes: items.nodes, impls: items.impls }
}

/// The names of the boxes an arrow of `krate` goes from and to, for the arrows `keep` takes.
fn arrows(krate: &Crate, keep: impl Fn(&EdgeKind) -> bool) -> Vec<(String, String)> {
    link::link(krate)
        .edges
        .iter()
        .filter(|edge| keep(&edge.kind))
        .map(|edge| (krate.nodes[edge.from].name.clone(), krate.nodes[edge.to].name.clone()))
        .collect()
}

#[test]
fn a_struct_has_a_row_per_field() {
    let found = nodes("pub struct Row { pub name: String, pub size: u64 }");

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, Kind::Struct);
    let rows: Vec<_> = found[0].members.iter().map(|m| (m.name.as_str(), m.ty.as_str())).collect();
    assert_eq!(rows, [("name", "String"), ("size", "u64")]);
}

#[test]
fn tuple_fields_are_named_by_position() {
    let found = nodes("pub struct Pair(pub Left, pub Right);");

    let names: Vec<_> = found[0].members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["0", "1"]);
}

#[test]
fn an_enum_has_a_row_per_variant_with_its_payload() {
    let found = nodes("pub enum Event { Quit, Key(KeyEvent), Resize { width: u16, height: u16 } }");

    assert_eq!(found[0].kind, Kind::Enum);
    let rows: Vec<_> = found[0].members.iter().map(|m| (m.name.as_str(), m.ty.as_str())).collect();
    assert_eq!(
        rows,
        [("Quit", ""), ("Key", "(KeyEvent)"), ("Resize", "{ width: u16, height: u16 }")]
    );
}

#[test]
fn private_types_are_left_out_unless_asked_for() {
    let source = "pub struct Open; struct Hidden; pub(crate) enum Inner {}";

    assert_eq!(items_in(source, &[], false).unwrap().nodes.len(), 1);
    assert_eq!(items_in(source, &[], true).unwrap().nodes.len(), 3);
}

#[test]
fn test_modules_are_left_out() {
    let found = nodes("pub struct Real; #[cfg(test)] mod tests { pub struct Fake; }");

    let names: Vec<_> = found.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["Real"]);
}

#[test]
fn types_in_inline_modules_remember_the_module() {
    let found = nodes("pub mod tree { pub struct Row; }");

    assert_eq!(found[0].module, ["tree"]);
}

#[test]
fn paths_are_shortened_and_spacing_is_normal() {
    let ty: syn::Type = syn::parse_str("Option<std::ops::Range<usize>>").unwrap();
    assert_eq!(types::display(&ty), "Option<Range<usize>>");

    let ty: syn::Type = syn::parse_str("&'static [u8; 4]").unwrap();
    assert_eq!(types::display(&ty), "&'static [u8; 4]");

    let ty: syn::Type = syn::parse_str("Box<dyn Fn(&Context, Row) -> Line>").unwrap();
    assert_eq!(types::display(&ty), "Box<dyn Fn(&Context, Row) -> Line>");
}

#[test]
fn long_types_are_cut_with_an_ellipsis() {
    let clipped = types::clip("x".repeat(100));

    assert_eq!(clipped.chars().count(), 48);
    assert!(clipped.ends_with('…'));
}

#[test]
fn cardinality_follows_the_wrappers() {
    let holds = |text: &str, name: &str| {
        let ty: syn::Type = syn::parse_str(text).unwrap();
        types::references(&ty).into_iter().find(|r| r.name == name).unwrap().cardinality
    };

    assert_eq!(holds("Item", "Item"), Cardinality::One);
    assert_eq!(holds("Box<Item>", "Item"), Cardinality::One);
    assert_eq!(holds("Option<Item>", "Item"), Cardinality::Optional);
    assert_eq!(holds("Vec<Item>", "Item"), Cardinality::Many);
    assert_eq!(holds("Option<Vec<Item>>", "Item"), Cardinality::Many);
    assert_eq!(holds("HashMap<Key, Item>", "Item"), Cardinality::Many);
    assert_eq!(holds("[Item; 3]", "Item"), Cardinality::Many);
}

#[test]
fn a_field_links_to_the_type_it_holds() {
    let krate = krate("pub struct Pane { pub rows: Vec<Row>, pub title: String } pub struct Row;");
    let links = link::link(&krate);

    // `nodes` are in source order: Pane is 0, Row is 1.
    assert_eq!(
        links.edges,
        [Edge {
            from: 0,
            to: 1,
            kind: EdgeKind::Holds { member: 0, cardinality: Cardinality::Many }
        }]
    );
    assert!(links.warnings.is_empty());
}

#[test]
fn names_of_other_crates_are_not_linked() {
    let krate = krate("pub struct Pane { pub rows: Vec<String>, pub style: Style }");

    assert!(link::link(&krate).edges.is_empty());
}

#[test]
fn a_type_may_hold_itself() {
    let krate = krate("pub struct Tree { pub children: Vec<Tree> }");

    assert_eq!(link::link(&krate).edges.len(), 1);
}

#[test]
fn a_shared_name_goes_to_the_closest_module() {
    let source = "pub struct User { pub state: State }
        pub mod a { pub struct State; pub struct Holder { pub state: State } }
        pub mod b { pub struct State; }";
    let krate = krate(source);
    let links = link::link(&krate);

    let holder = krate.nodes.iter().position(|n| n.name == "Holder").unwrap();
    let edge = links.edges.iter().find(|e| e.from == holder).unwrap();
    assert_eq!(krate.nodes[edge.to].module, ["a"]);
}

#[test]
fn an_unresolvable_shared_name_links_to_all_and_warns() {
    let source = "pub struct User { pub state: State }
        pub mod a { pub struct State; }
        pub mod b { pub struct State; }";
    let links = link::link(&krate(source));

    assert_eq!(links.edges.len(), 2);
    assert_eq!(links.warnings.len(), 1);
}

#[test]
fn the_graph_has_a_port_per_member_and_an_arrow_from_it() {
    let krate = krate("pub struct Pane { pub row: Option<Row> } pub struct Row;");
    let text = dot::render(&krate, &link::link(&krate));

    assert!(text.contains("port=\"m0\""));
    assert!(text.contains("n0:m0:e -> n1 [headlabel=\"0..1\"];"));
}

#[test]
fn names_are_escaped_in_labels() {
    let krate = krate("pub struct Cell { pub f: fn(&str) -> Vec<u8> }");
    let text = dot::render(&krate, &link::link(&krate));

    assert!(text.contains("Vec&lt;u8&gt;"));
}

#[test]
fn libraries_are_found_below_a_folder_and_named_without_the_prefix() {
    let dir = std::env::temp_dir().join(format!("erd-test-{}", std::process::id()));
    let lib = dir.join("crates").join("ui");
    let bin = dir.join("crates").join("tool");
    fs::create_dir_all(lib.join("src")).unwrap();
    fs::create_dir_all(bin.join("src")).unwrap();
    fs::write(lib.join("Cargo.toml"), "[package]\nname = \"tuikit-ui\"\n").unwrap();
    fs::write(lib.join("src").join("lib.rs"), "").unwrap();
    fs::write(bin.join("Cargo.toml"), "[package]\nname = \"tuikit-tool\"\n").unwrap();
    fs::write(bin.join("src").join("main.rs"), "").unwrap();

    let found = discover::libraries(&dir).unwrap();
    fs::remove_dir_all(&dir).unwrap();

    let names: Vec<_> = found.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["ui"]);
}

#[test]
fn a_trait_has_a_row_per_method_and_its_supertraits() {
    let found = nodes(
        "pub trait Backend: Send + Sync { type Error; const NAME: &'static str; fn draw(&self, row: Row) -> Line; fn flush(&mut self); }",
    );

    assert_eq!(found[0].kind, Kind::Trait);
    assert_eq!(found[0].bounds, ["Send", "Sync"]);
    let rows: Vec<_> = found[0].members.iter().map(|m| (m.name.as_str(), m.ty.as_str())).collect();
    assert_eq!(
        rows,
        [
            ("type Error", ""),
            ("const NAME", "&'static str"),
            ("draw()", "-> Line"),
            ("flush()", ""),
        ]
    );
}

#[test]
fn a_type_alias_is_a_box_with_one_row() {
    let found = nodes("pub type Rows = Vec<Row>; pub struct Row;");

    let alias = found.iter().find(|n| n.name == "Rows").unwrap();
    assert_eq!(alias.kind, Kind::Alias);
    assert_eq!((alias.members[0].name.as_str(), alias.members[0].ty.as_str()), ("=", "Vec<Row>"));
}

#[test]
fn a_type_implements_a_trait_of_the_crate() {
    let krate = krate(
        "pub trait Navigable {} pub struct List; impl Navigable for List {} impl Default for List { fn default() -> Self { List } }",
    );

    // `Default` is not a trait of the crate, so only `Navigable` is drawn.
    assert_eq!(
        arrows(&krate, |kind| *kind == EdgeKind::Implements),
        [("List".to_string(), "Navigable".to_string())]
    );
}

#[test]
fn an_inherent_impl_draws_nothing() {
    let krate =
        krate("pub trait Navigable {} pub struct List; impl List { fn len(&self) -> usize { 0 } }");

    assert!(link::link(&krate).edges.is_empty());
}

#[test]
fn a_trait_extends_its_supertraits_of_the_crate() {
    let krate = krate("pub trait Base {} pub trait Backend: Base + Send {}");

    assert_eq!(
        arrows(&krate, |kind| *kind == EdgeKind::Implements),
        [("Backend".to_string(), "Base".to_string())]
    );
}

#[test]
fn a_boxed_trait_object_field_points_at_the_trait() {
    let krate = krate("pub trait Backend {} pub struct App { pub backend: Box<dyn Backend> }");

    assert_eq!(
        arrows(&krate, |kind| matches!(kind, EdgeKind::Holds { .. })),
        [("App".to_string(), "Backend".to_string())]
    );
}

#[test]
fn from_draws_a_conversion_from_the_source_to_the_target() {
    let krate = krate(
        "pub struct Row; pub struct Line; impl From<Row> for Line { fn from(_: Row) -> Line { Line } } impl From<String> for Line { fn from(_: String) -> Line { Line } }",
    );

    assert_eq!(
        arrows(&krate, |kind| *kind == EdgeKind::Converts),
        [("Row".to_string(), "Line".to_string())]
    );
}

#[test]
fn impls_in_test_code_are_ignored() {
    let items = items_in(
        "pub struct A; pub trait T {} #[cfg(test)] mod tests { impl T for A {} }",
        &[],
        false,
    )
    .unwrap();

    assert!(items.impls.is_empty());
}

#[test]
fn modules_become_clusters_in_the_graph() {
    let krate =
        krate("pub struct Top; pub mod tree { pub struct Row; pub mod deep { pub struct Leaf; } }");
    let text = dot::render(&krate, &link::link(&krate));

    assert!(text.contains("subgraph cluster_m_tree {"));
    assert!(text.contains("subgraph cluster_m_tree_deep {"));
    assert!(text.contains("label=\"tree\""));
}

#[test]
fn implements_and_conversion_arrows_have_their_own_styles() {
    let krate = krate(
        "pub trait T {} pub struct A; pub struct B; impl T for A {} impl From<A> for B { fn from(_: A) -> B { B } }",
    );
    let text = dot::render(&krate, &link::link(&krate));

    assert!(text.contains("style=dashed, arrowhead=onormal"));
    assert!(text.contains("style=dotted"));
}
