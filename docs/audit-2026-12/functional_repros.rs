use algo_lib::collections::md_arr::arr5d::Arr5d;
use algo_lib::collections::persistent_fenwick::PersistentFenwickTree;
use algo_lib::collections::sparse_table::SparseTable;
use algo_lib::geometry::line::Line;
use algo_lib::geometry::point::Point;
use algo_lib::geometry::polygon::Polygon;
use algo_lib::graph::edges::bi_edge::BiEdge;
use algo_lib::graph::hl_decomposition::HLDecompositionTrait;
use algo_lib::graph::Graph;
use algo_lib::misc::lazy_lock::LazyLock;
use algo_lib::string::str::Str;
use algo_lib::string::string_algorithms::string_search::StringSearch;
use std::cell::Cell;
use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Line<i64> = Line::new(1, 0, 2);
    let b: Line<i64> = Line::new(2, 0, 4);
    let mut hash = HashSet::new();
    let mut tree = BTreeSet::new();
    hash.insert(a);
    hash.insert(b);
    tree.insert(a);
    tree.insert(b);
    println!(
        "same geometric line: equal={}, HashSet len={}, BTreeSet len={}",
        a == b,
        hash.len(),
        tree.len()
    );

    let mut arr = Arr5d::new(2, 1, 1, 1, 1, 0usize);
    let rejected =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| arr[(0, 0, 0, 1, 0)] = 7))
            .is_err();
    println!(
        "out-of-bounds fourth dimension: rejected={rejected}, next plane={}",
        arr[(1, 0, 0, 0, 0)]
    );
    let empty: &[u8] = b"";
    println!(
        "empty pattern: empty index={:?}, nonempty matches={:?}",
        empty.index_of(empty),
        b"abc"[..].all_matches(empty)
    );

    struct DropFlag(Rc<Cell<bool>>);
    impl Drop for DropFlag {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let dropped = Rc::new(Cell::new(false));
    {
        let flag = DropFlag(dropped.clone());
        let lazy = LazyLock::new(move || flag);
        let _ = &*lazy;
    }
    println!("initialized LazyLock value dropped={}", dropped.get());

    let bytes = Str::from(vec![0xff]);
    println!(
        "safe Str constructor accepts invalid UTF-8={}",
        std::str::from_utf8(bytes.as_ref()).is_err()
    );

    let polygon = Polygon::new(
        [(0, 0), (6, 0), (6, 2), (2, 2), (2, 6), (0, 6)]
            .map(|(x, y)| Point::new(x, y))
            .to_vec(),
    );
    println!(
        "concave polygon contains upper-arm interior point={}",
        polygon.contains(Point::new(1, 5))
    );
    let tree = Graph::<BiEdge<()>>::new(1, 0).hl_decomposition();
    println!(
        "HLD excluding root yields {} parts",
        tree.iter((std::ops::Bound::Excluded(0), std::ops::Bound::Unbounded))
            .count()
    );
    let mut fenwick = PersistentFenwickTree::<i32, i32>::new(1, 0);
    fenwick.add(0, 10, 2);
    let rejected =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fenwick.add(0, 1, 1))).is_err();
    println!(
        "out-of-order persistent Fenwick epochs: rejected={rejected}, epoch1={}, epoch2={}",
        fenwick.get_to(1, 1),
        fenwick.get_to(1, 2)
    );
    let sparse = SparseTable::new(vec![1i32, 2, 3], |a: &i32, b: &i32| a + b);
    println!(
        "unsupported non-idempotent sparse-table combiner: singleton={}, full={}",
        sparse.query(0..1),
        sparse.query(..)
    );
}
