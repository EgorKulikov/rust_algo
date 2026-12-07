use algo_lib::collections::id::Id;
use algo_lib::collections::iter_ext::iters::Iters;
use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::io::input::{Input, Readable};
use algo_lib::io::input_iter::InputIterable;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::gauss::gauss;
use algo_lib::numbers::mod_int::ModIntF;
use algo_lib::string::str::{Str, StrReader};
use algo_lib::string::string_algorithms::string_search::StringSearch;
use algo_lib::{output, str_scan};

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    enum Pos {
        Exact(i64, i64),
        Shift(Str, i64, i64),
        Between(Str, Str),
    }
    struct Obj {
        id: Str,
        pos: Pos,
    }
    impl Readable for Obj {
        fn read(input: &mut Input) -> Self {
            let s = input.read_line();
            if s.str_contains(b"at") {
                str_scan!(&s, "@ is at @,@", id: Str, x: i64, y: i64);
                Obj {
                    id,
                    pos: Pos::Exact(x, y),
                }
            } else if s.str_contains(b"from") {
                str_scan!(&s, "@ is @,@ from @", id: Str, x: i64, y: i64, f: Str);
                Obj {
                    id,
                    pos: Pos::Shift(f, x, y),
                }
            } else {
                str_scan!(&s, "@ is between @ and @", id: Str, a: Str, b: Str);
                Obj {
                    id,
                    pos: Pos::Between(a, b),
                }
            }
        }
    }

    let obj = input.iter::<Obj>().collect::<Vec<_>>();
    let mut id = Id::new();
    for o in &obj {
        id.get(o.id.clone());
        match &o.pos {
            Pos::Exact(_, _) => {}
            Pos::Shift(p, _, _) => {
                id.get(p.clone());
            }
            Pos::Between(a, b) => {
                id.get(a.clone());
                id.get(b.clone());
            }
        }
    }
    type Mod = ModIntF;
    let mut mat = Arr2d::new(2 * obj.len(), 2 * id.len() + 1, Mod::new(0));
    for (j, o) in obj.iter_enumerate() {
        let Obj { id: i, pos } = o;
        let p = id.get(i);
        match pos {
            Pos::Exact(x, y) => {
                mat[2 * j][2 * p] = Mod::new(1);
                mat[2 * j][2 * id.len()] = Mod::new_wide(x);
                mat[2 * j + 1][2 * p + 1] = Mod::new(1);
                mat[2 * j + 1][2 * id.len()] = Mod::new_wide(y);
            }
            Pos::Shift(q, dx, dy) => {
                let q = id.get(q);
                mat[2 * j][2 * p] = Mod::new(1);
                mat[2 * j][2 * q] = Mod::new_wide(-1);
                mat[2 * j][2 * id.len()] = Mod::new_wide(dx);
                mat[2 * j + 1][2 * p + 1] = Mod::new(1);
                mat[2 * j + 1][2 * q + 1] = Mod::new_wide(-1);
                mat[2 * j + 1][2 * id.len()] = Mod::new_wide(dy);
            }
            Pos::Between(a, b) => {
                let a = id.get(a);
                let b = id.get(b);
                mat[2 * j][2 * p] = Mod::new(2);
                mat[2 * j][2 * a] = Mod::new_wide(-1);
                mat[2 * j][2 * b] = Mod::new_wide(-1);
                mat[2 * j + 1][2 * p + 1] = Mod::new(2);
                mat[2 * j + 1][2 * a + 1] = Mod::new_wide(-1);
                mat[2 * j + 1][2 * b + 1] = Mod::new_wide(-1);
            }
        }
    }
    gauss(&mut mat);
    /*let mut dsu = DSU::new(id.len());
    loop {
        let mut updated = false;
        for i in obj.indices() {
            if let Pos::Shift(p, x1, y1) = &obj[i].pos {
                for j in 0..i {
                    if let Pos::Shift(q, x2, y2) = &obj[j].pos {
                        let s1 = dsu.find(id.get(obj[i].id.clone()));
                        let s2 = dsu.find(id.get(obj[j].id.clone()));
                        let p1 = dsu.find(id.get(p.clone()));
                        let p2 = dsu.find(id.get(q.clone()));
                        if s1 == s2 && x1 == x2 && y1 == y2 {
                            if dsu.union(p1, p2) {
                                updated = true;
                            }
                        }
                        if p1 == p2 && x1 == x2 && y1 == y2 {
                            if dsu.union(s1, s2) {
                                updated = true;
                            }
                        }
                        if p1 == s2 && *x1 == -x2 && *y1 == -y2 {
                            if dsu.union(p2, s1) {
                                updated = true;
                            }
                        }
                        if p2 == s1 && *x1 == -x2 && *y1 == -y2 {
                            if dsu.union(p1, s2) {
                                updated = true;
                            }
                        }
                    }
                }
            }
            if let Pos::Between(a, b) = &obj[i].pos {
                for j in 0..i {
                    if dsu.find(id.get(obj[i].id.clone())) == dsu.find(id.get(obj[j].id.clone())) {
                        if let Pos::Between(c, d) = &obj[j].pos {
                            if dsu.find(id.get(a.clone())) == dsu.find(id.get(c.clone())) {
                                if dsu.union(id.get(b.clone()), id.get(d.clone())) {
                                    updated = true;
                                }
                            }
                            if dsu.find(id.get(a.clone())) == dsu.find(id.get(d.clone())) {
                                if dsu.union(id.get(b.clone()), id.get(c.clone())) {
                                    updated = true;
                                }
                            }
                            if dsu.find(id.get(b.clone())) == dsu.find(id.get(c.clone())) {
                                if dsu.union(id.get(a.clone()), id.get(d.clone())) {
                                    updated = true;
                                }
                            }
                            if dsu.find(id.get(b.clone())) == dsu.find(id.get(d.clone())) {
                                if dsu.union(id.get(a.clone()), id.get(c.clone())) {
                                    updated = true;
                                }
                            }
                        }
                    }
                    if let Pos::Between(c, d) = &obj[j].pos {
                        if dsu.find(id.get(a.clone())) == dsu.find(id.get(c.clone()))
                            && dsu.find(id.get(b.clone())) == dsu.find(id.get(d.clone()))
                            || dsu.find(id.get(a.clone())) == dsu.find(id.get(d.clone()))
                                && dsu.find(id.get(b.clone())) == dsu.find(id.get(c.clone()))
                        {
                            if dsu.union(id.get(obj[i].id.clone()), id.get(obj[j].id.clone())) {
                                updated = true;
                            }
                        }
                    }
                }
            }
        }
        if !updated {
            break;
        }
    }
    let mut known = vec![None; id.len()];
    loop {
        let mut updated = false;
        for o in &obj {
            match &o.pos {
                Pos::Exact(x, y) => {
                    let pos = dsu.find(id.get(o.id.clone()));
                    if known[pos].is_none() {
                        known[pos] = Some((*x, *y));
                        updated = true;
                    }
                }
                Pos::Shift(p, dx, dy) => {
                    let p2 = dsu.find(id.get(o.id.clone()));
                    let p1 = dsu.find(id.get(p.clone()));
                    if known[p1].is_some() && known[p2].is_none() {
                        let (x, y) = known[p1].unwrap();
                        known[p2] = Some((x + dx, y + dy));
                        updated = true;
                    }
                    if known[p2].is_some() && known[p1].is_none() {
                        let (x, y) = known[p2].unwrap();
                        known[p1] = Some((x - dx, y - dy));
                        updated = true;
                    }
                }
                Pos::Between(a, b) => {
                    let p = dsu.find(id.get(o.id.clone()));
                    let mut pa = dsu.find(id.get(a.clone()));
                    let mut pb = dsu.find(id.get(b.clone()));
                    if known[p].is_none() && known[pa].is_some() && known[pb].is_some() {
                        let (x1, y1) = known[pa].unwrap();
                        let (x2, y2) = known[pb].unwrap();
                        known[p] = Some(((x1 + x2) / 2, (y1 + y2) / 2));
                        updated = true;
                    }
                    if known[pb].is_some() {
                        swap(&mut pa, &mut pb);
                    }
                    if known[pa].is_some() && known[p].is_some() && known[pb].is_none() {
                        let (x, y) = known[p].unwrap();
                        let (x1, y1) = known[pa].unwrap();
                        known[pb] = Some((2 * x1 - x, 2 * y1 - y));
                        updated = true;
                    }
                }
            }
        }
        if !updated {
            break;
        }
    }
    let mut found = 0;
    for i in 0..id.len() {
        if known[dsu.find(i)].is_some() {
            found += 1;
        }
    }
    debug!(found);
    let t1 = Str::from(b"X");
    if id.contains_key(&t1) {
        let t2 = Str::from(b"HNJ");
        debug!(dsu.find(id.get(t1)));
        debug!(dsu.find(id.get(t2)));
    }*/
    let mut ans = vec![None; id.len() * 2];
    'outer: for i in 0..mat.d1() {
        let mut pos = None;
        for j in 0..2 * id.len() {
            if mat[(i, j)] != Mod::new(0) {
                if pos.is_none() {
                    pos = Some(j);
                } else {
                    continue 'outer;
                }
            }
        }
        if let Some(pos) = pos {
            ans[pos] = Some(mat[(i, 2 * id.len())]);
        }
    }
    let target = id.get(Str::from(b"SHOVEL"));
    // let target = dsu.find(id.get(target));
    if let (Some(x), Some(y)) = (ans[2 * target], ans[2 * target + 1]) {
        output!(out, "{},{}", x, y);
    }
    let target = Str::from(b"X");
    if id.contains_key(&target) {
        let target = id.get(target);
        if let (Some(x), Some(y)) = (ans[2 * target], ans[2 * target + 1]) {
            output!(out, "{},{}", x, y);
        }
    }
}

