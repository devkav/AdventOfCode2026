use std::collections::HashSet;

pub fn run(input: &str) -> usize {
    let mut nums: Vec<i64> = vec![2026];

    for line in input.lines().rev() {
        let line = line.trim().to_string();
        let mut to_add: HashSet<i64> = HashSet::new();
        let mut to_remove: HashSet<i64> = HashSet::new();

        println!("{line}");
        println!("{}", nums.len());
        let mut equation = &line[6..];
        let mut condition: Option<&str> = None;
        let mut if_statement = false;
        let mut add = false;
        let mut greater_than = false;
        let mut condition_num: i64 = 0;
        let mut num: i64 = 0;

        if equation.contains("if") {
            if_statement = true;

            let (new_equation, eq_condition): (&str, &str) = equation.split_once("if").unwrap();
            let eq_condition = eq_condition.trim();

            equation = new_equation.trim();
            condition = Some(eq_condition.trim());
            greater_than = eq_condition.contains(">");

            if greater_than {
                let (_, num_str): (&str, &str) = eq_condition.split_once(">").unwrap();
                condition_num = num_str.trim().parse().unwrap();
            } else {
                let (_, num_str): (&str, &str) = eq_condition.split_once("<").unwrap();
                condition_num = num_str.trim().parse().unwrap();
            }
        }

        if equation.contains("+") {
            add = true;
            let (_, num_str): (&str, &str) = equation.split_once("+").unwrap();
            num = num_str.trim().parse().unwrap();
        } else {
            add = false;
            let mut negative = false;

            if equation.chars().nth(0).unwrap() == '-' {
                negative = true;
                equation = &equation[1..];
            }

            let (num_str, _): (&str, &str) = equation.split_once("-").unwrap();
            num = num_str.trim().parse().unwrap();

            if negative {
                num *= -1;
            }
        }

        for i in 0..nums.len() {
            let current = nums[i];
            let mut new_num = current;

            if add {
                new_num = current - num;
            } else {
                new_num = num - current;
            }

            if if_statement {
                if greater_than {
                    if current <= condition_num {
                        to_add.insert(current);
                    } else {
                        to_remove.insert(current);
                    }

                    if new_num > condition_num {
                        to_add.insert(new_num);
                    }
                } else {
                    if current >= condition_num {
                        to_add.insert(current);
                    } else {
                        to_remove.insert(current);
                    }

                    if new_num < condition_num {
                        to_add.insert(new_num);
                    }
                }
            } else {
                nums[i] = new_num;
            }
        }

        for item in &nums {
            if !to_remove.contains(item) {
                to_add.insert(*item);
            }
        }

        nums.clear();

        for item in to_add {
            nums.push(item);
        }
    }

    return nums.len();
}
