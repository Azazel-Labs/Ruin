//! Fetch a window into a large collection. The host chooses the data source and executor.
//!
//! Call [`Pages::request`] with the visible rows plus any margin to prefetch. Send each
//! [`Request`] to the worker alongside your query. On the UI thread, pass the token back
//! with the result and redraw if [`Pages::finish`] returns true. On a new query or ordering,
//! [`reset`](Pages::reset) even if the count stayed the same. Store selection and edits
//! separately by record key so neither depends on which pages are resident.
//!
//! ```
//! use ruin::pages::Pages;
//!
//! let mut rows = Pages::new(100_000, 64);
//! let mut requests = rows.request(52_341..52_351);
//! // A worker would read the records in this range from the database.
//! let request = requests.pop().unwrap();
//! let values = request.range().map(|i| format!("Record {i}")).collect();
//! assert!(rows.finish(request, Ok(values)));
//! assert_eq!(rows.get(52_341).unwrap(), "Record 52341");
//! ```

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

mod children;
pub use children::{ChildRequest, Children, GroupError, GroupSlice, Groups};

/// A particular fetch. Two requests for the same rows can belong to different sorts,
/// retries or even different collections. Only the original cache can accept a reply.
#[derive(Clone, Debug)]
pub struct Request {
    range: Range<usize>,
    token: Arc<()>,
}

impl Request {
    /// The exact half-open range to read. The last page may be shorter.
    pub fn range(&self) -> Range<usize> {
        self.range.clone()
    }
}

#[derive(Debug)]
enum Page<T> {
    Loading(Arc<()>),
    Ready(Vec<T>),
    Failed(String),
}

/// A bounded working set for a collection of known length. One entry per page in the
/// requested window, even if the collection has millions of records.
#[derive(Debug)]
pub struct Pages<T> {
    len: usize,
    size: usize,
    pages: BTreeMap<usize, Page<T>>,
}

impl<T> Pages<T> {
    /// Start with no resident rows. A page size of zero means one row per page.
    pub fn new(len: usize, page_size: usize) -> Self {
        Self {
            len,
            size: page_size.max(1),
            pages: BTreeMap::new(),
        }
    }

    /// Number of rows at the source, including those outside the window.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the source has no rows.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Forget the old ordering and all outstanding requests, including on a same-size refresh.
    pub fn reset(&mut self, len: usize) {
        self.len = len;
        self.pages.clear();
    }

    fn start(&self, index: usize) -> usize {
        index - index % self.size
    }

    fn load(&mut self, start: usize) -> Request {
        // Identity belongs to this fetch alone. A late reply keeps its allocation alive
        // and can never match a second fetch of this page, even after eviction.
        let token = Arc::new(());
        self.pages.insert(start, Page::Loading(token.clone()));
        Request {
            range: start..start.saturating_add(self.size).min(self.len),
            token,
        }
    }

    /// Move the window. Keep overlapping pages, discard those entirely outside it and
    /// return only the missing requests. Failed pages stay visible until retried or evicted.
    #[must_use = "send the new requests to the data source"]
    pub fn request(&mut self, rows: Range<usize>) -> Vec<Request> {
        let end = rows.end.min(self.len);
        if rows.start >= end {
            self.pages.clear();
            return Vec::new();
        }
        let first = self.start(rows.start);
        self.pages.retain(|&start, _| (first..end).contains(&start));
        let mut requests = Vec::new();
        for start in (first..end).step_by(self.size) {
            if !self.pages.contains_key(&start) {
                requests.push(self.load(start));
            }
        }
        requests
    }

    /// Invalidate all pages touching the given rows. The next [`request`](Self::request)
    /// will refetch them. Use [`reset`](Self::reset) if row positions have changed.
    pub fn invalidate(&mut self, rows: Range<usize>) {
        if !rows.is_empty() {
            let first = self.start(rows.start);
            self.pages.retain(|&start, _| !(first..rows.end).contains(&start));
        }
    }

    /// Try a failed page again. A second click while loading will return `None`.
    #[must_use = "send the request to the data source"]
    pub fn retry(&mut self, index: usize) -> Option<Request> {
        self.error(index)?;
        Some(self.load(self.start(index)))
    }

