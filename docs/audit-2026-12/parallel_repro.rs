use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::run_parallel::run_parallel;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

#[derive(Default)]
struct Stats {
    active: AtomicUsize,
    maximum: AtomicUsize,
}

fn main() {
    let stats = Arc::new(Stats::default());
    let mut buffer = Vec::new();
    let mut output = Output::buf(&mut buffer);
    let ok = run_parallel(
        Input::slice(b"4 10 20 30 40"),
        &mut output,
        true,
        stats.clone(),
        |mut input, output, case, stats: &Arc<Stats>| {
            let _: usize = input.read();
            drop(input);
            let active = stats.active.fetch_add(1, Ordering::SeqCst) + 1;
            stats.maximum.fetch_max(active, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(100));
            stats.active.fetch_sub(1, Ordering::SeqCst);
            output.print_line(case);
        },
    );
    println!(
        "available CPUs={}, maximum active workers={}, input consumed={ok}",
        std::thread::available_parallelism().unwrap(),
        stats.maximum.load(Ordering::SeqCst)
    );
}
