//! Finding the types of a crate: reading its source files and collecting its structs and enums.

use crate::error::Error;
use crate::model::{Crate, Kind, Member, Node, Reference};
use crate::types;
use std::fs;
use std::path::{Path, PathBuf};
use syn::{Attribute, Fields, Item, ItemEnum, ItemStruct, Visibility};

/// The types of the library at `dir`, named `name`. Only the `pub` ones unless `include_private`
/// is set. Every `.rs` file under `src/` is read, so code behind a `cfg` for another platform is
/// drawn too; test code is not.
pub(crate) fn scan_crate(dir: &Path, name: &str, include_private: bool) -> Result<Crate, Error> {
    let src = dir.join("src");
    let mut nodes = Vec::new();

    for file in source_files(&src)? {
        let text = fs::read_to_string(&file).map_err(|source| Error::io(&file, source))?;
        let module = module_of(&src, &file);
        let found = nodes_in(&text, &module, include_private)
            .map_err(|source| Error::Parse { path: file.clone(), source })?;
        nodes.extend(found);
    }

    nodes.sort_by(|a, b| (&a.module, &a.name).cmp(&(&b.module, &b.name)));
    Ok(Crate { name: name.to_string(), nodes })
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

/// The structs and enums in `source`, with the ones in inline modules, as found in the module
/// `module`.
pub(crate) fn nodes_in(
    source: &str,
    module: &[String],
    include_private: bool,
) -> Result<Vec<Node>, syn::Error> {
    let file = syn::parse_file(source)?;
    let mut nodes = Vec::new();
    collect(&file.items, &mut module.to_vec(), include_private, &mut nodes);
    Ok(nodes)
}

/// Adds the structs and enums of `items` to `nodes`, going into inline modules.
fn collect(items: &[Item], module: &mut Vec<String>, include_private: bool, nodes: &mut Vec<Node>) {
    for item in items {
        match item {
            Item::Struct(item) if is_shown(&item.vis, &item.attrs, include_private) => {
                nodes.push(struct_node(item, module));
            }
            Item::Enum(item) if is_shown(&item.vis, &item.attrs, include_private) => {
                nodes.push(enum_node(item, module));
            }
            Item::Mod(item) if !is_test_only(&item.attrs) => {
                if let Some((_, inner)) = &item.content {
                    module.push(item.ident.to_string());
                    collect(inner, module, include_private, nodes);
                    module.pop();
                }
            }
            _ => {}
        }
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
                }
            })
            .collect(),
    };

    Node { name: item.ident.to_string(), kind: Kind::Struct, module: module.to_vec(), members }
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

            Member { name: variant.ident.to_string(), ty: types::clip(ty), references }
        })
        .collect();

    Node { name: item.ident.to_string(), kind: Kind::Enum, module: module.to_vec(), members }
}
