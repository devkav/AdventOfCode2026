use std::collections::HashSet;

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
    let mut nums: HashSet<usize> = HashSet::new();
    let buttons: Vec<&str> = input.trim().split_whitespace().collect();
    let mut total = 0;

    // Brain not working. Too tired. Deal with this sloppy code...
    for i in 0..buttons.len() {
        for j in 0..buttons.len() {
            for k in 0..buttons.len() {
                let button1 = buttons[i];
                let button2 = buttons[j];
                let button3 = buttons[k];

                let result = press(&press(&press("0", button1), button2), button3);
                let value: usize = result.parse().unwrap();

                if !nums.contains(&value) {
                    total += value;
                    nums.insert(value);
                }
            }
        }
    }

    return total;
}
