//! Finding what a crate declares: reading its source files and collecting its structs, enums,
//! traits, type aliases and the trait impls that tie them together.

use crate::discover::Library;
use crate::error::Error;
use crate::model::{Crate, Impl, Kind, Member, Node, Reference, Requirement, Use};
use crate::types;
use quote::ToTokens;
use std::fs;
use std::path::{Path, PathBuf};
use syn::{
    Attribute, Fields, FnArg, Item, ItemEnum, ItemFn, ItemImpl, ItemStruct, ItemTrait, ItemType,
    ItemUse, ReturnType, TraitItem, Type, TypeParamBound, UseTree, Visibility,
};

/// What one source file declares.
#[derive(Debug, Default)]
pub(crate) struct Items {
    pub(crate) nodes: Vec<Node>,

    pub(crate) impls: Vec<Impl>,

    pub(crate) uses: Vec<Use>,
}

/// The library `library`, which depends on the libraries named `dependencies` (by `lib_name`).
/// Only the `pub` types are drawn unless `include_private` is set. Every `.rs` file under `src/`
/// is read, so code behind a `cfg` for another platform is drawn too; test code is not.
pub(crate) fn scan_crate(
    library: &Library,
    dependencies: Vec<String>,
    include_private: bool,
) -> Result<Crate, Error> {
    let src = library.dir.join("src");
    let mut nodes = Vec::new();
    let mut impls = Vec::new();
    let mut uses = Vec::new();

    for file in source_files(&src)? {
        let text = fs::read_to_string(&file).map_err(|source| Error::io(&file, source))?;
        let module = module_of(&src, &file);
        let found = items_in(&text, &module, include_private)
            .map_err(|source| Error::Parse { path: file.clone(), source })?;
        nodes.extend(found.nodes);
        impls.extend(found.impls);
        uses.extend(found.uses);
    }

    nodes.sort_by(|a, b| (&a.module, &a.name).cmp(&(&b.module, &b.name)));

    Ok(Crate {
        category: library.category,
        summary: crate_summary(&src.join("lib.rs"), &[&library.name, &library.lib_name])?,
        name: library.name.clone(),
        lib_name: library.lib_name.clone(),
        dependencies,
        nodes,
        impls,
        uses,
    })
}

/// The first sentence of the crate docs (`//!`) at the top of `lib_rs`, or empty when there are none.
/// `names` are what the crate is called; a sentence that starts by naming the crate (`` `ui`: ``)
/// is shortened to what follows, since the page shows the name beside it.
fn crate_summary(lib_rs: &Path, names: &[&str]) -> Result<String, Error> {
    let text = fs::read_to_string(lib_rs).map_err(|source| Error::io(lib_rs, source))?;
    let summary =
        summary_of(&text).map_err(|source| Error::Parse { path: lib_rs.to_path_buf(), source })?;

    Ok(without_own_name(&summary, names))
}

/// `summary` without a leading `` `name`: `` for one of `names`, starting with a capital again.
pub(crate) fn without_own_name(summary: &str, names: &[&str]) -> String {
    let rest = names.iter().find_map(|name| summary.strip_prefix(&format!("`{name}`: ")));

    let Some(rest) = rest else {
        return summary.to_string();
    };

    let mut chars = rest.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// The `.rs` files below `dir`, in a stable order, without the tests.
fn source_files(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|source| Error::io(dir, source))?
        .map(|entry| entry.map(|entry| entry.path()).map_err(|source| Error::io(dir, source)))
        .collect::<Result<_, _>>()?;
    entries.sort();

    let mut files = Vec::new();

    for path in entries {
        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();

        if path.is_dir() {
            if name != "tests" {
                files.extend(source_files(&path)?);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" {
            files.push(path);
        }
    }

    Ok(files)
}

/// The modules a file declares its items in: `src/tree/mod.rs` is `tree`, `src/lib.rs` is none.
fn module_of(src: &Path, file: &Path) -> Vec<String> {
    let relative = file.strip_prefix(src).unwrap_or(file);
    let mut module: Vec<String> = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy().trim_end_matches(".rs").to_string())
        .collect();

    if module.last().is_some_and(|last| matches!(last.as_str(), "mod" | "lib" | "main")) {
        module.pop();
    }

    module
}

/// What `source` declares, with the items in inline modules, as found in the module `module`.
pub(crate) fn items_in(
    source: &str,
    module: &[String],
    include_private: bool,
) -> Result<Items, syn::Error> {
    let file = syn::parse_file(source)?;
    let mut items = Items::default();
    collect(&file.items, &mut module.to_vec(), include_private, &mut items);
    Ok(items)
}

