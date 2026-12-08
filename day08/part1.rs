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
    let start = start.unwrap();
    let length = length.unwrap();

    let mut password_string = seed.clone();
    let mut n = 1;

    while password_string.len() < start + length {
        let start_index = n - 1;

        for i in (start_index..start_index + n).rev() {
            password_string.push(password_string.chars().nth(i).unwrap());
        }

        n += 1;
    }

    let start_index = start - 1;
    let password = &password_string[start_index..start_index + length];

    return password.to_string();
}
