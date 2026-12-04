//! Tests for reading types, traits and impls, linking them and drawing the graph.

use crate::discover;
use crate::dot;
use crate::link::{self, Edge, EdgeKind, End, Links};
use crate::model::{Cardinality, Category, Crate, Kind, Requirement};
use crate::scan::items_in;
use crate::types;
use crate::{front, page, style};
use std::fs;

/// The boxes in `source` the way the generator reads a crate's root module.
fn nodes(source: &str) -> Vec<crate::model::Node> {
    items_in(source, &[], false).unwrap().nodes
}

/// A crate of what `source` declares.
fn krate(source: &str) -> Crate {
    workspace(&[("sample", &[], source)]).remove(0)
}

/// Crates from `(name, the crates it depends on, source)`; the name is also how code reaches the
/// crate (`use ui::...`).
fn workspace(parts: &[(&str, &[&str], &str)]) -> Vec<Crate> {
    parts
        .iter()
        .map(|(name, dependencies, source)| {
            let items = items_in(source, &[], false).unwrap();

            Crate {
                category: Category::Library,
                summary: String::new(),
                name: name.to_string(),
                lib_name: name.to_string(),
                dependencies: dependencies.iter().map(ToString::to_string).collect(),
                nodes: items.nodes,
                impls: items.impls,
                uses: items.uses,
            }
        })
        .collect()
}

/// The arrows of a single crate.
fn links_of(krate: &Crate) -> Links {
    link::link_all(std::slice::from_ref(krate)).remove(0)
}

/// What an end of an arrow of crate `index` is called: `Name` for a box of the crate, `crate::Name`
/// for a stub.
fn end_name(crates: &[Crate], links: &Links, end: End) -> String {
    match end {
        End::Node(node) => crates[0].nodes[node].name.clone(),
        End::Foreign(stub) => {
            format!("{}::{}", links.foreign[stub].crate_name, links.foreign[stub].name)
        }
    }
}

/// The names of the boxes an arrow of `krate` goes from and to, for the arrows `keep` takes.
fn arrows(krate: &Crate, keep: impl Fn(&EdgeKind) -> bool) -> Vec<(String, String)> {
    let links = links_of(krate);
    let crates = std::slice::from_ref(krate);

    links
        .edges
        .iter()
        .filter(|edge| keep(&edge.kind))
        .map(|edge| (end_name(crates, &links, edge.from), end_name(crates, &links, edge.to)))
        .collect()
}

/// The arrows of crate `index` of `crates`, as `from -> to` for the arrows `keep` takes.
fn arrows_in(crates: &[Crate], index: usize, keep: impl Fn(&EdgeKind) -> bool) -> Vec<String> {
    let all = link::link_all(crates);
    let links = &all[index];
    let name = |end: End| match end {
        End::Node(node) => crates[index].nodes[node].name.clone(),
        End::Foreign(stub) => {
            format!("{}::{}", links.foreign[stub].crate_name, links.foreign[stub].name)
        }
    };

    links
        .edges
        .iter()
        .filter(|edge| keep(&edge.kind))
        .map(|edge| format!("{} -> {}", name(edge.from), name(edge.to)))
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
    let links = links_of(&krate);

    // `nodes` are in source order: Pane is 0, Row is 1.
    assert_eq!(
        links.edges,
        [Edge {
            from: End::Node(0),
            to: End::Node(1),
            kind: EdgeKind::Holds { member: 0, cardinality: Cardinality::Many }
        }]
    );
    assert!(links.warnings.is_empty());
}

#[test]
fn names_of_other_crates_are_not_linked() {
    let krate = krate("pub struct Pane { pub rows: Vec<String>, pub style: Style }");

    assert!(links_of(&krate).edges.is_empty());
}

#[test]
fn a_type_may_hold_itself() {
    let krate = krate("pub struct Tree { pub children: Vec<Tree> }");

    assert_eq!(links_of(&krate).edges.len(), 1);
}

