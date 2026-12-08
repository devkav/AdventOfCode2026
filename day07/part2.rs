/*
use std::{
    cmp::{max, min},
    collections::HashMap,
    fmt,
};

use utils::coordinate_generic::Coordinate;

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
pub struct Coordinate2D {
    pub x: i64,
    pub y: i64,
}

impl fmt::Display for Coordinate2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Coordinate for Coordinate2D {
    fn distance(&self, other: &Coordinate2D) -> f64 {
        let d_sqrd = ((max(self.x, other.x) - min(self.x, other.x)).pow(2)
            + (max(self.y, other.y) - min(self.y, other.y)).pow(2)) as f64;

        return d_sqrd.sqrt();
    }
}

#[derive(PartialEq, Eq, Debug)]
enum InstructionType {
    AT,
    FROM,
    BETWEEN,
    EQUIDISTANT,
    EQUALS,
}

struct Instruction {
    pub instruction_type: InstructionType,
    pub dependencies: Vec<String>,
    pub add_coordinate: Option<Coordinate2D>,
}

fn process_coordinate_str(coordinate_str: &str, signs: bool) -> Coordinate2D {
    let coordinate_tokens: Vec<&str> = coordinate_str.split(",").collect();
    let x_str = coordinate_tokens[0];
    let y_str = coordinate_tokens[1];

    if signs {
        let x_sign = &x_str[0..1];
        let y_sign = &y_str[0..1];
        let x_value: i64 = x_str[1..].parse().unwrap();
        let y_value: i64 = y_str[1..].parse().unwrap();
        let x_value = x_value * if x_sign == "-" { -1 } else { 1 };
        let y_value = y_value * if y_sign == "-" { -1 } else { 1 };

        let coordinate = Coordinate2D {
            x: x_value,
            y: y_value,
        };

        return coordinate;
    } else {
        let coordinate = Coordinate2D {
            x: x_str.parse().unwrap(),
            y: y_str.parse().unwrap(),
        };

        return coordinate;
    }
}

pub fn run(input: &str) -> String {
    let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();
    let mut coordinates: HashMap<String, Coordinate2D> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();
        let tokens: Vec<&str> = line.split(" ").collect();
        let num_tokens = tokens.len();

        if line.contains("from") {
            let a = tokens[0];
            let b = tokens[num_tokens - 1];
            let coordinate_str = tokens[2];
            let coordinate = process_coordinate_str(coordinate_str, true);

            instructions
                .entry(a.to_string())
                .or_insert(Vec::new())
                .push(Instruction {
                    instruction_type: InstructionType::FROM,
                    dependencies: vec![b.to_string()],
                    add_coordinate: Some(coordinate),
                });

            instructions
                .entry(b.to_string())
                .or_insert(Vec::new())
                .push(Instruction {
                    instruction_type: InstructionType::FROM,
                    dependencies: vec![a.to_string()],
                    add_coordinate: Some(Coordinate2D {
                        x: coordinate.x * -1,
                        y: coordinate.y * -1,
                    }),
                });
        } else if line.contains("is between") {
            let mid = tokens[0];
            let a = tokens[num_tokens - 1];
            let b = tokens[num_tokens - 3];

            instructions
                .entry(mid.to_string())
                .or_insert(Vec::new())
                .push(Instruction {
                    instruction_type: InstructionType::BETWEEN,
                    dependencies: vec![a.to_string(), b.to_string()],
                    add_coordinate: None,
                });

            // Mid point is always 2nd item
            instructions
                .entry(a.to_string())
                .or_insert(Vec::new())
                .push(Instruction {
                    instruction_type: InstructionType::EQUIDISTANT,
                    dependencies: vec![b.to_string(), mid.to_string()],
                    add_coordinate: None,
                });

            instructions
                .entry(b.to_string())
                .or_insert(Vec::new())
                .push(Instruction {
                    instruction_type: InstructionType::EQUIDISTANT,
                    dependencies: vec![a.to_string(), mid.to_string()],
                    add_coordinate: None,
                });
        } else {
            let point = tokens[0];
            let coordinate_str = tokens[num_tokens - 1];

            instructions
                .entry(point.to_string())
                .or_insert(Vec::new())
                .push(Instruction {
                    instruction_type: InstructionType::AT,
                    dependencies: vec![],
                    add_coordinate: None,
                });

            coordinates.insert(
                point.to_string(),
                process_coordinate_str(coordinate_str, false),
            );
        }
    }

    println!("{}", instructions["HUB"].len());

    for instruction in &instructions["HUB"] {
        println!("{:?}", instruction.dependencies);
    }

    // TODO: Represent lines as functions. Maybe create a struct
    // with an anonymous function and a list of dependencies.
    // Wrap functions with other functions once dependencies have been resolved.
    //
    // May need to keep track of inverse functions or functions to solve unknowns.
    // Or maybe just a method to derive those functions. Maybe it should be general
    // and used for everything.

    let target = "X";
    let coordinate = coordinates[target];
    let result = format!("{},{}", coordinate.x, coordinate.y);

    return result;
}
*/


pub fn run(_input: &str) -> String {
    return "".to_string();
}
