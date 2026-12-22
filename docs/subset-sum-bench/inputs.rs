use algo_lib::misc::random::{Random, RandomTrait};

pub const SEED: u64 = 0x243f_6a88_85a3_08d3;

pub fn random_below(rng: &mut Random, bound: usize) -> usize {
    let bound = bound as u64;
    // Keep an exact multiple of bound outcomes to avoid modulo bias.
    let limit = u64::MAX - u64::MAX % bound;
    loop {
        let value = rng.gen_impl();
        if value < limit {
            return (value % bound) as usize;
        }
    }
}

pub fn shuffle(values: &mut [usize], rng: &mut Random) {
    for i in (1..values.len()).rev() {
        values.swap(i, random_below(rng, i + 1));
    }
}

pub fn weights_to_total(mut remaining: usize, mut next: impl FnMut() -> usize) -> Vec<usize> {
    let mut weights = Vec::new();
    while remaining > 0 {
        let weight = next().min(remaining);
        weights.push(weight);
        remaining -= weight;
    }
    weights
}

pub fn distinct_weights(mut remaining: usize, first: usize) -> Vec<usize> {
    let mut weights = Vec::new();
    let mut next = first;
    while next <= remaining {
        weights.push(next);
        remaining -= next;
        next += 1;
    }
    *weights.last_mut().unwrap() += remaining;
    weights
}

pub fn permutation_cycles(total: usize, rng: &mut Random) -> Vec<usize> {
    let mut permutation: Vec<_> = (0..total).collect();
    loop {
        shuffle(&mut permutation, rng);
        if permutation.iter().enumerate().all(|(i, &to)| i != to) {
            break;
        }
    }

    let mut lengths = Vec::new();
    for start in 0..total {
        if permutation[start] == total {
            continue;
        }
        let mut at = start;
        let mut len = 0;
        while permutation[at] != total {
            at = std::mem::replace(&mut permutation[at], total);
            len += 1;
        }
        lengths.push(len);
    }
    lengths
}
