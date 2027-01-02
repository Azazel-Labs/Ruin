use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;

use super::{Pages, Request};

/// A chunk of a specific directory, category or branch. Preserve the token through
/// the asynchronous operation, even if the same directory is reopened meanwhile.
#[derive(Debug, Clone)]
pub struct ChildRequest<K> {
    parent: K,
    request: Request,
}

impl<K> ChildRequest<K> {
    /// Key of the parent whose children are being read.
    pub fn parent(&self) -> &K {
        &self.parent
    }

    /// Requested indices within the parent. Before its size is known, stop at the end.
    pub fn range(&self) -> Range<usize> {
        self.request.range()
    }
}

#[derive(Debug)]
struct Branch<T> {
    known: bool,
    rows: Pages<T>,
}

/// Page children independently as folders expand. No child rows are allocated for
/// unopened folders. Collapse every open descendant when removing an entire subtree,
/// or use [`retain`](Self::retain) with the remaining open keys.
///
/// ```
/// use ruin::pages::Children;
/// let mut folders = Children::new(64);
/// let load = folders.request("photos", 0..20).pop().unwrap();
/// assert_eq!(folders.count(&"photos"), None);
/// folders.finish(load, Ok((2, vec!["cat.jpg", "map.png"])));
/// assert_eq!(folders.count(&"photos"), Some(2));
/// assert_eq!(folders.get(&"photos", 1), Some(&"map.png"));
/// ```
#[derive(Debug)]
pub struct Children<K, T> {
    size: usize,
    branches: HashMap<K, Branch<T>>,
}

impl<K: Eq + Hash + Clone, T> Children<K, T> {
    /// Share a chunk size across any number of independently paged parents.
    pub fn new(page_size: usize) -> Self {
        Self {
            size: page_size.max(1),
            branches: HashMap::new(),
        }
    }

    /// Current child count, unknown until the first successful reply.
    pub fn count(&self, parent: &K) -> Option<usize> {
        let branch = self.branches.get(parent)?;
        branch.known.then_some(branch.rows.len())
    }

    /// Read a child by its local position, if the requested chunk is ready.
    pub fn get(&self, parent: &K, index: usize) -> Option<&T> {
        self.branches.get(parent)?.rows.get(index)
    }

    /// An error loading a chunk. While discovering the count, check index zero.
    pub fn error(&self, parent: &K, index: usize) -> Option<&str> {
        self.branches.get(parent)?.rows.error(index)
    }

    /// Retry the failed chunk containing this child without refetching siblings.
    #[must_use = "send the request to the data source"]
    pub fn retry(&mut self, parent: &K, index: usize) -> Option<ChildRequest<K>> {
        let request = self.branches.get_mut(parent)?.rows.retry(index)?;
        Some(ChildRequest {
            parent: parent.clone(),
            request,
        })
    }

    /// Drop a collapsed branch, invalidating any pending replies, including an
    /// initial count query. Requesting the same key again starts a new load.
    pub fn collapse(&mut self, parent: &K) {
        self.branches.remove(parent);
    }

    /// Release entire branches, including pending requests, in a single pass.
    pub fn retain(&mut self, mut keep: impl FnMut(&K) -> bool) {
        self.branches.retain(|key, _| keep(key));
    }

    /// Open a branch or change its visible child range. First fetch the leading
    /// chunk and its count. Request again after that reply to fill a larger window.
    /// An empty range releases the pages and keeps an already known count.
    #[must_use = "send the requests to the data source"]
    pub fn request(&mut self, parent: K, rows: Range<usize>) -> Vec<ChildRequest<K>> {
        if rows.is_empty() && !self.branches.contains_key(&parent) {
            return Vec::new();
        }
        let branch = self.branches.entry(parent.clone()).or_insert_with(|| Branch {
            known: false,
            rows: Pages::new(self.size, self.size),
        });
        let range = if !branch.known && !rows.is_empty() { 0..1 } else { rows };
        branch
            .rows
            .request(range)
            .into_iter()
            .map(|request| ChildRequest {
                parent: parent.clone(),
                request,
            })
            .collect()
    }

