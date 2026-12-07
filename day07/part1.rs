use std::{cmp::{min, max}, collections::HashMap, fmt};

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
    pub for_point: String,
    pub instruction_type: InstructionType,
    pub dependencies: Vec<String>,
}


fn follow_instructions(instructions: &HashMap<&str, Vec<Instruction>>, coordinates: &mut HashMap<&str, Coordinate2D>, point: &str) {
    // I think this function may not need to return anything. We may just calculate the coordinates
    // and add them to the coordinates HashMap.
    let instruction_list = &instructions[point];

    for instruction in instruction_list {
        // I dont think we should need to implement anything for AT enums
        if instruction.instruction_type == InstructionType::BETWEEN {
            if instruction.dependencies.len() != 2 {
                println!("Invalid number of dependencies for a BETWEEN instruction");
                panic!();
            }

            let a = &instruction.dependencies[0];
            let b = &instruction.dependencies[1];
            let a_coords = coordinates.get(a.as_str());
            let b_coords = coordinates.get(b.as_str());

            // TODO
        }
    }
}



pub fn run(input: &str) -> usize {
    let mut instructions: HashMap<&str, Vec<Instruction>> = HashMap::new();
    let mut coordinates: HashMap<&str, Coordinate2D> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();
        let tokens: Vec<&str> = line.split(" ").collect();
        let num_tokens = tokens.len();

        if line.contains("from") {
            let a = tokens[0];
            let b = tokens[num_tokens - 1];

            instructions
                .entry(a)
                .or_insert(Vec::new())
                .push(Instruction {
                    for_point: a.to_string(),
                    instruction_type: InstructionType::FROM,
                    dependencies: vec![b.to_string()],
                });
        } else if line.contains("is between") {
            let mid = tokens[0];
            let a = tokens[num_tokens - 1];
            let b = tokens[num_tokens - 3];

            instructions
                .entry(mid)
                .or_insert(Vec::new())
                .push(Instruction {
                    for_point: mid.to_string(),
                    instruction_type: InstructionType::BETWEEN,
                    dependencies: vec![a.to_string(), b.to_string()],
                });
        } else {
            let point = tokens[0];
            let coordinate_str = tokens[num_tokens - 1];
            let coordinate_tokens: Vec<&str> = coordinate_str.split(",").collect();
            let x_str = coordinate_tokens[0];
            let y_str = coordinate_tokens[1];
            let x_sign = &x_str[0..1];
            let y_sign = &y_str[0..1];
            let x_value: i64 = x_str[1..].parse().unwrap();
            let y_value: i64 = y_str[1..].parse().unwrap();
            let x_value = x_value * if x_sign == "-" {-1} else {1};
            let y_value = y_value * if y_sign == "-" {-1} else {1};

            let coordinate = Coordinate2D {
                x: x_value,
                y: y_value
            };

            instructions
                .entry(point)
                .or_insert(Vec::new())
                .push(Instruction {
                    for_point: point.to_string(),
                    instruction_type: InstructionType::AT,
                    dependencies: vec![],
                });

            coordinates.insert(point, coordinate);
        }
    }

    let coordinate = follow_instructions(&instructions, &mut coordinates, "SHOVEL");

    return 0;
}