    /// Accept one reply. Returns false for a stale, duplicate or foreign reply.
    /// A source error or a wrong row count puts the whole page in the failed state.
    /// See [`error`](Self::error) and [`retry`](Self::retry).
    pub fn finish(&mut self, request: Request, result: Result<Vec<T>, String>) -> bool {
        let Some(page) = self.pages.get_mut(&request.range.start) else {
            return false;
        };
        if !matches!(page, Page::Loading(token) if Arc::ptr_eq(token, &request.token)) {
            return false;
        }
        let count = request.range.len();
        *page = match result {
            Ok(rows) if rows.len() == count => Page::Ready(rows),
            Ok(rows) => Page::Failed(format!("Expected {count} rows, received {}", rows.len())),
            Err(message) => Page::Failed(message),
        };
        true
    }

    /// A loaded row. Missing rows can display a placeholder or [`error`](Self::error).
    pub fn get(&self, index: usize) -> Option<&T> {
        let start = self.start(index);
        match self.pages.get(&start)? {
            Page::Ready(rows) => rows.get(index - start),
            _ => None,
        }
    }

    /// A load error for this row, if the page failed.
    pub fn error(&self, index: usize) -> Option<&str> {
        match self.pages.get(&self.start(index))? {
            Page::Failed(message) if index < self.len => Some(message),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_touched_pages_are_fetched_and_a_worker_can_return_them_in_reverse() {
        let mut rows = Pages::new(101, 10);
        let requests = rows.request(89..200);
        assert_eq!(
            requests.iter().map(Request::range).collect::<Vec<_>>(),
            [80..90, 90..100, 100..101]
        );
        assert!(rows.request(90..101).is_empty());
        let replies = std::thread::spawn(move || {
            requests
                .into_iter()
                .rev()
                .map(|r| {
                    let values = r.range().collect::<Vec<_>>();
                    (r, values)
                })
                .collect::<Vec<_>>()
        })
        .join()
        .unwrap();
        for (r, values) in replies {
            let retained = r.range.start >= 90;
            assert_eq!(rows.finish(r, Ok(values)), retained);
        }
        assert_eq!(rows.get(89), None);
        assert_eq!(rows.get(100), Some(&100));
        assert_eq!(rows.get(101), None);
        rows.invalidate(99..100);
        assert_eq!(rows.get(90), None);
        assert_eq!(rows.get(100), Some(&100));
        assert_eq!(rows.request(90..101)[0].range(), 90..100);
    }

    #[test]
    fn a_late_reply_never_writes_through_a_new_query_or_a_scroll_away_and_back() {
        let mut rows = Pages::new(100_000, 32);
        let mut other = Pages::<i32>::new(100_000, 32);
        let request = |p: &mut Pages<i32>| p.request(52_341..52_343).pop().unwrap();
        let first = request(&mut rows);
        rows.reset(rows.len());
        let second = request(&mut rows);
        assert_eq!(rows.request(0..4).len(), 1);
        let latest = request(&mut rows);
        for old in [first, second, request(&mut other)] {
            assert!(!rows.finish(old, Ok(vec![0; 32])));
        }
        assert!(rows.finish(latest.clone(), Ok(vec![9; 32])));
        assert!(!rows.finish(latest, Err("late failure".into())));
        assert_eq!(rows.get(52_341), Some(&9));
    }

    #[test]
    fn errors_and_truncated_or_oversized_pages_need_an_explicit_retry() {
        let mut rows = Pages::new(5, 3);
        let mut request = rows.request(4..5).pop().unwrap();
        for bad in [Err("offline".into()), Ok(vec![1]), Ok(vec![1, 2, 3])] {
            assert!(rows.finish(request.clone(), bad));
            assert!(rows.error(3).is_some());
            assert!(rows.error(5).is_none());
            assert!(rows.get(3).is_none());
            assert!(rows.request(4..5).is_empty());
            let retry = rows.retry(3).unwrap();
            assert!(!rows.finish(request, Ok(vec![3, 4])));
            request = retry;
            assert!(rows.retry(4).is_none());
        }
        assert!(rows.finish(request, Ok(vec![3, 4])));
        assert_eq!(rows.get(4), Some(&4));
        assert_eq!(rows.error(4), None);
    }

    #[test]
    fn empty_and_maximum_size_sources_need_no_allocation_per_record() {
        let mut rows = Pages::<()>::new(0, 0);
        assert!(rows.is_empty());
        assert!(rows.request(0..20).is_empty());
        rows.reset(usize::MAX);
        assert_eq!(
            rows.request(usize::MAX - 1..usize::MAX)[0].range(),
            usize::MAX - 1..usize::MAX
        );
        let mut rows = Pages::<()>::new(usize::MAX, 10);
        assert_eq!(rows.request(usize::MAX - 1..usize::MAX)[0].range().end, usize::MAX);
        assert!(rows.request(0..0).is_empty());
        assert!(rows.pages.is_empty());
    }
}