    /// Complete a fetch with the full count and the requested chunk. A changed count
    /// fails the page so the host can explicitly collapse and reopen the parent.
    /// Stale or duplicate replies return false and cannot change even the count.
    pub fn finish(&mut self, job: ChildRequest<K>, result: Result<(usize, Vec<T>), String>) -> bool {
        let Some(branch) = self.branches.get_mut(&job.parent) else {
            return false;
        };
        let mut request = job.request;
        let mut discovered = None;
        let chunk = result.and_then(|(count, values)| {
            if branch.known && count != branch.rows.len() {
                return Err("Child count changed. Refresh the branch.".into());
            }
            if !branch.known {
                request.range.end = request.range.end.min(count);
                if values.len() == request.range.len() {
                    discovered = Some(count);
                }
            }
            Ok(values)
        });
        if !branch.rows.finish(request, chunk) {
            return false;
        }
        if let Some(count) = discovered {
            branch.known = true;
            branch.rows.len = count;
        }
        true
    }

    /// Fetch only chunks intersecting a window of grouped rows. The group sizes
    /// allow an immediate jump deep into a directory without a leading request.
    /// Use a separate cache per view. Clear it if the underlying sort order changes.
    #[must_use = "send the requests to the data source"]
    pub fn request_groups(&mut self, groups: &Groups<K>, window: Range<usize>) -> Vec<ChildRequest<K>> {
        self.branches.retain(|key, branch| {
            groups.index.get(key).is_some_and(|&i| {
                let items = &groups.items[i].1;
                branch.known
                    && branch.rows.len() == items.len()
                    && !window.is_empty()
                    && items.start < window.end
                    && items.end > window.start
            })
        });
        let mut requests = Vec::new();
        for group in groups.window(window) {
            if !group.items.is_empty() {
                self.branches.entry(group.key.clone()).or_insert_with(|| Branch {
                    known: true,
                    rows: Pages::new(group.count, self.size),
                });
                requests.extend(self.request(group.key.clone(), group.items));
            }
        }
        requests
    }
}

/// A list with a header before each group, including empty groups. Memory depends
/// on the number of groups, not the number of files. Use a stable key for each
/// group so two folders can display the same label.
#[derive(Debug)]
pub struct Groups<K> {
    items: Vec<(K, Range<usize>)>,
    index: HashMap<K, usize>,
    len: usize,
}

/// Part of a group on screen. Draw the heading if visible, followed by these
/// local indices. A sticky heading can also use the first slice's key.
#[derive(Debug, PartialEq, Eq)]
pub struct GroupSlice<'a, K> {
    pub key: &'a K,
    pub header: bool,
    pub items: Range<usize>,
    pub count: usize,
}

/// Why an ordered set of groups cannot be indexed.
#[derive(Debug, PartialEq, Eq)]
pub enum GroupError<K> {
    Duplicate(K),
    TooManyRows,
}

impl<K: Clone + Eq + Hash> Groups<K> {
    /// Index one header and the given number of items per group, in display order.
    pub fn new(groups: impl IntoIterator<Item = (K, usize)>) -> Result<Self, GroupError<K>> {
        let mut items = Vec::new();
        let mut index = HashMap::new();
        let mut len = 0usize;
        for (key, count) in groups {
            if index.insert(key.clone(), items.len()).is_some() {
                return Err(GroupError::Duplicate(key));
            }
            let start = len.checked_add(1).ok_or(GroupError::TooManyRows)?;
            len = start.checked_add(count).ok_or(GroupError::TooManyRows)?;
            items.push((key, start..len));
        }
        Ok(Self { items, index, len })
    }

    /// Row count including group headings.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True for a collection without groups.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Jump to a group's heading.
    pub fn header(&self, key: &K) -> Option<usize> {
        Some(self.items[*self.index.get(key)?].1.start - 1)
    }

