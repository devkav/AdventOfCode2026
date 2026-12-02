use std::collections::HashMap;

const NUM_HIGHEST: usize = 3;

pub fn run(input: &str) -> u32 {
    let mut counts: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        let value: u32 = line.trim().parse().unwrap();

        counts.insert(
            value,
            match counts.get(&value) {
                Some(count) => count + 1,
                None => 1
            }
        );
    }

    let mut values_sorted: Vec<u32> = counts.keys().copied().collect();
    values_sorted.sort_by(|a, b| counts.get(b).unwrap().cmp(counts.get(a).unwrap()));
    let sum: u32 = values_sorted.iter().take(NUM_HIGHEST).product();

    return sum;
}