pub static TEST_TYPE: TestType = TestType::Single;
pub static TASK_TYPE: TaskType = TaskType::Classic;

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    eprint!("\x1B[33m\x1B[03m");

    let mut pre_calc = ();
    // output.set_bool_output(BoolOutput::YesNo);

    match TEST_TYPE {
        TestType::Single => solve(&mut input, &mut output, 1, &mut pre_calc),
        TestType::MultiNumber => {
            let t = input.read();
            for i in 1..=t {
                solve(&mut input, &mut output, i, &mut pre_calc);
            }
        }
        TestType::MultiEof => {
            let mut i = 1;
            while input.peek().is_some() {
                solve(&mut input, &mut output, i, &mut pre_calc);
                i += 1;
            }
        }
        _ => {
            unreachable!();
        }
    }
    eprint!("\x1B[0m");
    output.flush();
    input.check_empty()
}

#[cfg(feature = "local")]
// The optional parts of the task, each a file in src/ made from templates/parts and used if it is there:
// checker.rs, interactor.rs, stress.rs (the stress set) and extra_tests.rs (generated tests run every time).
#[cfg(checker)]
mod checker;
#[cfg(feature = "local")]
#[cfg(extra_tests)]
mod extra_tests;
#[cfg(feature = "local")]
#[cfg(interactor)]
mod interactor;
#[cfg(feature = "local")]
#[cfg(stress)]
mod stress;

/// The tester of the task, with the parts the task has.
#[cfg(feature = "local")]
fn tester() -> tester::Task {
    #[allow(unused_mut)]
    let mut tester = tester::Task::new("day6", run, &TEST_TYPE, &TASK_TYPE);
    #[cfg(checker)]
    tester.checker(checker::check);
    #[cfg(interactor)]
    tester.interactor(interactor::interact);
    #[cfg(stress)]
    tester.stress(stress::StressTest);
    #[cfg(extra_tests)]
    tester.extra_tests("Extra tests", extra_tests::ExtraTests);
    tester
}

#[cfg(feature = "local")]
fn main() {
    tester().run();
}

#[cfg(not(feature = "local"))]
fn main() {
    #[cfg(debug_assertions)]
    eprintln!("Library code is available at https://github.com/EgorKulikov/rust_algo");
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}