#[test]
fn a_shared_name_goes_to_the_closest_module() {
    let source = "pub struct User { pub state: State }
        pub mod a { pub struct State; pub struct Holder { pub state: State } }
        pub mod b { pub struct State; }";
    let krate = krate(source);
    let links = links_of(&krate);

    let holder = krate.nodes.iter().position(|n| n.name == "Holder").unwrap();
    let edge = links.edges.iter().find(|e| e.from == End::Node(holder)).unwrap();
    let End::Node(target) = edge.to else { panic!("expected a box of the crate") };
    assert_eq!(krate.nodes[target].module, ["a"]);
}

#[test]
fn an_unresolvable_shared_name_links_to_all_and_warns() {
    let source = "pub struct User { pub state: State }
        pub mod a { pub struct State; }
        pub mod b { pub struct State; }";
    let links = links_of(&krate(source));

    assert_eq!(links.edges.len(), 2);
    assert_eq!(links.warnings.len(), 1);
}

#[test]
fn the_graph_has_a_port_per_member_and_an_arrow_from_it() {
    let krate = krate("pub struct Pane { pub row: Option<Row> } pub struct Row;");
    let text = dot::render(&krate, &links_of(&krate));

    assert!(text.contains("port=\"m0\""));
    assert!(text.contains("n0:m0:e -> n1 [headlabel=\"0..1\"];"));
}

#[test]
fn names_are_escaped_in_labels() {
    let krate = krate("pub struct Cell { pub f: fn(&str) -> Vec<u8> }");
    let text = dot::render(&krate, &links_of(&krate));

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

    assert!(links_of(&krate).edges.is_empty());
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
    let text = dot::render(&krate, &links_of(&krate));

    assert!(text.contains("subgraph cluster_m_tree {"));
    assert!(text.contains("subgraph cluster_m_tree_deep {"));
    assert!(text.contains("label=\"tree\""));
}

#[test]
fn implements_and_conversion_arrows_have_their_own_styles() {
    let krate = krate(
        "pub trait T {} pub struct A; pub struct B; impl T for A {} impl From<A> for B { fn from(_: A) -> B { B } }",
    );
    let text = dot::render(&krate, &links_of(&krate));

    assert!(text.contains("style=dashed, arrowhead=onormal"));
    assert!(text.contains("style=dotted"));
}

#[test]
fn trait_items_say_whether_an_impl_must_provide_them() {
    let found = nodes(
        "pub trait Backend { type Error; type Output = u8; const NAME: &'static str; const SIZE: usize = 4; fn draw(&self); fn flush(&mut self) {} }",
    );

    let rows: Vec<_> = found[0].members.iter().map(|m| (m.name.as_str(), m.requirement)).collect();
    assert_eq!(
        rows,
        [
            ("type Error", Some(Requirement::Required)),
            ("type Output", Some(Requirement::Provided)),
            ("const NAME", Some(Requirement::Required)),
            ("const SIZE", Some(Requirement::Provided)),
            ("draw()", Some(Requirement::Required)),
            ("flush()", Some(Requirement::Provided)),
        ]
    );
}

#[test]
fn only_trait_rows_carry_a_requirement_mark_in_the_graph() {
    let krate = krate("pub trait T { fn a(&self); fn b(&self) {} } pub struct S { pub x: u8 }");
    let text = dot::render(&krate, &links_of(&krate));

    assert!(text.contains("●"));
    assert!(text.contains("○"));
    assert_eq!(text.matches('●').count(), 1);
}

#[test]
fn a_type_imported_from_a_dependency_is_drawn_as_a_stub() {
    let crates = workspace(&[
        ("ui", &[], "pub struct Theme;"),
        ("pv", &["ui"], "use ui::Theme; pub struct View { pub theme: Theme }"),
    ]);

    assert_eq!(arrows_in(&crates, 1, |_| true), ["View -> ui::Theme"]);
}

#[test]
fn a_path_through_the_dependency_needs_no_import() {
    let crates = workspace(&[
        ("ui", &[], "pub struct Theme;"),
        ("pv", &["ui"], "pub struct View { pub theme: ui::Theme }"),
    ]);

    assert_eq!(arrows_in(&crates, 1, |_| true), ["View -> ui::Theme"]);
}

