
// Let n be the size of the sequence
// Confirm every nth character is the same (or a ?)
// Once all those are confirmed, slide the "window" over by 1 so that we check all chars
// For example: if n = 4, first check every 4th char. If those are all valid,
// Check every 1 + 4(i) char. Etc. etc.
//
// If an invalid sequence is found, make sequence 1 char wider and try again
pub fn run(input: &str) -> usize {
    let line: String = input.split_whitespace().collect();
    let line = line.trim();
    let mut i = 0;
    let mut start_offset = 0;
    let mut sequence_length = 1;
    let mut target = '?'; // Keep track of what the char is at every nth char currently.

    // If start_offset < sequence_length, that means we have validated every char inside
    // the sequence.
    while start_offset < sequence_length {
        // Get the current char
        let char = line.chars().nth(start_offset + (sequence_length * i));

        // Check if index is out of bounds. If so, we have successfully reached the end.
        // Slide "offset"/"window" over by 1 and validate those chars now.
        if i >= line.len() || char == None {
            target = '?';
            i = 0;
            start_offset += 1;
            continue;
        }

        // Char is valid
        let char = char.unwrap();

        // Check if current char matches all previous chars
        if char == target || char == '?' || target == '?' {
            // If our target is ? then char must be ? or a char. Therefore
            // set the target to char, since we want to make sure all future
            // chars match this one.
            if target == '?' {
                target = char;
            }

            // This char is valid. Check the next.
            i += 1;
            continue;
        } else {
            // Current char does not match previous chars! 
            // Widen sequence and try again...
            sequence_length += 1;
            i = 0;
            target = '?';
            continue;
        }
    }

    return sequence_length;
}