/// Adds what `items` declare to `found`, going into inline modules. The public free functions of
/// a module become one box of their own.
fn collect(items: &[Item], module: &mut Vec<String>, include_private: bool, found: &mut Items) {
    let mut functions = Vec::new();

    for item in items {
        match item {
            Item::Struct(item) if is_shown(&item.vis, &item.attrs, include_private) => {
                found.nodes.push(struct_node(item, module));
            }
            Item::Enum(item) if is_shown(&item.vis, &item.attrs, include_private) => {
                found.nodes.push(enum_node(item, module));
            }
            Item::Trait(item) if is_shown(&item.vis, &item.attrs, include_private) => {
                found.nodes.push(trait_node(item, module));
            }
            Item::Type(item) if is_shown(&item.vis, &item.attrs, include_private) => {
                found.nodes.push(alias_node(item, module));
            }
            Item::Fn(item) if is_shown(&item.vis, &item.attrs, include_private) => {
                functions.push(function_member(item));
            }
            Item::Impl(item) if !is_test_only(&item.attrs) => {
                found.impls.extend(impl_of(item, module));
            }
            Item::Use(item) if !is_test_only(&item.attrs) => found.uses.extend(uses_of(item)),
            Item::Mod(item) if !is_test_only(&item.attrs) => {
                if let Some((_, inner)) = &item.content {
                    module.push(item.ident.to_string());
                    collect(inner, module, include_private, found);
                    module.pop();
                }
            }
            _ => {}
        }
    }

    if !functions.is_empty() {
        found.nodes.push(Node {
            name: "functions".to_string(),
            kind: Kind::Functions,
            module: module.to_vec(),
            members: functions,
            bounds: Vec::new(),
        });
    }
}

/// Whether an item is drawn: not test code, and `pub` unless private ones are asked for.
fn is_shown(visibility: &Visibility, attrs: &[Attribute], include_private: bool) -> bool {
    !is_test_only(attrs) && (include_private || matches!(visibility, Visibility::Public(_)))
}

/// Whether the attributes say `#[cfg(test)]`.
fn is_test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg") && attr.parse_args::<syn::Ident>().is_ok_and(|id| id == "test")
    })
}

/// The box for a struct: one row per field.
fn struct_node(item: &ItemStruct, module: &[String]) -> Node {
    let members = match &item.fields {
        Fields::Unit => Vec::new(),
        fields => fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                let name =
                    field.ident.as_ref().map_or_else(|| index.to_string(), ToString::to_string);

                Member {
                    name,
                    ty: types::clip(types::display(&field.ty)),
                    references: types::references(&field.ty),
                    requirement: None,
                }
            })
            .collect(),
    };

    node(&item.ident, Kind::Struct, module, members)
}

/// The box for an enum: one row per variant, with what the variant carries.
fn enum_node(item: &ItemEnum, module: &[String]) -> Node {
    let members = item
        .variants
        .iter()
        .map(|variant| {
            let shown: Vec<String> = variant
                .fields
                .iter()
                .map(|field| match &field.ident {
                    Some(name) => format!("{name}: {}", types::display(&field.ty)),
                    None => types::display(&field.ty),
                })
                .collect();

            let ty = match &variant.fields {
                Fields::Unit => String::new(),
                Fields::Unnamed(_) => format!("({})", shown.join(", ")),
                Fields::Named(_) => format!("{{ {} }}", shown.join(", ")),
            };

            let references: Vec<Reference> =
                variant.fields.iter().flat_map(|field| types::references(&field.ty)).collect();

            Member {
                name: variant.ident.to_string(),
                ty: types::clip(ty),
                references,
                requirement: None,
            }
        })
        .collect();

    node(&item.ident, Kind::Enum, module, members)
}

/// The box for a trait: one row per method (`draw()` with its return type), associated type and
/// constant, and the names of its supertraits.
fn trait_node(item: &ItemTrait, module: &[String]) -> Node {
    let members = item
        .items
        .iter()
        .filter_map(|member| match member {
            TraitItem::Fn(method) => {
                let ty = match &method.sig.output {
                    syn::ReturnType::Default => String::new(),
                    syn::ReturnType::Type(_, ty) => format!("-> {}", types::display(ty)),
                };

                Some(Member {
                    name: format!("{}()", method.sig.ident),
                    ty: types::clip(ty),
                    references: Vec::new(),
                    requirement: Some(requirement(method.default.is_none())),
                })
            }
            TraitItem::Type(assoc) => Some(Member {
                name: format!("type {}", assoc.ident),
                ty: String::new(),
                references: Vec::new(),
                requirement: Some(requirement(assoc.default.is_none())),
            }),
            TraitItem::Const(constant) => Some(Member {
                name: format!("const {}", constant.ident),
                ty: types::clip(types::display(&constant.ty)),
                references: Vec::new(),
                requirement: Some(requirement(constant.default.is_none())),
            }),
            _ => None,
        })
        .collect();

    let bounds = item
        .supertraits
        .iter()
        .filter_map(|bound| match bound {
            TypeParamBound::Trait(bound) => {
                bound.path.segments.last().map(|segment| segment.ident.to_string())
            }
            _ => None,
        })
        .collect();

    Node { bounds, ..node(&item.ident, Kind::Trait, module, members) }
}

