use algo_lib::io::input::Input;
use std::fs::{read_to_string, File};

fn check(mut input: Input, output: &str) -> Result<(), String> {
    let concert_length = input.read_size();
    let musicians = input.read_size();
    let mut on_break = vec![0; concert_length];
    let mut starts = output.split_ascii_whitespace();
    for musician in 1..=musicians {
        let duration = input.read_size();
        let start = starts
            .next()
            .and_then(|token| token.parse::<usize>().ok())
            .ok_or_else(|| format!("missing or invalid start time for musician {musician}"))?;
        let end = start
            .checked_add(duration)
            .filter(|&end| end <= concert_length)
            .ok_or_else(|| format!("musician {musician}'s break extends beyond the concert"))?;
        for count in &mut on_break[start..end] {
            *count += 1;
            if *count > 2 {
                return Err("more than two musicians are on break at once".to_string());
            }
        }
    }
    if starts.next().is_some() {
        return Err("extra tokens after the break times".to_string());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    let [_, input, output, _answer] = args.as_slice() else {
        return Err("usage: muzicari_checker <input> <output> <answer>".into());
    };
    let input = Input::file_small(File::open(input)?);
    let output = read_to_string(output)?;
    check(input, &output)?;
    Ok(())
}