    /// Seek in logarithmic time, then visit just the intersecting groups.
    pub fn window(&self, rows: Range<usize>) -> impl Iterator<Item = GroupSlice<'_, K>> {
        let empty = rows.is_empty();
        let first = self.items.partition_point(|(_, items)| items.end <= rows.start);
        self.items[first..]
            .iter()
            .take_while(move |(_, items)| !empty && items.start <= rows.end)
            .map(move |(key, items)| GroupSlice {
                key,
                header: rows.start < items.start,
                items: rows.start.saturating_sub(items.start)..rows.end.min(items.end) - items.start,
                count: items.len(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn async_exploration_cannot_restore_collapsed_folders_or_change_a_new_count() {
        let mut view = Children::new(8);
        let first = view.request(4, 0..3).pop().unwrap();
        let keep = view.request(5, 0..8).pop().unwrap();
        let (tx, rx) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            tx.send((keep, (0, Vec::<&str>::new()))).unwrap();
            tx.send((first, (2, vec!["old", "stale"]))).unwrap();
        });
        view.collapse(&4);
        let fresh = view.request(4, 0..3).pop().unwrap();
        let (job, data) = rx.recv().unwrap();
        assert!(view.finish(job, Ok(data)));
        assert_eq!(view.count(&5), Some(0));
        assert!(view.request(5, 0..8).is_empty());
        let (job, data) = rx.recv().unwrap();
        assert!(!view.finish(job, Ok(data)));
        assert_eq!(view.count(&4), None);
        assert!(view.finish(fresh, Ok((1, vec!["new"]))));
        assert_eq!(view.count(&4), Some(1));
        assert_eq!(view.get(&4, 0), Some(&"new"));
        view.retain(|key| *key == 5);
        assert_eq!(view.count(&4), None);
        worker.join().unwrap();
    }

    #[test]
    fn a_directory_can_grow_or_fail_mid_scroll() {
        let mut data = Children::<_, usize>::new(16);
        let first = data.request("photos", 0..6).pop().unwrap();
        assert!(data.finish(first, Ok((1_000_000, vec![1]))));
        assert_eq!(data.count(&"photos"), None);
        assert!(data.error(&"photos", 0).is_some());
        let retry = data.retry(&"photos", 0).unwrap();
        assert!(data.finish(retry, Ok((1_000_000, (0..16).collect()))));
        let mut loads = data.request("photos", 987_646..987_657);
        assert_eq!(loads.len(), 2);
        assert!(data.get(&"photos", 0).is_none());
        let end = loads.pop().unwrap();
        let values = end.range().collect();
        assert!(data.finish(end, Ok((1_000_000, values))));
        assert_eq!(data.get(&"photos", 987_656), Some(&987_656));
        let start = loads.pop().unwrap();
        assert!(data.finish(start, Ok((1_000_001, vec![0; 16]))));
        assert!(data.error(&"photos", 987_646).unwrap().contains("count changed"));
        data.collapse(&"photos");
        assert_eq!(data.count(&"photos"), None);
    }

    #[test]
    fn grouped_files_seek_directly_to_a_boundary_and_keep_identical_names_distinct() {
        let groups = Groups::new([("Recent", 10_000_000), ("Today", 0), ("Other", 2)]).unwrap();
        assert_eq!(groups.len(), 10_000_005);
        let boundary = groups.header(&"Today").unwrap();
        let range = boundary - 2..boundary + 3;
        let rows: Vec<_> = groups
            .window(range.clone())
            .map(|g| (*g.key, g.header, g.items))
            .collect();
        assert_eq!(
            rows,
            [
                ("Recent", false, 9_999_998..10_000_000),
                ("Today", true, 0..0),
                ("Other", true, 0..1)
            ]
        );
        let mut files = Children::new(32);
        let old = files.request_groups(&groups, 1..10).pop().unwrap();
        let loads = files.request_groups(&groups, range.clone());
        assert_eq!(loads.len(), 2);
        assert_eq!(loads[0].range(), 9_999_968..10_000_000);
        assert_eq!(loads[1].range(), 0..2);
        for request in loads.into_iter().rev() {
            let total = if *request.parent() == "Other" { 2 } else { 10_000_000 };
            let items = request.range().map(|i| ((*request.parent(), i), "README.md")).collect();
            assert!(files.finish(request, Ok((total, items))));
        }
        assert!(!files.finish(old, Err("stale".into())));
        let a = files.get(&"Other", 0).unwrap();
        let b = files.get(&"Recent", 9_999_999).unwrap();
        assert_eq!(a.1, b.1);
        assert_ne!(a.0, b.0);
        assert!(files.request_groups(&groups, range).is_empty());
        assert!(files.request_groups(&groups, boundary..boundary + 1).is_empty());
        assert!(files.branches.is_empty());
    }

    #[test]
    fn every_window_matches_a_flat_reference_including_empty_groups() {
        let counts = [0usize, 8, 4, 0, 3, 0];
        let groups = Groups::new(counts.into_iter().enumerate()).unwrap();
        let mut reference = Vec::new();
        for (key, n) in counts.into_iter().enumerate() {
            reference.push((key, None));
            reference.extend((0..n).map(|i| (key, Some(i))));
        }
        for start in 0..=reference.len() + 2 {
            for end in 0..=reference.len() + 2 {
                let mut got = Vec::new();
                for g in groups.window(start..end) {
                    if g.header {
                        got.push((*g.key, None));
                    }
                    got.extend(g.items.map(|i| (*g.key, Some(i))));
                }
                let expected: Vec<_> = reference
                    .iter()
                    .skip(start)
                    .take(end.saturating_sub(start))
                    .copied()
                    .collect();
                assert_eq!(got, expected, "{start}..{end}");
            }
        }
        assert!(matches!(Groups::new([(1, 0), (1, 1)]), Err(GroupError::Duplicate(1))));
        assert!(matches!(Groups::new([(1, usize::MAX)]), Err(GroupError::TooManyRows)));
    }
    #[test]
    fn only_the_visible_open_tip_of_a_deep_tree_requests_children() {
        use crate::collections::Tree;

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        enum Node {
            Folder(usize),
            Loading,
            File(usize),
        }
        use Node::{File, Folder, Loading};

        const TIP: usize = 100_000;
        let mut tree = Tree::default();
        let mut children = Children::new(32);
        let mut jobs = Vec::new();
        for i in 0..=TIP {
            tree.toggle(Folder(i));
        }

        // Parent IDs can be generated on demand, with no nested node allocations.
        // Only the last folder needs I/O. Its first page holds thousands fewer
        // entries than the directory itself.
        let draw =
            |tree: &Tree<Node>, data: &mut Children<usize, usize>, jobs: &mut Vec<ChildRequest<usize>>, range| {
                tree.window([Folder(0)], range, |key| match *key {
                    Folder(i) if i < TIP => vec![Folder(i + 1)],
                    Folder(i) => {
                        jobs.extend(data.request(i, 0..16));
                        if data.count(&i).is_none() {
                            vec![Loading]
                        } else {
                            (0..16).filter_map(|row| data.get(&i, row).copied().map(File)).collect()
                        }
                    }
                    _ => unreachable!(),
                })
                .unwrap()
            };
        let top = draw(&tree, &mut children, &mut jobs, 0..12);
        assert_eq!(top.len(), 12);
        assert!(jobs.is_empty());
        let end = TIP..TIP + 7;
        let waiting = draw(&tree, &mut children, &mut jobs, end.clone());
        assert_eq!(waiting[1].key, Loading);
        assert_eq!(waiting[1].depth, TIP + 1);
        let stale = jobs.pop().unwrap();
        tree.toggle(Folder(TIP));
        children.collapse(&TIP);
        assert_eq!(draw(&tree, &mut children, &mut jobs, end.clone()).len(), 1);
        assert!(jobs.is_empty());

        tree.toggle(Folder(TIP));
        draw(&tree, &mut children, &mut jobs, end.clone());
        assert!(!children.finish(stale, Ok((1, vec![77]))));
        let load = jobs.pop().unwrap();
        let worker = std::thread::spawn(move || {
            let data = load.range().map(|i| 1000 + i).collect();
            (load, data)
        });
        let (job, data) = worker.join().unwrap();
        assert!(children.finish(job, Ok((1_000_000, data))));
        let visible = draw(&tree, &mut children, &mut jobs, end);
        assert_eq!(visible.len(), 7);
        assert_eq!(visible[6].key, File(1005));
        assert!(jobs.is_empty());
    }
}
