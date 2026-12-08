use std::collections::LinkedList;

// THE PATTERN / EXPLANATION:
// f(n) = password_string[n..n+2].rev() + f(n-1)[0..len - 1]
// Where f(n) is the string that we append to the password string
// at the nth step.
//
// f(n) is the same as f(n-1), except it drops the last characters
// and adds 2 to the front. The 2 added to the front are taken from
// the password string. f(2) takes indices 2 and 3, f(3) takes 4 and 5, etc.
//
// THE SOLUTION
// Maintain a linked list that represents the characters in f(n), keeping track
// of what index this string would start it if it was a part of the total password
// string. Continue until the index reaches i such that:
// i < start_index < start_index + length < i + f(n).length
//
// Once we reach this step we can search the final f(n) string, accounting for what
// index this string would be at. We can search the string to get the final password
// from within this string.

pub fn run(input: &str) -> String {
    let mut seed: Option<String> = None;
    let mut start: Option<usize> = None;
    let mut length: Option<usize> = None;

    for line in input.lines() {
        let line = line.trim();
        let tokens: Vec<&str> = line.split(":").collect();
        let label = tokens[0];
        let value = tokens[1].trim();

        if label == "Seed" {
            seed = Some(value.to_string());
        } else if label == "Password start" {
            start = Some(value.parse().unwrap());
        } else if label == "Password length" {
            length = Some(value.parse().unwrap());
        }
    }

    let seed = seed.unwrap();
    let start = start.unwrap() + 100000000000000;
    let length = length.unwrap();

    // Calculate how many characters we need to preserve from
    // the password string, so we aren't saving redundant characters.
    let mut required_iterations = 0;
    let mut test_length = 0;

    while seed.len() + test_length < start + length {
        test_length += required_iterations;
        required_iterations += 1;
    }

    // Find f(n)
    let mut end_chars: LinkedList<char> = LinkedList::from([seed.chars().nth(0).unwrap()]);
    let reference_string = format!("{}{}", &seed[1..], end_chars.front().unwrap());
    let mut reference_chars: LinkedList<char> = reference_string.chars().collect();
    let mut n = 2;
    let mut start_index = reference_chars.len() + 1;

    while start_index < start {
        // Remove 1 char, add 2 from the password string
        end_chars.pop_back();
        end_chars.push_front(reference_chars.pop_front().unwrap());
        end_chars.push_front(reference_chars.pop_front().unwrap());

        // Preserve start_index (what index does f(n) start at)
        start_index += end_chars.len();

        // Only keep adding to the password string if we will need these chars
        // in future iterations. Otherwise they are redundant
        if reference_chars.len() + (2 * n) < required_iterations * 2 {
            reference_chars.extend(&end_chars);
        }

        n += 1;
    }

    // Remove last change to start index
    start_index -= end_chars.len();

    // Calculate where the password is located in the linked list based on start_index
    let actual_start = (start - 1) - start_index;
    let actual_end = actual_start + length;

    let mut result = "".to_string();

    // Iterate through the linked list, finding and building the password
    for (i, character) in end_chars.iter().enumerate() {
        if i >= actual_end {
            break;
        }

        if i >= actual_start {
            result.push(*character);
        }
    }

    return result;
}
