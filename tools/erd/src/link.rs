//! Turning names into arrows between the crate's boxes: what a field holds, what a type
//! implements, what a trait extends, and what converts into what.

use crate::model::{Cardinality, Crate, Kind};
use std::collections::{BTreeMap, HashMap};

/// What an arrow says.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EdgeKind {
    /// The member `member` of the box holds the target, this many times.
    Holds { member: usize, cardinality: Cardinality },

    /// The type implements the trait, or the trait extends a supertrait.
    Implements,

    /// The source converts into the target: `impl From<Source> for Target`.
    Converts,
}

/// An arrow from one box to another.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Edge {
    /// Index of the box the arrow starts at.
    pub(crate) from: usize,

    /// Index of the box it ends at.
    pub(crate) to: usize,

    pub(crate) kind: EdgeKind,
}

/// The arrows of a crate, and what could not be decided.
#[derive(Debug, Default)]
pub(crate) struct Links {
    pub(crate) edges: Vec<Edge>,

    /// Names that two boxes of the crate share and the module could not tell apart.
    pub(crate) warnings: Vec<String>,
}

/// The sort key of an arrow, so a repeated one (a field named twice, two `impl` blocks) is drawn
/// once.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Holds(usize),
    Implements,
    Converts,
}

/// The names of a crate's boxes and where to find them.
struct Names<'a> {
    krate: &'a Crate,

    by_name: HashMap<&'a str, Vec<usize>>,
}

impl<'a> Names<'a> {
    fn new(krate: &'a Crate) -> Self {
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();

        for (index, node) in krate.nodes.iter().enumerate() {
            by_name.entry(node.name.as_str()).or_default().push(index);
        }

        Names { krate, by_name }
    }

    /// The boxes called `name` that `accept` takes, the ones whose module shares the most leading
    /// modules with `module` when there are several.
    fn resolve(&self, module: &[String], name: &str, accept: impl Fn(Kind) -> bool) -> Vec<usize> {
        let candidates: Vec<usize> = self
            .by_name
            .get(name)
            .into_iter()
            .flatten()
            .copied()
            .filter(|&index| accept(self.krate.nodes[index].kind))
            .collect();

        let shared = |index: usize| {
            self.krate.nodes[index].module.iter().zip(module).take_while(|(a, b)| a == b).count()
        };

        let best = candidates.iter().map(|&index| shared(index)).max().unwrap_or(0);
        candidates.into_iter().filter(|&index| shared(index) == best).collect()
    }
}

/// Links the crate's boxes. Only boxes of this crate are linked; `Vec`, `String`, `Default` and
/// other crates' types are not drawn. When two boxes share a name, the one in the closest module
/// wins; if several are equally close, the arrow goes to all of them and a warning says so.
pub(crate) fn link(krate: &Crate) -> Links {
    let names = Names::new(krate);
    let mut arrows: BTreeMap<(usize, usize, Key), Cardinality> = BTreeMap::new();
    let mut warnings = Vec::new();

    let is_trait = |kind: Kind| kind == Kind::Trait;
    let is_type = |kind: Kind| kind != Kind::Trait;
    let any = |_: Kind| true;

    // What a field or a variant holds.
    for (from, node) in krate.nodes.iter().enumerate() {
        for (member_index, member) in node.members.iter().enumerate() {
            for reference in &member.references {
                let targets = names.resolve(&node.module, &reference.name, any);
                warn_if_shared(
                    &mut warnings,
                    &targets,
                    &format!("{}.{}", node.name, member.name),
                    &reference.name,
                );

                for to in targets {
                    let widest = arrows
                        .entry((from, to, Key::Holds(member_index)))
                        .or_insert(reference.cardinality);
                    *widest = (*widest).max(reference.cardinality);
                }
            }
        }

        // The supertraits of a trait.
        for bound in &node.bounds {
            let targets = names.resolve(&node.module, bound, is_trait);
            warn_if_shared(&mut warnings, &targets, &node.name, bound);

            for to in targets {
                arrows.entry((from, to, Key::Implements)).or_insert(Cardinality::One);
            }
        }
    }

    // What the `impl Trait for Type` blocks say.
    for block in &krate.impls {
        let types = names.resolve(&block.module, &block.self_name, is_type);
        let traits = names.resolve(&block.module, &block.trait_name, is_trait);

        warn_if_shared(&mut warnings, &types, &block.trait_name, &block.self_name);
        warn_if_shared(&mut warnings, &traits, &block.self_name, &block.trait_name);

        for &from in &types {
            for &to in &traits {
                arrows.entry((from, to, Key::Implements)).or_insert(Cardinality::One);
            }
        }

        // `impl From<Source> for Target`: the source converts into the target.
        if block.trait_name == "From" {
            for source in &block.args {
                for from in names.resolve(&block.module, &source.name, is_type) {
                    for &to in &types {
                        arrows.entry((from, to, Key::Converts)).or_insert(Cardinality::One);
                    }
                }
            }
        }
    }

    let edges = arrows
        .into_iter()
        .map(|((from, to, key), cardinality)| {
            let kind = match key {
                Key::Holds(member) => EdgeKind::Holds { member, cardinality },
                Key::Implements => EdgeKind::Implements,
                Key::Converts => EdgeKind::Converts,
            };

            Edge { from, to, kind }
        })
        .collect();

    Links { edges, warnings }
}

/// Adds a warning when `name` could be any of several boxes, since the arrow then goes to all.
fn warn_if_shared(warnings: &mut Vec<String>, targets: &[usize], at: &str, name: &str) {
    if targets.len() > 1 {
        warnings.push(format!(
            "`{at}` names `{name}`, which {} boxes share; linked to all of them",
            targets.len()
        ));
    }
}
