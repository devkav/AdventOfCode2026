use std::collections::HashMap;

pub fn run(input: &str) -> i64 {
    let char_to_num: HashMap<char, i64> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let get_ordering = |x: &char| -> i64 {
        if x == &'r' {
            6
        } else {
            char_to_num[x]
        }
    };

    let input = input.trim();
    let num_chars = char_to_num.keys().count() as i64;

    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by(|a, b| get_ordering(b).cmp(&get_ordering(a)));

    let mut steps: i64 = 0;
    let mut current_char = 0;

    for char in chars {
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
