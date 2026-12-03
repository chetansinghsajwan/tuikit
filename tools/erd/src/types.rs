//! Reading a field's type: how to print it and which types of the crate it names.

use crate::model::{Cardinality, Reference};
use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::{GenericArgument, Path, PathArguments, ReturnType, Token, Type, TypeParamBound};

/// The type as it reads in the source, with the paths shortened: `std::ops::Range<usize>` is
/// `Range<usize>`.
pub(crate) fn display(ty: &Type) -> String {
    drop_path_prefixes(&tidy(&ty.to_token_stream().to_string()))
}

/// Joins the spaces `quote` puts between every token back into normal Rust spacing.
fn tidy(tokens: &str) -> String {
    let mut text = tokens.to_string();

    for (from, to) in [
        (" :: ", "::"),
        (" < ", "<"),
        ("< ", "<"),
        (" >", ">"),
        (" , ", ", "),
        ("& ", "&"),
        (" ;", ";"),
        (" (", "("),
        (" ?", "?"),
    ] {
        text = text.replace(from, to);
    }

    text
}

/// Removes the `a::b::` in front of names, keeping the last name.
fn drop_path_prefixes(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut word = String::new();
    let mut at = 0;

    while at < chars.len() {
        let c = chars[at];

        if c.is_alphanumeric() || c == '_' {
            word.push(c);
            at += 1;
        } else if c == ':' && chars.get(at + 1) == Some(&':') && !word.is_empty() {
            word.clear();
            at += 2;
        } else {
            out.push_str(&word);
            word.clear();
            out.push(c);
            at += 1;
        }
    }

    out.push_str(&word);
    out
}

/// Every name in `ty` that could be a type of the crate, with how many of it the type holds.
/// Names that are not the crate's (`Vec`, `String`) are included; the linker drops them.
pub(crate) fn references(ty: &Type) -> Vec<Reference> {
    let mut found = Vec::new();
    walk(ty, Cardinality::One, &mut found);
    found
}

/// How many of the inner type a wrapper holds: collections hold many, `Option` holds at most one,
/// everything else (`Box`, `Rc`, `Cow`) holds exactly what is inside.
fn wrapper(name: &str) -> Cardinality {
    match name {
        "Option" => Cardinality::Optional,
        "Vec" | "VecDeque" | "HashSet" | "BTreeSet" | "BinaryHeap" | "HashMap" | "BTreeMap"
        | "IndexMap" | "IndexSet" | "SmallVec" => Cardinality::Many,
        _ => Cardinality::One,
    }
}

/// Collects the names in `ty`, given how many of `ty` the enclosing type holds.
fn walk(ty: &Type, held: Cardinality, found: &mut Vec<Reference>) {
    match ty {
        Type::Path(path) => {
            if let Some(qself) = &path.qself {
                walk(&qself.ty, held, found);
            }
            walk_path(&path.path, held, found);
        }
        Type::Reference(reference) => walk(&reference.elem, held, found),
        Type::Ptr(pointer) => walk(&pointer.elem, held, found),
        Type::Paren(paren) => walk(&paren.elem, held, found),
        Type::Group(group) => walk(&group.elem, held, found),
        Type::Slice(slice) => walk(&slice.elem, held.max(Cardinality::Many), found),
        Type::Array(array) => walk(&array.elem, held.max(Cardinality::Many), found),
        Type::Tuple(tuple) => tuple.elems.iter().for_each(|elem| walk(elem, held, found)),
        Type::BareFn(function) => {
            function.inputs.iter().for_each(|input| walk(&input.ty, held, found));
            walk_return(&function.output, held, found);
        }
        Type::TraitObject(object) => walk_bounds(&object.bounds, held, found),
        Type::ImplTrait(object) => walk_bounds(&object.bounds, held, found),
        _ => {}
    }
}

/// Collects the names along a path and inside the generics of each segment.
fn walk_path(path: &Path, held: Cardinality, found: &mut Vec<Reference>) {
    let last = path.segments.len().saturating_sub(1);
    let qualifier: Vec<String> =
        path.segments.iter().take(last).map(|segment| segment.ident.to_string()).collect();

    for (position, segment) in path.segments.iter().enumerate() {
        let name = segment.ident.to_string();
        let inner = held.max(wrapper(&name));

        found.push(Reference {
            name,
            cardinality: held,
            qualifier: if position == last { qualifier.clone() } else { Vec::new() },
        });

        match &segment.arguments {
            PathArguments::AngleBracketed(angle) => {
                for argument in &angle.args {
                    match argument {
                        GenericArgument::Type(ty) => walk(ty, inner, found),
                        GenericArgument::AssocType(assoc) => walk(&assoc.ty, inner, found),
                        _ => {}
                    }
                }
            }
            PathArguments::Parenthesized(call) => {
                call.inputs.iter().for_each(|input| walk(input, inner, found));
                walk_return(&call.output, inner, found);
            }
            PathArguments::None => {}
        }
    }
}

/// Collects the names a trait object or `impl Trait` is bound by (`Box<dyn Fn(Row) -> Line>`).
fn walk_bounds(
    bounds: &Punctuated<TypeParamBound, Token![+]>,
    held: Cardinality,
    found: &mut Vec<Reference>,
) {
    for bound in bounds {
        if let TypeParamBound::Trait(bound) = bound {
            walk_path(&bound.path, held, found);
        }
    }
}

/// Collects the names in a return type, if it has one.
fn walk_return(output: &ReturnType, held: Cardinality, found: &mut Vec<Reference>) {
    if let ReturnType::Type(_, ty) = output {
        walk(ty, held, found);
    }
}

/// The longest a member's type is drawn; longer ones end in `…` so a row stays one line.
const MAX_TYPE_WIDTH: usize = 48;

/// Cuts `text` to `MAX_TYPE_WIDTH` characters, ending in `…` when it was longer.
pub(crate) fn clip(text: String) -> String {
    if text.chars().count() <= MAX_TYPE_WIDTH {
        return text;
    }

    let mut short: String = text.chars().take(MAX_TYPE_WIDTH - 1).collect();
    short.push('…');
    short
}
