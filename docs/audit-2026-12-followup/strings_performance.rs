use algo_lib::misc::random::{Random, RandomTrait};
use algo_lib::numbers::num_traits::algebra::Zero;
use algo_lib::string::split::StrSplit;
use algo_lib::string::string_algorithms::prefix_function::PrefixFunction;
use algo_lib::string::suffix_array::SuffixArray;
use std::cell::Cell;
use std::cmp::Ordering;
use std::fmt::Debug;
use std::hint::black_box;
use std::time::{Duration, Instant};

// A streaming, non-overlapping KMP split used as a linear-time reference.
// This reference covers nonempty delimiters.
fn kmp_split<'a>(text: &'a [u8], pattern: &[u8]) -> Vec<&'a [u8]> {
    let prefix = pattern.prefix_function();
    let mut parts = Vec::new();
    let mut start = 0;
    let mut matched = 0;
    for (i, &byte) in text.iter().enumerate() {
        while matched > 0 && byte != pattern[matched] {
            matched = prefix[matched - 1];
        }
        if byte == pattern[matched] {
            matched += 1;
            if matched == pattern.len() {
                parts.push(&text[start..i + 1 - matched]);
                start = i + 1;
                matched = 0;
            }
        }
    }
    parts.push(&text[start..]);
    parts
}

fn binary_words(max_len: usize) -> impl Iterator<Item = String> {
    (0..=max_len).flat_map(|len| {
        (0..1 << len).map(move |mask| {
            (0..len)
                .map(|i| if mask >> i & 1 == 0 { 'a' } else { 'b' })
                .collect()
        })
    })
}

fn check_split() {
    let mut cases = 0;
    for text in binary_words(8) {
        for pattern in binary_words(5).filter(|word| !word.is_empty()) {
            let expected: Vec<_> = text.split(&pattern).map(str::as_bytes).collect();
            let (text, pattern) = (text.as_bytes(), pattern.as_bytes());
            assert_eq!(text.str_split(pattern), expected);
            assert_eq!(kmp_split(text, pattern), expected);
            cases += 1;
        }
    }
    println!("{cases} binary nonempty-delimiter splits matched std::str::split");
}

fn median_time(mut run: impl FnMut()) -> Duration {
    let mut times: [_; 3] = std::array::from_fn(|_| {
        let start = Instant::now();
        run();
        start.elapsed()
    });
    times.sort_unstable();
    times[1]
}

fn time_split(text: &[u8], pattern: &[u8]) -> (f64, f64) {
    let baseline = median_time(|| {
        black_box(black_box(text).str_split(black_box(pattern)));
    });
    let kmp = median_time(|| {
        black_box(kmp_split(black_box(text), black_box(pattern)));
    });
    (baseline.as_secs_f64() * 1e3, kmp.as_secs_f64() * 1e3)
}

fn common_split_workloads() {
    let n = 262_144;
    let mut random = Random::new_with_seed(941);
    let mut letters: Vec<_> = (0..n).map(|_| random.gen_range(b'a'..=b'z')).collect();
    let mut words = letters.clone();
    for byte in words.iter_mut().skip(7).step_by(8) {
        *byte = b' ';
    }
    let absent = b"qzx";
    for i in 0..=letters.len() - absent.len() {
        if letters[i..].starts_with(absent) {
            letters[i + 2] = b'a';
        }
    }
    for (name, text, pattern, part_count) in [
        (
            "space-delimited words",
            words.as_slice(),
            b" ".as_slice(),
            n / 8 + 1,
        ),
        ("absent qzx", letters.as_slice(), absent.as_slice(), 1),
    ] {
        let expected: Vec<_> = std::str::from_utf8(text)
            .unwrap()
            .split(std::str::from_utf8(pattern).unwrap())
            .map(str::as_bytes)
            .collect();
        assert_eq!(expected.len(), part_count);
        assert_eq!(text.str_split(pattern), expected);
        assert_eq!(kmp_split(text, pattern), expected);
        let (baseline, kmp) = time_split(text, pattern);
        println!(
            "split {name}, n={n}, parts={part_count}, library={baseline:.3}ms, KMP={kmp:.3}ms"
        );
    }
}

fn split_scaling() {
    for n in [32_768, 65_536, 131_072, 262_144] {
        let text = vec![b'a'; n];
        let m = n / 2;
        let mut pattern = vec![b'a'; m];
        pattern[m - 1] = b'b';
        let expected = vec![text.as_slice()];
        assert_eq!(text.str_split(&pattern), expected);
        assert_eq!(kmp_split(&text, &pattern), expected);
        let (baseline, kmp) = time_split(&text, &pattern);
        // Every candidate with enough remaining bytes differs only at byte m-1.
        // A vectorized comparison can inspect several of these bytes at once.
        let candidate_bytes = m as u64 * (n - m + 1) as u64;
        println!(
            "split n={n}, m={m}, candidate bytes={candidate_bytes}, library={baseline:.3}ms, KMP={kmp:.3}ms"
        );
    }
}

thread_local! {
    static COMPARISONS: Cell<usize> = const { Cell::new(0) };
}

#[derive(Clone, Copy, Debug, Eq)]
struct Symbol(u8);

