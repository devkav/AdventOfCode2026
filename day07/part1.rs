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

#[derive(PartialEq, Eq)]
enum InstructionType {
    AT,
    FROM,
    BETWEEN,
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

fn get_coordinates(
    instructions: &HashMap<&str, Vec<Instruction>>,
    coordinates: &mut HashMap<String, Coordinate2D>,
    point: String,
) -> Coordinate2D {
    if coordinates.contains_key(&point) {
        return coordinates[&point];
    }

    let instruction_list = &instructions[point.as_str()];

    for instruction in instruction_list {
        // I dont think we should need to implement anything for AT enums
        if instruction.instruction_type == InstructionType::BETWEEN {
            if instruction.dependencies.len() != 2 {
                println!("Invalid number of dependencies for a BETWEEN instruction");
                panic!();
            }

            let a = &instruction.dependencies[0];
            let b = &instruction.dependencies[1];
            let a_coords = get_coordinates(instructions, coordinates, a.to_string());
            let b_coords = get_coordinates(instructions, coordinates, b.to_string());
            let x_diff = b_coords.x - a_coords.x;
            let y_diff = b_coords.y - a_coords.y;

            coordinates.insert(
                point.to_string(),
                Coordinate2D {
                    x: a_coords.x + (x_diff / 2),
                    y: a_coords.y + (y_diff / 2),
                },
            );
        } else if instruction.instruction_type == InstructionType::FROM {
            if instruction.dependencies.len() != 1 {
                println!("Invalid number of dependencies for a FROM instruction");
                panic!();
            }

            if instruction.add_coordinate == None {
                println!("add_coordinate is None for a FROM instruction");
                panic!();
            }

            let add_coordinate = instruction.add_coordinate.unwrap();
            let dependency = &instruction.dependencies[0];
            let dependency_coords =
                get_coordinates(instructions, coordinates, dependency.to_string());

            coordinates.insert(
                point.to_string(),
                Coordinate2D {
                    x: dependency_coords.x + add_coordinate.x,
                    y: dependency_coords.y + add_coordinate.y,
                },
            );
        } else {
            println!("Found unresolved AT instruction");
            panic!()
        }
    }

    return coordinates[&point];
}

pub fn run(input: &str) -> String {
    let mut instructions: HashMap<&str, Vec<Instruction>> = HashMap::new();
    let mut coordinates: HashMap<String, Coordinate2D> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();
        let tokens: Vec<&str> = line.split(" ").collect();
        let num_tokens = tokens.len();

        if line.contains("from") {
            let a = tokens[0];
            let b = tokens[num_tokens - 1];
            let coordinate_str = tokens[2];

            instructions
                .entry(a)
                .or_insert(Vec::new())
                .push(Instruction {
                    instruction_type: InstructionType::FROM,
                    dependencies: vec![b.to_string()],
                    add_coordinate: Some(process_coordinate_str(coordinate_str, true)),
                });
        } else if line.contains("is between") {
            let mid = tokens[0];
            let a = tokens[num_tokens - 1];
            let b = tokens[num_tokens - 3];

            instructions
                .entry(mid)
                .or_insert(Vec::new())
                .push(Instruction {
                    instruction_type: InstructionType::BETWEEN,
                    dependencies: vec![a.to_string(), b.to_string()],
                    add_coordinate: None,
                });
        } else {
            let point = tokens[0];
            let coordinate_str = tokens[num_tokens - 1];

            instructions
                .entry(point)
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

    let coordinate = get_coordinates(&instructions, &mut coordinates, "SHOVEL".to_string());
    let result = format!("{},{}", coordinate.x, coordinate.y);

    return result;
}
