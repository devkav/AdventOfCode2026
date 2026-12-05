pub fn run(input: &str) -> usize {
    let line: String = input.split_whitespace().collect();
    let line = line.trim();
    let mut i = 0;
    let mut start_offset = 0;
    let mut sequence_length = 1;
    let mut target = '?';

    while start_offset < sequence_length {
        let char = line.chars().nth(start_offset + (sequence_length * i));

        if i >= line.len() || char == None {
            target = '?';
            i = 0;
            start_offset += 1;
            continue;
        }

        let char = char.unwrap();

        if char == target || char == '?' || target == '?' {
            if target == '?' {
                target = char;
            }

            i += 1;
            continue;
        } else {
            sequence_length += 1;
            i = 0;
            target = '?';
            continue;
        }
    }

    return sequence_length;
}
