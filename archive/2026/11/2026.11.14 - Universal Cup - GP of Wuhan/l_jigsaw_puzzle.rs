use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::StrReader;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();

    let mut next = vec![None; n];
    let mut prev = vec![None; n];
    if n % 2 == 1 {
        for i in 0..n - 1 {
            let mut cur = Vec::with_capacity(n);
            cur.push(i);
            let mut nx = i;
            let mut pv = i;
            for _ in 0..n / 2 - 1 {
                nx = (nx + 1) % (n - 1);
                cur.push(nx);
                pv = (pv + n - 2) % (n - 1);
                cur.push(pv);
            }
            nx = (nx + 1) % (n - 1);
            cur.push(nx);
            cur.push(n - 1);
            out.print_line((b'?', cur.clone().inc()));
            out.flush();
            let c = input.read_str();
            for j in 0..n - 1 {
                if c[j] == b'1' {
                    next[cur[j]] = Some(cur[j + 1]);
                    prev[cur[j + 1]] = Some(cur[j]);
                }
            }
        }
        let mut ans = Vec::new();
        let mut cur = n - 1;
        loop {
            ans.push(cur);
            if let Some(v) = prev[cur] {
                cur = v;
            } else {
                break;
            }
        }
        ans.reverse();
        // if ans.len() == n {
        //     out.print_line((b'!', ans.inc()));
        //     return;
        // }
        let mut start = None;
        for i in 0..n - 1 {
            if prev[i].is_none() && i != ans[0] {
                start = Some(i);
                break;
            }
        }
        if let Some(mut cur) = start {
            loop {
                ans.push(cur);
                if let Some(v) = next[cur] {
                    cur = v;
                } else {
                    break;
                }
            }
        }
        assert_eq!(ans.len(), n);
        out.print_line((b'!', ans.inc()));
        return;
    }
    for i in 0..n - 2 {
        let mut cur = Vec::with_capacity(n);
        cur.push(n - 1);
        cur.push(i);
        let mut nx = i;
        let mut pv = i;
        for _ in 0..n / 2 - 2 {
            nx = (nx + 1) % (n - 2);
            cur.push(nx);
            pv = (pv + n - 3) % (n - 2);
            cur.push(pv);
        }
        nx = (nx + 1) % (n - 2);
        cur.push(nx);
        cur.push(n - 2);
        out.print_line((b'?', cur.clone().inc()));
        out.flush();
        let c = input.read_str();
        for j in 0..n - 1 {
            if c[j] == b'1' {
                next[cur[j]] = Some(cur[j + 1]);
                prev[cur[j + 1]] = Some(cur[j]);
            }
        }
    }
    let mut segments = Vec::new();
    for i in 0..n {
        if prev[i].is_none() {
            let mut cur = i;
            let mut s = Vec::new();
            loop {
                s.push(cur);
                if let Some(v) = next[cur] {
                    cur = v;
                } else {
                    break;
                }
            }
            segments.push(s);
        }
    }
    assert!(segments.len() <= 4);
    // if segments.len() == 1 {
    //     assert_eq!(segments[0][0], n - 1);
    //     assert_eq!(segments[0][Back(0)], n - 2);
    //     out.print_line((b'!', segments[0].clone().inc()));
    //     return;
    // }
    let mut nx = Vec::new();
    let mut yn1 = Vec::new();
    let mut ab = Vec::new();
    let mut cd = Vec::new();
    for s in segments {
        if s[0] == n - 1 {
            assert!(nx.is_empty());
            nx = s;
        } else if s[Back(0)] == n - 2 {
            assert!(yn1.is_empty());
            yn1 = s;
        } else {
            if ab.is_empty() {
                ab = s;
            } else {
                assert!(cd.is_empty());
                cd = s;
            }
        }
    }
    if cd.is_empty() {
        let mut ans = Vec::new();
        ans.extend_from_slice(&yn1);
        ans.extend_from_slice(&ab);
        ans.extend_from_slice(&nx);
        out.print_line((b'?', ans.clone().inc()));
        out.flush();
        let s = input.read_str();
        assert!(s.copy_count(b'0') <= 1);
        for i in 0..n - 1 {
            if s[i] == b'0' {
                ans.rotate_left(i + 1);
                break;
            }
        }
        out.print_line((b'!', ans.clone().inc()));
        return;
    }
    assert!(nx.len() == 1 && yn1.len() == 1 || yn1.is_empty());
    let mut cand = Vec::new();
    cand.extend_from_slice(&ab);
    cand.extend_from_slice(&nx);
    cand.extend_from_slice(&yn1);
    cand.extend_from_slice(&cd);
    out.print_line((b'?', cand.clone().inc()));
    out.flush();
    if input.read_str().copy_count(b'1') == n - 1 {
        out.print_line((b'!', cand.inc()));
        return;
    }
    let mut ans = Vec::new();
    ans.extend_from_slice(&cd);
    ans.extend_from_slice(&nx);
    ans.extend_from_slice(&yn1);
    ans.extend_from_slice(&ab);
    out.print_line((b'!', ans.inc()));
}

pub static TEST_TYPE: TestType = TestType::MultiNumber;
pub static TASK_TYPE: TaskType = TaskType::Interactive;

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
                output.flush();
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
mod tester;

#[cfg(feature = "local")]
fn main() {
    tester::run_tests();
}

#[cfg(not(feature = "local"))]
fn main() {
    #[cfg(debug_assertions)]
    eprintln!("Library code is available at https://github.com/EgorKulikov/rust_algo");
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}
