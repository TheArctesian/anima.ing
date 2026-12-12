//! The shape of a tree of threads (THR-066): each thread has at most one parent; a self-link, a
//! link to a thread that is not known and each link of a cycle are dropped, so that the thread
//! is a root.

use std::collections::{BTreeMap, BTreeSet};

use uuid::Uuid;

/// The parent links of the threads that one runner knows, with each bad link dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Forest {
    parents: BTreeMap<Uuid, Uuid>,
    known: BTreeSet<Uuid>,
}

impl Forest {
    /// The forest of `links`: each thread with the parent that its row names.
    #[must_use]
    pub fn of(links: impl IntoIterator<Item = (Uuid, Option<Uuid>)>) -> Self {
        let links: Vec<(Uuid, Option<Uuid>)> = links.into_iter().collect();
        let known: BTreeSet<Uuid> = links.iter().map(|(id, _)| *id).collect();
        let mut parents: BTreeMap<Uuid, Uuid> = links
            .into_iter()
            .filter_map(|(id, parent)| Some((id, parent?)))
            .filter(|(id, parent)| id != parent && known.contains(parent))
            .collect();
        drop_cycles(&mut parents);
        Self { parents, known }
    }

    /// The parent of `id`, when it has one that is known.
    #[must_use]
    pub fn parent(&self, id: Uuid) -> Option<Uuid> {
        self.parents.get(&id).copied()
    }

    /// The path from the root to `id`, the root first and `id` last.
    #[must_use]
    pub fn path(&self, id: Uuid) -> Vec<Uuid> {
        let mut path = vec![id];
        let mut at = id;
        while let Some(parent) = self.parent(at) {
            path.push(parent);
            at = parent;
        }
        path.reverse();
        path
    }

    /// The root of the tree of `id`; `id` itself for a root or a thread that is not known.
    #[must_use]
    pub fn root(&self, id: Uuid) -> Uuid {
        self.path(id)[0]
    }

    /// How many parents are above `id`: 0 for a root.
    #[must_use]
    pub fn depth(&self, id: Uuid) -> usize {
        self.path(id).len() - 1
    }

    /// The children of `id`, in the order of their IDs (a v7 ID is the order of the start).
    #[must_use]
    pub fn children(&self, id: Uuid) -> Vec<Uuid> {
        self.parents
            .iter()
            .filter(|(_, parent)| **parent == id)
            .map(|(child, _)| *child)
            .collect()
    }

    /// Whether `id` is below `ancestor`: a child, a grandchild and so on, never `ancestor`.
    #[must_use]
    pub fn below(&self, ancestor: Uuid, id: Uuid) -> bool {
        id != ancestor && self.path(id).contains(&ancestor)
    }

    /// Whether `a` and `b` are known threads of one tree.
    #[must_use]
    pub fn same_tree(&self, a: Uuid, b: Uuid) -> bool {
        self.known.contains(&a) && self.known.contains(&b) && self.root(a) == self.root(b)
    }

    /// Each known thread of the tree whose root is `root`, `root` first.
    #[must_use]
    pub fn members(&self, root: Uuid) -> Vec<Uuid> {
        let mut members = vec![root];
        let mut at = 0;
        while let Some(id) = members.get(at).copied() {
            members.extend(self.children(id));
            at += 1;
        }
        members
    }
}

/// Drops each link of each cycle: the walk up from a thread that comes back to a thread of the
/// same walk found a cycle from that thread on.
fn drop_cycles(parents: &mut BTreeMap<Uuid, Uuid>) {
    let mut checked = BTreeSet::new();
    let starts: Vec<Uuid> = parents.keys().copied().collect();
    for start in starts {
        let mut walk = Vec::new();
        let mut at = Some(start);
        while let Some(id) = at.filter(|id| !checked.contains(id) && !walk.contains(id)) {
            walk.push(id);
            at = parents.get(&id).copied();
        }
        if let Some(repeated) = at.filter(|id| walk.contains(id)) {
            let from = walk.iter().position(|id| *id == repeated).unwrap_or(0);
            for id in &walk[from..] {
                parents.remove(id);
            }
        }
        checked.extend(walk);
    }
}

#[cfg(test)]
mod tests {
    use super::Forest;
    use uuid::Uuid;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn thr_066_a_grandchild_has_its_path_root_and_depth() {
        let forest = Forest::of([(id(1), None), (id(2), Some(id(1))), (id(3), Some(id(2)))]);
        assert_eq!(forest.path(id(3)), [id(1), id(2), id(3)]);
        assert_eq!(forest.root(id(3)), id(1));
        assert_eq!(forest.depth(id(3)), 2);
        assert_eq!(forest.children(id(1)), [id(2)]);
        assert!(forest.below(id(1), id(3)));
        assert!(!forest.below(id(3), id(1)));
        assert!(!forest.below(id(1), id(1)));
        assert_eq!(forest.members(id(1)), [id(1), id(2), id(3)]);
    }

    #[test]
    fn thr_066_a_self_link_a_cycle_and_a_missing_parent_make_roots() {
        let forest = Forest::of([
            (id(1), Some(id(1))),
            (id(2), Some(id(3))),
            (id(3), Some(id(2))),
            (id(4), Some(id(9))),
            (id(5), Some(id(3))),
        ]);
        for root in [1, 2, 3, 4] {
            assert_eq!(forest.parent(id(root)), None, "{root}");
        }
        // The child of a thread of the cycle keeps its link: only the cycle was bad.
        assert_eq!(forest.parent(id(5)), Some(id(3)));
    }

    #[test]
    fn thr_069_two_trees_are_apart_and_an_unknown_thread_is_in_none() {
        let forest = Forest::of([(id(1), None), (id(2), Some(id(1))), (id(7), None)]);
        assert!(forest.same_tree(id(1), id(2)));
        assert!(!forest.same_tree(id(2), id(7)));
        assert!(!forest.same_tree(id(2), id(99)));
    }

    #[test]
    fn th80_two_siblings_with_one_title_stay_two_children() {
        let forest = Forest::of([(id(1), None), (id(2), Some(id(1))), (id(3), Some(id(1)))]);
        assert_eq!(forest.children(id(1)), [id(2), id(3)]);
    }
}
