use std::collections::{HashMap, HashSet};

use regex::Regex;

fn append(display: &str, value: &str) -> String {
    if display == "0" {
        return value.to_string();
    }

    return format!("{display}{value}");
}

fn mult(display: &str, value: &str) -> String {
    let display_value: usize = display.parse().unwrap();
    let value_value: usize = value.parse().unwrap();
    let result = display_value * value_value;

    return result.to_string();
}

fn div(display: &str, value: &str) -> String {
    let display_value: f64 = display.parse().unwrap();
    let value_value: f64 = value.parse().unwrap();
    let result = (display_value / value_value).floor();

    return result.to_string();
}

fn replace(display: &str, from: &str, to: &str) -> String {
    let pattern = format!(r"[{from}]");
    let re = Regex::new(&pattern).unwrap();
    let result = re.replace_all(display, to);

    return result.to_string();
}

fn oct(display: &str) -> String {
    let display_value: usize = display.parse().unwrap();
    return format!("{:o}", display_value);
}

fn backspace(display: &str) -> String {
    if display.len() == 1 {
        return String::from("0");
    } else {
        return display[..display.len() - 1].to_string();
    }
}

fn press(display: &str, button: &str) -> String {
    let second_char = button.chars().nth(1).unwrap();
    let button_length = button.len();

    if second_char == '*' {
        let value = &button[2..button_length - 1];
        return mult(&display, &value);
    } else if second_char == '/' {
        let value = &button[2..button_length - 1];
        return div(&display, &value);
    } else if button == "[oct]" {
        return oct(&display);
    } else if button == "[bksp]" {
        return backspace(&display);
    } else if button.contains("->") {
        let inner = &button[1..button_length - 1];
        let tokens: Vec<&str> = inner.split("->").collect();
        return replace(&display, tokens[0], tokens[1]);
    } else {
        let value = &button[1..button_length - 1];
        return append(&display, &value);
    }
}

pub fn run(input: &str) -> usize {
    let buttons: Vec<&str> = input.trim().split_whitespace().collect();
    let mut presses: HashMap<String, HashMap<usize, String>> = HashMap::new();
    let mut visited: HashSet<usize> = HashSet::new();
    let mut queue: Vec<String> = vec![String::from("0")];

    while queue.len() > 0 {
        let current = queue.pop().unwrap();

        if !presses.contains_key(&current) {
            presses.insert(current.clone(), HashMap::new());
        }

        for i in 0..buttons.len() {
            let button = buttons[i];
            let result = press(&current, button);

            if result.len() > 4 {
                continue;
            }

            let value: usize = result.parse().unwrap();

            if visited.contains(&value) {
                continue;
            }

            presses
                .entry(current.to_string())
                .or_default()
                .insert(i, result.clone());
            queue.push(result);
            visited.insert(value);
        }
    }

    let mut total = 0;

    for value in visited {
        total += value;
    }

    return total;
}
