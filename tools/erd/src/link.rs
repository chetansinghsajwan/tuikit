//! Turning names into arrows: what a field holds, what a type implements, what a trait extends,
//! and what converts into what. A name is looked up in the crate first; failing that, in the
//! workspace libraries the crate depends on and imports it from, and drawn as a stub.

use crate::model::{Cardinality, Crate, Kind};
use std::collections::{BTreeMap, HashMap};

/// One end of an arrow: a box of the crate, or the stub of a type of another crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum End {
    /// Index into the crate's `nodes`.
    Node(usize),

    /// Index into `Links::foreign`.
    Foreign(usize),
}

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
    pub(crate) from: End,

    pub(crate) to: End,

    pub(crate) kind: EdgeKind,
}

/// A type of another crate that a diagram draws as a small dashed box, so an arrow can end there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Foreign {
    /// Index of the crate it belongs to, and of the box within that crate.
    pub(crate) crate_index: usize,

    pub(crate) node_index: usize,

    /// The crate's drawn name (`ui`), where the diagram of that crate is.
    pub(crate) crate_name: String,

    pub(crate) name: String,
}

/// The arrows of a crate, the stubs they end at, and what could not be decided.
#[derive(Debug, Default)]
pub(crate) struct Links {
    pub(crate) edges: Vec<Edge>,

    pub(crate) foreign: Vec<Foreign>,

    /// Names that two boxes share and the crate's modules and imports could not tell apart.
    pub(crate) warnings: Vec<String>,
}

impl Links {
    /// The stub of box `node_index` of crate `crate_index`, added on first use.
    fn stub(&mut self, crates: &[Crate], crate_index: usize, node_index: usize) -> usize {
        let known = self
            .foreign
            .iter()
            .position(|f| f.crate_index == crate_index && f.node_index == node_index);

        known.unwrap_or_else(|| {
            self.foreign.push(Foreign {
                crate_index,
                node_index,
                crate_name: crates[crate_index].name.clone(),
                name: crates[crate_index].nodes[node_index].name.clone(),
            });
            self.foreign.len() - 1
        })
    }
}

/// The sort key of an arrow, so a repeated one (a field named twice, two `impl` blocks) is drawn
/// once.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Holds(usize),
    Implements,
    Converts,
}

/// The arrows of every crate. Within a crate, a name goes to the box of that name in the closest
/// module; across crates, only to a library the crate depends on and imports the name from (by
/// `use`, a glob or a path), so two crates' `Kind`s are not mixed up. If several boxes are equally
/// good the arrow goes to all of them and a warning says so. A trait implemented in another crate
/// is also drawn in the diagram of the trait's own crate, as a stub of the implementor.
pub(crate) fn link_all(crates: &[Crate]) -> Vec<Links> {
    let mut all: Vec<Links> = (0..crates.len()).map(|index| link_one(index, crates)).collect();

    // An `impl` of a trait of another crate also shows at the trait: `(trait crate, trait box,
    // implementing crate, implementing box)`.
    let mut implementors = Vec::new();

    for (index, links) in all.iter().enumerate() {
        for edge in &links.edges {
            if let (EdgeKind::Implements, End::Node(from), End::Foreign(to)) =
                (&edge.kind, edge.from, edge.to)
            {
                let target = &links.foreign[to];
                implementors.push((target.crate_index, target.node_index, index, from));
            }
        }
    }

    for (crate_index, trait_index, from_crate, from_node) in implementors {
        let stub = all[crate_index].stub(crates, from_crate, from_node);
        let edge = Edge {
            from: End::Foreign(stub),
            to: End::Node(trait_index),
            kind: EdgeKind::Implements,
        };

        if !all[crate_index].edges.contains(&edge) {
            all[crate_index].edges.push(edge);
        }
    }

    all
}

