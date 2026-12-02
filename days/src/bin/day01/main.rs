use std::env;
use std::collections::HashMap;

const NUM_HIGHEST: usize = 3;

pub fn run(input: &str, reverse: bool) -> u32 {
    let mut counts: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        let value: u32 = line.trim().parse().unwrap();

        counts.insert(
            value,
            match counts.get(&value) {
                Some(count) => count + 1,
                None => 1,
            },
        );
    }

    let mut values_sorted: Vec<u32> = counts.keys().copied().collect();
    values_sorted.sort_by(|a, b| counts.get(if reverse {a} else {b}).unwrap().cmp(counts.get(if reverse {b} else {a}).unwrap()));
    let sum: u32 = values_sorted.iter().take(NUM_HIGHEST).product();

    return sum;
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let test = args.get(1).unwrap_or(&String::from("")) == "test";

    let input = utils::read_input(1, test);

    println!("Part 1: {}", run(&input, false));
    println!("Part 2: {}", run(&input, true));
}