#[test]
fn a_module_imported_from_a_dependency_qualifies_its_types() {
    let crates = workspace(&[
        ("ui", &[], "pub mod graph { pub struct Grid; }"),
        ("pv", &["ui"], "use ui::graph; pub struct View { pub grid: graph::Grid }"),
    ]);

    assert_eq!(arrows_in(&crates, 1, |_| true), ["View -> ui::Grid"]);
}

#[test]
fn a_glob_import_and_a_rename_are_followed() {
    let crates = workspace(&[
        ("ui", &[], "pub struct Theme; pub struct Pane;"),
        ("a", &["ui"], "use ui::*; pub struct View { pub theme: Theme }"),
        ("b", &["ui"], "use ui::Pane as Frame; pub struct View { pub frame: Frame }"),
    ]);

    assert_eq!(arrows_in(&crates, 1, |_| true), ["View -> ui::Theme"]);
    assert_eq!(arrows_in(&crates, 2, |_| true), ["View -> ui::Pane"]);
}

#[test]
fn a_name_that_was_not_imported_is_not_linked() {
    let crates = workspace(&[
        ("ui", &[], "pub struct Theme;"),
        ("pv", &["ui"], "pub struct View { pub theme: Theme }"),
    ]);

    assert!(arrows_in(&crates, 1, |_| true).is_empty());
}

#[test]
fn a_crate_that_is_not_a_dependency_is_not_linked() {
    let crates = workspace(&[
        ("ui", &[], "pub struct Theme;"),
        ("pv", &[], "use ui::Theme; pub struct View { pub theme: Theme }"),
    ]);

    assert!(arrows_in(&crates, 1, |_| true).is_empty());
}

#[test]
fn the_folder_of_a_use_picks_between_boxes_of_one_name() {
    let crates = workspace(&[
        ("ui", &[], "pub mod symbol { pub enum Kind {} } pub mod list { pub enum Kind {} }"),
        ("pv", &["ui"], "use ui::symbol::Kind; pub struct Row { pub kind: Kind }"),
    ]);
    let all = link::link_all(&crates);

    assert_eq!(all[1].foreign.len(), 1);
    assert_eq!(crates[0].nodes[all[1].foreign[0].node_index].module, ["symbol"]);
    assert!(all[1].warnings.is_empty());
}

#[test]
fn a_trait_implemented_in_another_crate_shows_at_the_trait_too() {
    let crates = workspace(&[
        ("app", &[], "pub trait App {}"),
        ("pv", &["app"], "use app::App; pub struct Viewer; impl App for Viewer {}"),
    ]);
    let implements = |kind: &EdgeKind| *kind == EdgeKind::Implements;

    assert_eq!(arrows_in(&crates, 1, implements), ["Viewer -> app::App"]);
    assert_eq!(arrows_in(&crates, 0, implements), ["pv::Viewer -> App"]);
}

#[test]
fn a_conversion_from_another_crates_type_is_drawn() {
    let crates = workspace(&[
        ("ui", &[], "pub struct Color;"),
        ("pv", &["ui"], "use ui::Color; pub struct Tint; impl From<Color> for Tint {}"),
    ]);

    assert_eq!(arrows_in(&crates, 1, |kind| *kind == EdgeKind::Converts), ["ui::Color -> Tint"]);
}

#[test]
fn a_stub_links_to_the_diagram_of_its_crate() {
    let crates = workspace(&[
        ("ui", &[], "pub struct Theme;"),
        ("pv", &["ui"], "use ui::Theme; pub struct View { pub theme: Theme }"),
    ]);
    let all = link::link_all(&crates);
    let text = dot::render(&crates[1], &all[1]);

    assert!(text.contains("URL=\"index.html#ui\""));
}

#[test]
fn the_svg_is_inlined_without_its_prolog() {
    let file =
        "<?xml version=\"1.0\"?>\n<!DOCTYPE svg PUBLIC \"x\" \"y\">\n<svg width=\"1\"></svg>\n";

    assert_eq!(page::markup(file), "<svg width=\"1\"></svg>\n");
}