/// The arrows that start in crate `index`.
fn link_one(index: usize, crates: &[Crate]) -> Links {
    let resolver = Resolver::new(index, crates);
    let krate = &crates[index];
    let mut links = Links::default();
    let mut arrows: BTreeMap<(End, End, Key), Cardinality> = BTreeMap::new();

    let is_trait = |kind: Kind| kind == Kind::Trait;
    let is_type = |kind: Kind| kind != Kind::Trait;
    let any = |_: Kind| true;

    // What a field or a variant holds, and the supertraits of a trait.
    for (from, node) in krate.nodes.iter().enumerate() {
        for (member_index, member) in node.members.iter().enumerate() {
            for reference in &member.references {
                let ends = resolver.ends(
                    &mut links,
                    &node.module,
                    &reference.name,
                    &reference.qualifier,
                    any,
                );
                warn_if_shared(
                    &mut links,
                    &ends,
                    &format!("{}.{}", node.name, member.name),
                    &reference.name,
                );

                for to in ends {
                    let widest = arrows
                        .entry((End::Node(from), to, Key::Holds(member_index)))
                        .or_insert(reference.cardinality);
                    *widest = (*widest).max(reference.cardinality);
                }
            }
        }

        for bound in &node.bounds {
            let ends = resolver.ends(&mut links, &node.module, bound, &[], is_trait);
            warn_if_shared(&mut links, &ends, &node.name, bound);

            for to in ends {
                arrows.entry((End::Node(from), to, Key::Implements)).or_insert(Cardinality::One);
            }
        }
    }

    // What the `impl Trait for Type` blocks say. The type is always the crate's own.
    for block in &krate.impls {
        let types: Vec<End> = resolver
            .local(&block.module, &block.self_name, is_type)
            .into_iter()
            .map(End::Node)
            .collect();
        let traits = resolver.ends(
            &mut links,
            &block.module,
            &block.trait_name,
            &block.trait_qualifier,
            is_trait,
        );

        warn_if_shared(&mut links, &types, &block.trait_name, &block.self_name);
        warn_if_shared(&mut links, &traits, &block.self_name, &block.trait_name);

        for &from in &types {
            for &to in &traits {
                arrows.entry((from, to, Key::Implements)).or_insert(Cardinality::One);
            }
        }

        // `impl From<Source> for Target`: the source converts into the target.
        if block.trait_name == "From" {
            for source in &block.args {
                let sources = resolver.ends(
                    &mut links,
                    &block.module,
                    &source.name,
                    &source.qualifier,
                    is_type,
                );

                for from in sources {
                    for &to in &types {
                        arrows.entry((from, to, Key::Converts)).or_insert(Cardinality::One);
                    }
                }
            }
        }
    }

    links.edges = arrows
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

    links
}

/// Adds a warning when `name` could be any of several boxes, since the arrow then goes to all.
fn warn_if_shared(links: &mut Links, ends: &[End], at: &str, name: &str) {
    if ends.len() > 1 {
        links.warnings.push(format!(
            "`{at}` names `{name}`, which {} boxes share; linked to all of them",
            ends.len()
        ));
    }
}

/// Looks names up for one crate: among its own boxes, then among the libraries it imports from.
struct Resolver<'a> {
    crates: &'a [Crate],

    /// The crate the names are looked up for.
    index: usize,

    /// Its own boxes by name.
    by_name: HashMap<&'a str, Vec<usize>>,
}

impl<'a> Resolver<'a> {
    fn new(index: usize, crates: &'a [Crate]) -> Self {
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();

        for (position, node) in crates[index].nodes.iter().enumerate() {
            // The functions of a module are a box, not a type anything can name.
            if node.kind != Kind::Functions {
                by_name.entry(node.name.as_str()).or_default().push(position);
            }
        }

        Resolver { crates, index, by_name }
    }