/// The row of a free function: `name()` and its parameters and return type, as `(a: A) -> R`.
fn function_member(item: &ItemFn) -> Member {
    let params: Vec<String> = item
        .sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            FnArg::Typed(typed) => {
                Some(format!("{}: {}", typed.pat.to_token_stream(), types::display(&typed.ty)))
            }
            FnArg::Receiver(_) => None,
        })
        .collect();

    let output = match &item.sig.output {
        ReturnType::Default => String::new(),
        ReturnType::Type(_, ty) => format!(" -> {}", types::display(ty)),
    };

    Member {
        name: format!("{}()", item.sig.ident),
        ty: types::clip(format!("({}){output}", params.join(", "))),
        references: Vec::new(),
        requirement: None,
    }
}

/// Whether an item of a trait is required, from whether it lacks a default.
fn requirement(lacks_default: bool) -> Requirement {
    if lacks_default { Requirement::Required } else { Requirement::Provided }
}

/// The box for a type alias: one row, `=` and the type it names.
fn alias_node(item: &ItemType, module: &[String]) -> Node {
    let member = Member {
        name: "=".to_string(),
        ty: types::clip(types::display(&item.ty)),
        references: types::references(&item.ty),
        requirement: None,
    };

    node(&item.ident, Kind::Alias, module, vec![member])
}

/// A box with no supertraits.
fn node(name: &syn::Ident, kind: Kind, module: &[String], members: Vec<Member>) -> Node {
    Node { name: name.to_string(), kind, module: module.to_vec(), members, bounds: Vec::new() }
}

/// The `impl Trait for Type` block `item`, or `None` for an inherent `impl Type` or a block for a
/// type that is not a plain name (`impl Trait for &[T]`).
fn impl_of(item: &ItemImpl, module: &[String]) -> Option<Impl> {
    let (_, path, _) = item.trait_.as_ref()?;
    let segment = path.segments.last()?;
    let self_name = type_name(&item.self_ty)?;

    let mut args = Vec::new();

    if let syn::PathArguments::AngleBracketed(angle) = &segment.arguments {
        for argument in &angle.args {
            if let syn::GenericArgument::Type(ty) = argument {
                args.extend(types::references(ty));
            }
        }
    }

    let trait_qualifier: Vec<String> = path
        .segments
        .iter()
        .take(path.segments.len() - 1)
        .map(|segment| segment.ident.to_string())
        .collect();

    Some(Impl {
        module: module.to_vec(),
        trait_name: segment.ident.to_string(),
        trait_qualifier,
        self_name,
        args,
    })
}

/// The name of a type that is a plain path, through references: `&mut Row` is `Row`.
fn type_name(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
        Type::Reference(reference) => type_name(&reference.elem),
        Type::Paren(paren) => type_name(&paren.elem),
        Type::Group(group) => type_name(&group.elem),
        _ => None,
    }
}

/// The paths a `use` declaration brings in, one `Use` each.
fn uses_of(item: &ItemUse) -> Vec<Use> {
    let mut found = Vec::new();
    flatten(&item.tree, &mut Vec::new(), &mut found);
    found
}

/// Walks a `use` tree, adding a `Use` for each name, rename and glob below `prefix`. `self` in a
/// group (`use ui::{self, Theme}`) names the folder itself and is left out: the folder's name is
/// not a type.
fn flatten(tree: &UseTree, prefix: &mut Vec<String>, found: &mut Vec<Use>) {
    match tree {
        UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            flatten(&path.tree, prefix, found);
            prefix.pop();
        }
        UseTree::Name(name) if name.ident != "self" => {
            let mut path = prefix.clone();
            path.push(name.ident.to_string());
            found.push(Use { path, alias: None, glob: false });
        }
        UseTree::Rename(rename) => {
            let mut path = prefix.clone();
            path.push(rename.ident.to_string());
            found.push(Use { path, alias: Some(rename.rename.to_string()), glob: false });
        }
        UseTree::Glob(_) => found.push(Use { path: prefix.clone(), alias: None, glob: true }),
        UseTree::Group(group) => {
            group.items.iter().for_each(|item| flatten(item, prefix, found));
        }
        UseTree::Name(_) => {}
    }
}

/// The longest a summary is shown; a longer one ends in `…`.
const MAX_SUMMARY_WIDTH: usize = 200;

/// The first sentence of the first paragraph of the crate docs in `source`, on one line.
pub(crate) fn summary_of(source: &str) -> Result<String, syn::Error> {
    let file = syn::parse_file(source)?;
    let mut paragraph: Vec<String> = Vec::new();

    for attr in file.attrs.iter().filter(|attr| attr.path().is_ident("doc")) {
        let syn::Meta::NameValue(pair) = &attr.meta else { continue };
        let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(line), .. }) = &pair.value else {
            continue;
        };

        let line = line.value();
        let line = line.trim();

        if line.is_empty() && !paragraph.is_empty() {
            break;
        }

        if !line.is_empty() {
            paragraph.push(line.to_string());
        }
    }

    let text = paragraph.join(" ");
    let sentence = match text.find(". ") {
        Some(end) => &text[..=end],
        None => &text,
    };

    if sentence.chars().count() <= MAX_SUMMARY_WIDTH {
        return Ok(sentence.to_string());
    }

    let mut short: String = sentence.chars().take(MAX_SUMMARY_WIDTH - 1).collect();
    short.push('…');
    Ok(short)
}
