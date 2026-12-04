//! What the generator knows about a crate: its types, what each one holds, and how many.

/// How many of a type a field or variant holds, the number an ERD puts on the end of a line.
/// Ordered from least to most, so the larger of two is the wider one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Cardinality {
    /// Exactly one (a plain field, `Box<T>`).
    One,

    /// Zero or one (`Option<T>`).
    Optional,

    /// Any number (`Vec<T>`, `HashMap<K, V>`, a slice or an array).
    Many,
}

impl Cardinality {
    /// The text on the line, or `None` for exactly one, which is left unmarked.
    pub(crate) fn label(self) -> Option<&'static str> {
        match self {
            Cardinality::One => None,
            Cardinality::Optional => Some("0..1"),
            Cardinality::Many => Some("*"),
        }
    }
}

/// What a box of the diagram is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Struct,
    Enum,

    /// A trait: its rows are its methods, associated types and constants.
    Trait,

    /// A type alias: its one row is what it names.
    Alias,

    /// The public free functions of one module: a row each.
    Functions,
}

impl Kind {
    /// The word shown above the type's name.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Kind::Struct => "struct",
            Kind::Enum => "enum",
            Kind::Trait => "trait",
            Kind::Alias => "type",
            Kind::Functions => "fns",
        }
    }
}

/// A type's name found inside a field's type, with how many of it the field holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reference {
    pub(crate) name: String,

    pub(crate) cardinality: Cardinality,

    /// The path the name was written with, without the name: `["ui", "symbol"]` for
    /// `ui::symbol::Kind`, `["graph"]` for `graph::Grid`. Empty for a bare name.
    pub(crate) qualifier: Vec<String>,
}

/// Whether an item of a trait must be written by whoever implements the trait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Requirement {
    /// No default: every `impl` has to provide it.
    Required,

    /// Has a default body or value: an `impl` may leave it out.
    Provided,
}

/// A field of a struct or a variant of an enum, or an item of a trait: the row of the diagram.
#[derive(Clone, Debug)]
pub(crate) struct Member {
    /// The field name (a tuple field is its position) or the variant name.
    pub(crate) name: String,

    /// What it holds, as written in the source and shortened for reading. Empty for a variant
    /// that carries nothing.
    pub(crate) ty: String,

    /// The types named inside `ty`.
    pub(crate) references: Vec<Reference>,

    /// For an item of a trait, whether an `impl` must provide it; `None` for everything else.
    pub(crate) requirement: Option<Requirement>,
}

/// A struct, an enum, a trait or a type alias with its members: the box of the diagram.
#[derive(Clone, Debug)]
pub(crate) struct Node {
    pub(crate) name: String,

    pub(crate) kind: Kind,

    /// The modules the type sits in, outermost first, to tell two types of one name apart.
    pub(crate) module: Vec<String>,

    pub(crate) members: Vec<Member>,

    /// For a trait, the names of its supertraits (`Backend: Send + Sync`); empty for the rest.
    pub(crate) bounds: Vec<String>,
}

/// An `impl Trait for Type` block, by name: what the diagram needs to draw "implements" and
/// conversion arrows.
#[derive(Clone, Debug)]
pub(crate) struct Impl {
    /// The module the block is written in.
    pub(crate) module: Vec<String>,

    /// The trait, without its path (`Navigable`, `From`).
    pub(crate) trait_name: String,

    /// The path the trait was written with, without its name (`["app"]` for `impl app::App for`).
    pub(crate) trait_qualifier: Vec<String>,

    /// The type it is implemented for, without its path.
    pub(crate) self_name: String,

    /// The types named in the trait's generics: `X` in `impl From<X> for Y`.
    pub(crate) args: Vec<Reference>,
}

/// A `use` declaration, flattened to one path: `use ui::{Theme, keys::Command as Cmd}` is two.
#[derive(Clone, Debug)]
pub(crate) struct Use {
    /// The path, from its first segment: `["ui", "keys", "Command"]`. For a glob, the folder it
    /// opens.
    pub(crate) path: Vec<String>,

    /// The name it is bound to when that is not the last segment (`use x as y`).
    pub(crate) alias: Option<String>,

    /// Whether it is `use path::*`.
    pub(crate) glob: bool,
}

impl Use {
    /// The name this declaration makes available, or `None` for a glob.
    pub(crate) fn binding(&self) -> Option<&str> {
        if self.glob {
            return None;
        }

        self.alias.as_deref().or_else(|| self.path.last().map(String::as_str))
    }
}

/// Where a crate sits in the workspace, which is how the docs group it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Category {
    /// A shared building block (`crates/`).
    Library,

    /// An editor panel (`crates/panels/`).
    Panel,

    /// A tool: its library part (`tools/`).
    Tool,
}

impl Category {
    /// Every category, in the order the docs list them.
    pub(crate) const ALL: [Category; 3] = [Category::Library, Category::Panel, Category::Tool];

    /// The heading of the group.
    pub(crate) fn title(self) -> &'static str {
        match self {
            Category::Library => "Libraries",
            Category::Panel => "Panels",
            Category::Tool => "Tools",
        }
    }

    /// One line on what the group is.
    pub(crate) fn blurb(self) -> &'static str {
        match self {
            Category::Library => {
                "The shared building blocks every tool and the editor are made of."
            }
            Category::Panel => "Panels the editor embeds, each independent of any one editor.",
            Category::Tool => "The programs. What a tool exposes as a library is documented here.",
        }
    }
}

/// A library crate and what it declares.
#[derive(Clone, Debug)]
pub(crate) struct Crate {
    pub(crate) category: Category,

    /// The first sentence of the crate's own docs, or empty when it has none.
    pub(crate) summary: String,

    /// The name the diagram is drawn under: the package name without `tuikit-`.
    pub(crate) name: String,

    /// The name code uses to reach the crate (`use ui::...`).
    pub(crate) lib_name: String,

    /// The `lib_name` of every workspace library this one depends on.
    pub(crate) dependencies: Vec<String>,

    pub(crate) nodes: Vec<Node>,

    pub(crate) impls: Vec<Impl>,

    pub(crate) uses: Vec<Use>,
}
