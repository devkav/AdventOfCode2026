use std::collections::HashMap;

pub fn run(input: &str) -> usize {
    let mut num_instructions = 0;

    for line in input.lines() {
        let line = line.trim();
        let mut sequence_length = 1;
        let mut wildcard_assignments: HashMap<usize, char> = HashMap::new();
        let mut i = 0;

        while i < line.len() {
            let char = line.chars().nth(i).unwrap();
            let sequence_index = i % sequence_length;
            let mut sequence_instruction = line.chars().nth(sequence_index).unwrap();

            if sequence_instruction == '?'
                && let Some(wildcard_assignment) = wildcard_assignments.get(&sequence_index)
            {
                sequence_instruction = wildcard_assignment.clone();
            }

            let sequence_instruction = sequence_instruction; // Remove mut

            if sequence_instruction == char {
                i += 1;
                continue;
            }

            if sequence_instruction == '?' {
                // Char must not be ? since seq != char
                wildcard_assignments.insert(sequence_index, char);
            } else if char != '?' {
                // TODO: Probably a better way to calculate what the new sequence length
                // should be instead of trying all sizes
                sequence_length += 1;
                wildcard_assignments.clear();
                i = 0;
                continue;
            }

            i += 1;
        }

        num_instructions += sequence_length;
    }

    return num_instructions;
}
