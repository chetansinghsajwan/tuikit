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

/// A struct or an enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Struct,
    Enum,
}

impl Kind {
    /// The word shown above the type's name.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Kind::Struct => "struct",
            Kind::Enum => "enum",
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

/// A struct or an enum with its members: the box of the diagram.
#[derive(Clone, Debug)]
pub(crate) struct Node {
    pub(crate) name: String,

    pub(crate) kind: Kind,

    /// The modules the type sits in, outermost first, to tell two types of one name apart.
    pub(crate) module: Vec<String>,

    pub(crate) members: Vec<Member>,
}

/// A library crate and the types it declares.
#[derive(Clone, Debug)]
pub(crate) struct Crate {
    pub(crate) name: String,

    pub(crate) nodes: Vec<Node>,
}
