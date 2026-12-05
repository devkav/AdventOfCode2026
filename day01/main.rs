use std::collections::HashMap;
use std::env;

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
    values_sorted.sort_by(|a, b| {
        let ord = counts[b].cmp(&counts[a]);
        return if reverse { ord } else { ord.reverse() };
    });

    return values_sorted.iter().take(NUM_HIGHEST).product();
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let test = args.get(1).unwrap_or(&String::from("")) == "test";

    let input = utils::read_input(1, test);

    println!("Part 1: {}", run(&input, false));
    println!("Part 2: {}", run(&input, true));
}