    fn krate(&self) -> &'a Crate {
        &self.crates[self.index]
    }

    /// The boxes called `name` that `accept` takes, in the crate itself: when there are several,
    /// the ones whose module shares the most leading modules with `module`.
    fn local(&self, module: &[String], name: &str, accept: impl Fn(Kind) -> bool) -> Vec<usize> {
        let nodes = &self.krate().nodes;
        let candidates: Vec<usize> = self
            .by_name
            .get(name)
            .into_iter()
            .flatten()
            .copied()
            .filter(|&position| accept(nodes[position].kind))
            .collect();

        let shared = |position: usize| {
            nodes[position].module.iter().zip(module).take_while(|(a, b)| a == b).count()
        };

        let best = candidates.iter().map(|&position| shared(position)).max().unwrap_or(0);
        candidates.into_iter().filter(|&position| shared(position) == best).collect()
    }

    /// The ends `name` stands for: the crate's own boxes, unless the name was written through a
    /// path to another crate (`ui::Theme`), else the stubs of the types it was imported as.
    fn ends(
        &self,
        links: &mut Links,
        module: &[String],
        name: &str,
        qualifier: &[String],
        accept: impl Fn(Kind) -> bool,
    ) -> Vec<End> {
        let through_other_crate = qualifier.first().is_some_and(|q| self.is_other_crate(q));

        if !through_other_crate {
            let own = self.local(module, name, &accept);

            if !own.is_empty() {
                return own.into_iter().map(End::Node).collect();
            }
        }

        self.foreign(name, qualifier, accept)
            .into_iter()
            .map(|(crate_index, node_index)| {
                End::Foreign(links.stub(self.crates, crate_index, node_index))
            })
            .collect()
    }

    /// The index of the dependency whose `lib_name` is `lib`.
    fn dependency(&self, lib: &str) -> Option<usize> {
        let depends = self.krate().dependencies.iter().any(|dependency| dependency == lib);

        depends
            .then(|| self.crates.iter().position(|other| other.lib_name == lib))
            .flatten()
            .filter(|&other| other != self.index)
    }

    /// Whether `qualifier` is a dependency's name or a module of one imported by `use`.
    fn is_other_crate(&self, qualifier: &str) -> bool {
        self.dependency(qualifier).is_some()
            || self.krate().uses.iter().any(|item| {
                !item.glob
                    && item.binding() == Some(qualifier)
                    && item.path.first().and_then(|root| self.dependency(root)).is_some()
            })
    }

    /// The boxes of the dependencies that `name` can be, as `(crate, box)` indexes. A name counts
    /// when it is written through the dependency (`ui::Theme`, or `graph::Grid` after
    /// `use ui::components::graph`), imported by name or rename (`use ui::Theme`), or the
    /// dependency's folder is imported whole (`use ui::*`). The folder in a `use` narrows the
    /// match to boxes in it; if none is there (a re-export), all boxes of the name stay.
    fn foreign(
        &self,
        name: &str,
        qualifier: &[String],
        accept: impl Fn(Kind) -> bool,
    ) -> Vec<(usize, usize)> {
        // `(crate, name in that crate, folder the `use` named)`.
        let mut sought: Vec<(usize, String, Vec<String>)> = Vec::new();

        for item in &self.krate().uses {
            let Some(other) = item.path.first().and_then(|root| self.dependency(root)) else {
                continue;
            };

            match qualifier.first() {
                Some(q) if !item.glob && item.binding() == Some(q.as_str()) => {
                    let folder = [&item.path[1..], &qualifier[1..]].concat();
                    sought.push((other, name.to_string(), folder));
                }
                None if item.glob => {
                    sought.push((other, name.to_string(), item.path[1..].to_vec()));
                }
                None if item.binding() == Some(name) && item.path.len() > 1 => {
                    let original = item.path[item.path.len() - 1].clone();
                    sought.push((other, original, item.path[1..item.path.len() - 1].to_vec()));
                }
                _ => {}
            }
        }

        if let Some(other) = qualifier.first().and_then(|q| self.dependency(q)) {
            sought.push((other, name.to_string(), qualifier[1..].to_vec()));
        }

        let mut found: Vec<(usize, usize)> = Vec::new();

        for (other, wanted, folder) in sought {
            let nodes = &self.crates[other].nodes;
            let named: Vec<usize> = (0..nodes.len())
                .filter(|&position| {
                    nodes[position].kind != Kind::Functions
                        && nodes[position].name == wanted
                        && accept(nodes[position].kind)
                })
                .collect();

            let inside: Vec<usize> = named
                .iter()
                .copied()
                .filter(|&position| nodes[position].module.starts_with(&folder))
                .collect();

            let chosen = if inside.is_empty() { named } else { inside };
            found.extend(chosen.into_iter().map(|position| (other, position)));
        }

        found.sort_unstable();
        found.dedup();
        found
    }
}