#[test]
fn a_crate_is_grouped_by_where_it_sits() {
    use std::path::Path;

    let category = |dir: &str| discover::category_of(Path::new(dir));

    assert_eq!(category("crates/ui"), Category::Library);
    assert_eq!(category("crates/panels/git-panel"), Category::Panel);
    assert_eq!(category("tools/gu"), Category::Tool);
    assert_eq!(category("tools/nu/core"), Category::Tool);
}

#[test]
fn the_summary_is_the_first_sentence_of_the_crate_docs() {
    let source = "//! The app runner: the terminal and the loop. A tool implements `App`.\n//!\n//! More.\n\npub struct A;";

    assert_eq!(
        crate::scan::summary_of(source).unwrap(),
        "The app runner: the terminal and the loop."
    );
}

#[test]
fn a_summary_spans_the_lines_of_its_paragraph_and_may_be_missing() {
    let two_lines = "//! One sentence that\n//! goes on.\n";

    assert_eq!(crate::scan::summary_of(two_lines).unwrap(), "One sentence that goes on.");
    assert_eq!(crate::scan::summary_of("pub struct A;").unwrap(), "");
}

#[test]
fn a_long_summary_is_cut() {
    let source = format!("//! {}\n", "word ".repeat(80));
    let summary = crate::scan::summary_of(&source).unwrap();

    assert_eq!(summary.chars().count(), 200);
    assert!(summary.ends_with('…'));
}

#[test]
fn backticks_become_code_and_everything_is_escaped() {
    assert_eq!(
        style::inline_code("use `App<T>` & more"),
        "use <code>App&lt;T&gt;</code> &amp; more"
    );
}