impl Zero for Symbol {
    fn zero() -> Self {
        Self(0)
    }
}

impl PartialEq for Symbol {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Symbol {
    fn cmp(&self, other: &Self) -> Ordering {
        COMPARISONS.with(|count| count.set(count.get() + 1));
        self.0.cmp(&other.0)
    }
}

fn suffix_find_scaling() {
    for n in [4_096, 16_384, 65_536, 262_144] {
        let m = n / 2;
        let text = vec![Symbol(b'a'); n];
        let suffixes = SuffixArray::new(&text);
        let pattern = &text[..m];
        COMPARISONS.with(|count| count.set(0));
        let actual = suffixes.find(pattern);
        let comparisons = COMPARISONS.with(Cell::get);
        assert_eq!(actual, (m, n + 1));
        println!("suffix find n={n}, m={m}, comparisons={comparisons}");
    }
}

// Compare truncated suffixes so all ranks starting with the pattern compare equal.
fn suffix_find_reference<T: Ord>(
    suffixes: &SuffixArray<T>,
    text: &[T],
    pattern: &[T],
) -> (usize, usize) {
    let positions: Vec<_> = suffixes.into_iter().collect();
    let compare = |start| {
        let suffix = &text[start..];
        suffix[..suffix.len().min(pattern.len())].cmp(pattern)
    };
    (
        positions.partition_point(|&start| compare(start) == Ordering::Less),
        positions.partition_point(|&start| compare(start) != Ordering::Greater),
    )
}

fn repeated_find_ns<T: Ord>(suffixes: &SuffixArray<T>, pattern: &[T]) -> f64 {
    let run = |queries| {
        for _ in 0..queries {
            black_box(black_box(suffixes).find(black_box(pattern)));
        }
    };
    let mut queries = 1;
    loop {
        let start = Instant::now();
        run(queries);
        if start.elapsed() >= Duration::from_millis(10) {
            break;
        }
        queries *= 2;
    }
    median_time(|| run(queries)).as_secs_f64() * 1e9 / queries as f64
}

fn time_suffix_find<T: Zero + Ord + Debug + Copy>(name: &str, text: &[T], pattern: &[T]) {
    let n = text.len();
    let m = pattern.len();
    let suffixes = SuffixArray::new(text);
    let expected = suffix_find_reference(&suffixes, text, pattern);

    // Time only the first find, including any lazy RMQ build it triggers.
    let mut first_times: [_; 7] = std::array::from_fn(|_| {
        let fresh = SuffixArray::new(text);
        let start = Instant::now();
        let actual = black_box(black_box(&fresh).find(black_box(pattern)));
        let elapsed = start.elapsed();
        assert_eq!(actual, expected, "{name}, n={n}, m={m}");
        elapsed
    });
    first_times.sort_unstable();
    let first = first_times[3].as_secs_f64() * 1e6;

    assert_eq!(suffixes.find(pattern), expected, "{name}, n={n}, m={m}");
    let repeated = repeated_find_ns(&suffixes, pattern);

    let lcp_ready = SuffixArray::new(text);
    // The nonadjacent rank query initializes the RMQ before any find.
    black_box(lcp_ready.lcp(1, n));
    assert_eq!(lcp_ready.find(pattern), expected, "{name}, n={n}, m={m}");
    let lcp_ready = repeated_find_ns(&lcp_ready, pattern);

    let (from, to) = expected;
    println!(
        "suffix timing {name}, n={n}, m={m}, range=[{from}, {to}), first={first:.3}us, repeated={repeated:.1}ns, lcp-ready={lcp_ready:.1}ns"
    );
}

fn suffix_find_workloads() {
    let n = 131_072;
    let equal = vec![b'a'; n];
    for m in [8, 64, 256, 512, 1_024, n / 2] {
        time_suffix_find("u8 all-equal hit", &equal, &equal[..m]);
    }
    let mut late_miss = vec![b'a'; n / 2];
    *late_miss.last_mut().unwrap() = b'b';
    time_suffix_find("u8 all-equal late miss", &equal, &late_miss);

    let mut random = Random::new_with_seed(950);
    let letters: Vec<_> = (0..n).map(|_| random.gen_range(b'a'..=b'z')).collect();
    let early_miss: Vec<_> = (0..n / 2).map(|_| random.gen_range(b'a'..=b'z')).collect();
    assert!(!letters.windows(8).any(|window| window == &early_miss[..8]));
    let start = n / 3;
    time_suffix_find("u8 random hit", &letters, &letters[start..start + 8]);
    time_suffix_find("u8 random hit", &letters, &letters[start..start + n / 2]);
    time_suffix_find("u8 random early miss", &letters, &early_miss);

    let periodic: Vec<_> = b"abacaba".iter().copied().cycle().take(n).collect();
    time_suffix_find("u8 periodic hit", &periodic, &periodic[1..1 + n / 2]);

    let equal = vec![i32::from(b'a'); n];
    time_suffix_find("i32 all-equal hit", &equal, &equal[..n / 2]);
}

fn main() {
    if !std::env::args().skip(1).any(|arg| arg == "--suffix-only") {
        check_split();
        common_split_workloads();
        split_scaling();
    }
    suffix_find_scaling();
    suffix_find_workloads();
}
