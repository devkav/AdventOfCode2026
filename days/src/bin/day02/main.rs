use std::{collections::HashMap, env};

pub fn run_program(input: &str, char_to_num: &HashMap<char, i64>) -> i64 {
    let num_chars = char_to_num.keys().count() as i64;

    let mut steps: i64 = 0;
    let mut current_char = 0;

    for char in input.chars() {
        let dest: i64 = char_to_num[&char];
        let diff = dest - current_char;

        if diff > 0 {
            steps += diff;
        } else {
            steps += num_chars + diff;
        }
        current_char = dest;
    }

    return steps;
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let test = args.get(1).unwrap_or(&String::from("")) == "test";

    let input = utils::read_input(2, test);
    let input = input.trim();

    let char_to_num = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    println!("Part 1: {}", run_program(&input, &char_to_num));

    let get_ordering = |x: &char| -> i64 {
        if x == &'r' {
            6
        } else {
            char_to_num[x]
        }
    };

    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by(|a, b| get_ordering(b).cmp(&get_ordering(a)));
    let input: String = chars.iter().collect();

    println!("Part 2: {}", run_program(&input, &char_to_num));
}
