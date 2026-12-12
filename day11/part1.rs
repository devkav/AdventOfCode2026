pub fn run(input: &str) -> i64 {
    let mut acc: i64 = 2026;

    for line in input.lines() {
        let line = line.trim().to_string();
        let mut equation = &line[6..];

        if equation.contains("if") {
            let (new_equation, condition): (&str, &str) = equation.split_once("if").unwrap();
            let condition = condition.trim();

            if condition.contains(">") {
                let (_, num_str): (&str, &str) = equation.split_once(">").unwrap();
                let num: i64 = num_str.trim().parse().unwrap();

                if acc <= num {
                    continue;
                }
            } else {
                let (_, num_str): (&str, &str) = equation.split_once("<").unwrap();
                let num: i64 = num_str.trim().parse().unwrap();

                if acc >= num {
                    continue;
                }
            }

            equation = new_equation.trim();
        }

        if equation.contains("+") {
            let (_, num_str): (&str, &str) = equation.split_once("+").unwrap();
            let num: i64 = num_str.trim().parse().unwrap();
            acc += num;
        } else {
            let mut negative = false;

            if equation.chars().nth(0).unwrap() == '-' {
                negative = true;
                equation = &equation[1..];
            }

            let (num_str, _): (&str, &str) = equation.split_once("-").unwrap();
            let mut num: i64 = num_str.trim().parse().unwrap();

            if negative {
                num *= -1;
            }

            acc = num - acc;
        }
    }

    return acc;
}