#[test]
fn the_front_page_groups_crates_and_links_diagrams_only_for_drawn_ones() {
    let mut crates = workspace(&[("ui", &[], ""), ("gu", &[], ""), ("git_panel", &[], "")]);
    crates[0].summary = "Shared design.".into();
    crates[1].category = Category::Tool;
    crates[2].category = Category::Panel;
    let drawn = std::iter::once("ui".to_string()).collect();

    let dir = std::env::temp_dir().join(format!("erd-front-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("index.html");
    front::write(&path, &crates, &drawn).unwrap();
    let html = fs::read_to_string(&path).unwrap();
    fs::remove_dir_all(&dir).unwrap();

    let libraries = html.find("<h2>Libraries</h2>").unwrap();
    let panels = html.find("<h2>Panels</h2>").unwrap();
    let tools = html.find("<h2>Tools</h2>").unwrap();
    assert!(libraries < panels && panels < tools);
    assert!(html.contains("Shared design."));
    assert!(html.contains("href=\"erd/index.html#ui\""));
    assert!(!html.contains("erd/index.html#gu"));
    assert!(html.contains("href=\"gu/index.html\""));
}

#[test]
fn a_summary_that_starts_with_the_crate_name_drops_it() {
    use crate::scan::without_own_name;

    assert_eq!(without_own_name("`ui`: shared design.", &["ui"]), "Shared design.");
    assert_eq!(without_own_name("The app runner.", &["app"]), "The app runner.");
    assert_eq!(without_own_name("`git_panel`: a panel.", &["git-panel", "git_panel"]), "A panel.");
}

#[test]
fn the_public_functions_of_a_module_are_one_box() {
    let found = nodes(
        "pub fn row(x: u8, name: &str) -> Row { todo!() } fn hidden() {} pub mod tree { pub fn walk() {} }
         #[cfg(test)] mod tests { pub fn helper() {} } pub struct Row;",
    );

    let boxes: Vec<_> =
        found.iter().filter(|n| n.kind == Kind::Functions).map(|n| (n.module.clone(), n)).collect();
    assert_eq!(boxes.len(), 2);

    let (_, root) = boxes.iter().find(|(module, _)| module.is_empty()).unwrap();
    let rows: Vec<_> = root.members.iter().map(|m| (m.name.as_str(), m.ty.as_str())).collect();
    assert_eq!(rows, [("row()", "(x: u8, name: &str) -> Row")]);

    let (_, tree) = boxes.iter().find(|(module, _)| module == &["tree"]).unwrap();
    assert_eq!(tree.members[0].name, "walk()");
}

#[test]
fn a_box_of_functions_draws_no_arrows_and_cannot_be_named() {
    let krate = krate("pub fn functions() {} pub struct S { pub f: functions }");

    assert!(links_of(&krate).edges.is_empty());
}

#[test]
fn a_foldable_box_leaves_a_marker_for_its_label_and_for_the_port_of_its_arrows() {
    let krate =
        krate("pub struct Pane { pub a: u8, pub row: Row } pub struct Row { pub only: u8 }");
    let view = dot::render_interactive(&krate, &links_of(&krate));

    // `Pane` has two rows and folds; `Row` has one and is drawn as it is.
    assert!(view.dot.contains("n0 [label=<«label:n0»>];"));
    assert!(view.dot.contains("n0«n0|:m1:e» -> n1;"));
    assert_eq!(view.labels.keys().collect::<Vec<_>>(), ["n0"]);
    assert!(view.labels["n0"].open.contains("▾"));
    assert!(view.labels["n0"].open.contains("port=\"m1\""));
    assert!(view.labels["n0"].closed.contains("▸"));
    assert!(view.labels["n0"].closed.contains("2 fields"));
    assert!(!view.labels["n0"].closed.contains("port="));
}

#[test]
fn only_a_box_with_many_rows_starts_folded() {
    let fields = |count: usize| {
        let body: String = (0..count).map(|i| format!("pub f{i}: u8, ")).collect();
        krate(&format!("pub struct Big {{ {body} }}"))
    };

    let twelve = fields(12);
    let thirteen = fields(13);

    assert!(dot::render_interactive(&twelve, &links_of(&twelve)).collapsed.is_empty());
    assert_eq!(dot::render_interactive(&thirteen, &links_of(&thirteen)).collapsed, ["n0"]);
}

#[test]
fn the_static_graph_has_no_markers_and_no_fold_signs() {
    let krate =
        krate("pub struct Pane { pub a: u8, pub row: Row } pub struct Row { pub only: u8 }");
    let text = dot::render(&krate, &links_of(&krate));

    assert!(!text.contains('«'));
    assert!(!text.contains('▾') && !text.contains('▸'));
    assert!(text.contains("n0:m1:e -> n1;"));
}

#[test]
fn the_interactive_page_carries_each_model_as_json_and_the_pinned_script() {
    let source = "pub struct Pane { pub a: u8, pub row: Row } pub struct Row { pub only: u8 }";
    let krate = krate(source);
    let view = dot::render_interactive(&krate, &links_of(&krate));

    let entries = vec![page::Entry {
        name: "sample".into(),
        category: Category::Library,
        diagram: page::Diagram::Interactive(view),
        type_count: 2,
        function_count: 0,
        arrow_count: 1,
    }];

    let dir = std::env::temp_dir().join(format!("erd-interactive-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    page::write_index(&dir, &entries).unwrap();
    let html = fs::read_to_string(dir.join("index.html")).unwrap();
    fs::remove_dir_all(&dir).unwrap();

    assert!(html.contains("class=\"crate-diagram\""));
    assert!(html.contains("viz@3.31.0/dist/viz-global.js"));
    assert!(html.contains("integrity=\"sha384-"));
    assert!(html.contains("data-fold=\"closed\""));

    let start = html.find("class=\"model\">").unwrap() + "class=\"model\">".len();
    let json = &html[start..start + html[start..].find("</script>").unwrap()];
    assert!(!json.contains("</"), "a `</` would end the script element early");

    let model: serde_json::Value = serde_json::from_str(&json.replace("<\\/", "</")).unwrap();
    assert!(model["dot"].as_str().unwrap().contains("«label:n0»"));
    assert!(model["nodes"]["n0"]["closed"].as_str().unwrap().contains("2 fields"));
    assert_eq!(model["collapsed"].as_array().unwrap().len(), 0);
}
