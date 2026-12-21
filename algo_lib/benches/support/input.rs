use algo_lib::io::input::{Input, Readable};
use algo_lib::string::str::{Str, StrReader};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha20Rng;
use std::hint::black_box;
use std::io::{self, Cursor, Read};
use std::sync::{Arc, Mutex};

const BUFFER_SIZE: usize = 1 << 21;
const SHORT_READ_BYTES: usize = 7;

struct ShortReads<R>(R);

impl<R: Read> Read for ShortReads<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let len = buf.len().min(SHORT_READ_BYTES);
        self.0.read(&mut buf[..len])
    }
}

// Instrumentation used only for the untimed correctness checks.
#[derive(Default)]
struct ReadStats {
    reads: usize,
    bytes: usize,
    max_read: usize,
    token_splits: usize,
    previous_non_whitespace: bool,
}

struct CountedReader<R> {
    reader: R,
    stats: Arc<Mutex<ReadStats>>,
}

impl<R: Read> CountedReader<R> {
    fn new(reader: R, stats: &Arc<Mutex<ReadStats>>) -> Self {
        Self {
            reader,
            stats: Arc::clone(stats),
        }
    }
}

impl<R: Read> Read for CountedReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let len = self.reader.read(buf)?;
        if len != 0 {
            let mut stats = self.stats.lock().unwrap();
            stats.reads += 1;
            stats.bytes += len;
            stats.max_read = stats.max_read.max(len);
            if stats.previous_non_whitespace && !buf[0].is_ascii_whitespace() {
                stats.token_splits += 1;
            }
            stats.previous_non_whitespace = !buf[len - 1].is_ascii_whitespace();
        }
        Ok(len)
    }
}

#[derive(Clone, Copy)]
pub enum Source {
    Slice,
    Reader,
    ShortReader,
}

impl Source {
    pub const ALL: [Self; 3] = [Self::Slice, Self::Reader, Self::ShortReader];

    pub fn name(self) -> &'static str {
        match self {
            Self::Slice => "slice",
            Self::Reader => "reader",
            Self::ShortReader => "short_reader_7b",
        }
    }

    pub fn input(self, data: &Arc<[u8]>) -> Input {
        match self {
            Self::Slice => Input::slice(data),
            Self::Reader => Input::delegate(Cursor::new(Arc::clone(data))),
            Self::ShortReader => Input::delegate(ShortReads(Cursor::new(Arc::clone(data)))),
        }
    }

    pub fn verify<T: Readable + PartialEq>(self, label: &str, data: &Arc<[u8]>, expected: &[T]) {
        assert!(data.len() > BUFFER_SIZE);
        let stats = Arc::new(Mutex::new(ReadStats::default()));
        let cursor = || Cursor::new(Arc::clone(data));
        let mut input = match self {
            Self::Slice => self.input(data),
            Self::Reader => Input::delegate(CountedReader::new(cursor(), &stats)),
            Self::ShortReader => Input::delegate(CountedReader::new(ShortReads(cursor()), &stats)),
        };
        for (i, value) in expected.iter().enumerate() {
            assert!(
                &input.read::<T>() == value,
                "{label}/{} token {i}",
                self.name()
            );
        }
        assert!(input.is_empty(), "{label}/{} has extra input", self.name());

        eprint!(
            "Checked {label}/{}: {} tokens, {} bytes",
            self.name(),
            expected.len(),
            data.len()
        );
        if !matches!(self, Self::Slice) {
            let stats = stats.lock().unwrap();
            assert_eq!(stats.bytes, data.len());
            assert!(stats.reads > 1);
            assert!(stats.token_splits > 0);
            let expected_max_read = match self {
                Self::Slice => unreachable!(),
                Self::Reader => BUFFER_SIZE,
                Self::ShortReader => SHORT_READ_BYTES,
            };
            assert_eq!(stats.max_read, expected_max_read);
            eprint!(
                ", {} nonempty reads (max {} bytes), {} token splits",
                stats.reads, stats.max_read, stats.token_splits
            );
        }
        eprintln!();
    }
}

pub const STRING_COUNT: usize = 200_000;

pub fn string_fixture() -> (Arc<[u8]>, Vec<Str>) {
    let mut rng = ChaCha20Rng::seed_from_u64(8);
    let mut data = Vec::new();
    let mut tokens = Vec::with_capacity(STRING_COUNT);
    for i in 0..STRING_COUNT {
        let len = rng.gen_range(1..=48);
        let token: Str = (0..len).map(|_| rng.gen_range(b'a'..=b'z')).collect();
        data.extend_from_slice(token.as_ref());
        data.push(if i % 8 == 7 { b'\n' } else { b' ' });
        tokens.push(token);
    }
    (data.into(), tokens)
}

pub fn parse_strings(input: &mut Input) {
    let mut len = 0usize;
    for _ in 0..STRING_COUNT {
        let token = input.read_str();
        len += black_box(&token).len();
    }
    black_box(len);
}
