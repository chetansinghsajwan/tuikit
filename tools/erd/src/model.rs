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
}

impl Kind {
    /// The word shown above the type's name.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Kind::Struct => "struct",
            Kind::Enum => "enum",
            Kind::Trait => "trait",
            Kind::Alias => "type",
        }
    }
}

/// A type's name found inside a field's type, with how many of it the field holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reference {
    pub(crate) name: String,

    pub(crate) cardinality: Cardinality,
}

/// A field of a struct or a variant of an enum: the row of the diagram.
#[derive(Clone, Debug)]
pub(crate) struct Member {
    /// The field name (a tuple field is its position) or the variant name.
    pub(crate) name: String,

    /// What it holds, as written in the source and shortened for reading. Empty for a variant
    /// that carries nothing.
    pub(crate) ty: String,

    /// The types named inside `ty`.
    pub(crate) references: Vec<Reference>,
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

    /// The type it is implemented for, without its path.
    pub(crate) self_name: String,

    /// The types named in the trait's generics: `X` in `impl From<X> for Y`.
    pub(crate) args: Vec<Reference>,
}

/// A library crate and what it declares.
#[derive(Clone, Debug)]
pub(crate) struct Crate {
    pub(crate) name: String,

    pub(crate) nodes: Vec<Node>,

    pub(crate) impls: Vec<Impl>,
}
