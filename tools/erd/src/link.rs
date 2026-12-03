//! Turning the type names found in fields into arrows between the crate's types.

use crate::model::{Cardinality, Crate};
use std::collections::{BTreeMap, HashMap};

/// An arrow from one member of a type to the type it holds.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Edge {
    /// Index of the type the member belongs to.
    pub(crate) from: usize,

    /// Index of the member within it.
    pub(crate) member: usize,

    /// Index of the type it holds.
    pub(crate) to: usize,

    pub(crate) cardinality: Cardinality,
}

/// The arrows of a crate, and what could not be decided.
#[derive(Debug, Default)]
pub(crate) struct Links {
    pub(crate) edges: Vec<Edge>,

    /// Names that two types of the crate share and the module could not tell apart.
    pub(crate) warnings: Vec<String>,
}

/// Links every member to the types of the crate its type names. Only the types of this crate are
/// linked; `Vec`, `String` and other crates' types are not drawn. When two types share a name,
/// the one in the closest module wins; if several are equally close, the arrow goes to all of
/// them and a warning says so.
pub(crate) fn link(krate: &Crate) -> Links {
    let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();

    for (index, node) in krate.nodes.iter().enumerate() {
        by_name.entry(node.name.as_str()).or_default().push(index);
    }

    let mut arrows: BTreeMap<(usize, usize, usize), Cardinality> = BTreeMap::new();
    let mut warnings = Vec::new();

    for (from, node) in krate.nodes.iter().enumerate() {
        for (member_index, member) in node.members.iter().enumerate() {
            for reference in &member.references {
                let Some(candidates) = by_name.get(reference.name.as_str()) else {
                    continue;
                };

                let targets = closest(krate, &node.module, candidates);

                if targets.len() > 1 {
                    warnings.push(format!(
                        "`{}.{}` names `{}`, which {} types share; linked to all of them",
                        node.name,
                        member.name,
                        reference.name,
                        targets.len()
                    ));
                }

                for to in targets {
                    let widest =
                        arrows.entry((from, member_index, to)).or_insert(reference.cardinality);
                    *widest = (*widest).max(reference.cardinality);
                }
            }
        }
    }

    let edges = arrows
        .into_iter()
        .map(|((from, member, to), cardinality)| Edge { from, member, to, cardinality })
        .collect();

    Links { edges, warnings }
}

/// The candidates whose module shares the most leading modules with `module`.
fn closest(krate: &Crate, module: &[String], candidates: &[usize]) -> Vec<usize> {
    let shared = |index: usize| {
        krate.nodes[index].module.iter().zip(module).take_while(|(a, b)| a == b).count()
    };

    let best = candidates.iter().map(|&index| shared(index)).max().unwrap_or(0);
    candidates.iter().copied().filter(|&index| shared(index) == best).collect()
}
