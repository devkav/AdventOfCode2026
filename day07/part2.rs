use std::{
    cmp::{max, min},
    collections::{HashMap, HashSet},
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

    let mut to_add: HashMap<String, Vec<Instruction>> = HashMap::new();

    for (_, instruction_list) in &instructions {
        let between_instructions: Vec<&Instruction> = instruction_list
            .iter()
            .filter(|instruction| instruction.instruction_type == InstructionType::BETWEEN)
            .collect();

        for i in 0..between_instructions.len() {
            let dependencies_a = &between_instructions[i].dependencies;

            for j in i + 1..between_instructions.len() {
                let dependencies_b = &between_instructions[j].dependencies;

                for a in 0..2 {
                    for b in 0..2 {
                        if dependencies_a[a] == dependencies_b[b] {
                            let other_a = &dependencies_a[(a + 1) % 2];
                            let other_b = &dependencies_b[(b + 1) % 2];

                            to_add
                                .entry(other_a.to_string())
                                .or_insert(Vec::new())
                                .push(Instruction {
                                    instruction_type: InstructionType::EQUALS,
                                    dependencies: vec![other_b.to_string()],
                                    add_coordinate: None,
                                });

                            to_add
                                .entry(other_b.to_string())
                                .or_insert(Vec::new())
                                .push(Instruction {
                                    instruction_type: InstructionType::EQUALS,
                                    dependencies: vec![other_a.to_string()],
                                    add_coordinate: None,
                                });
                        }
                    }
                }
            }
        }
    }

    for (point, instruction_list) in to_add {
        instructions
            .entry(point)
            .or_insert(Vec::new())
            .extend(instruction_list);
    }

    let target = "X";
    let mut queue = vec![target];
    let mut visited: HashSet<&str> = HashSet::from([target]);

    while queue.len() > 0 && !coordinates.contains_key(target) {
        let current = queue.remove(0);

        if !instructions.contains_key(current) {
            println!("No instructions for {current}");
            queue.push(current);
            continue;
        }

        println!("{:?}", coordinates.get("RHTC"));
        println!("{:?}", coordinates.get("WFFG"));
        println!("{:?}", coordinates.get("QNCRK"));
        println!("{:?}", coordinates.get("JHM"));
        println!("{:?}\n", coordinates.get("GCJDCK"));

        // println!("{current}");
        println!("{} / {}", queue.len(), instructions.keys().len());
        for instruction in &instructions[current] {
            /*
            if instruction.instruction_type == InstructionType::BETWEEN {
                println!("BETWEEN {:?}", instruction.dependencies)
            } else if instruction.instruction_type == InstructionType::FROM {
                println!("FROM {:?}", instruction.dependencies)
            } else if instruction.instruction_type == InstructionType::EQUIDISTANT {
                println!("EQUIDISTANT {:?}", instruction.dependencies)
            }
            */

            let mut all_solved = true;

            for dependency in &instruction.dependencies {
                if !coordinates.contains_key(dependency) {
                    if !visited.contains(dependency.as_str()) {
                        visited.insert(dependency);
                        queue.push(dependency);
                    }

                    if !queue.contains(&dependency.as_str()) {
                        panic!();
                    }

                    all_solved = false;
                }
            }

            if !all_solved || coordinates.contains_key(current) {
                //println!("None solved, skipping.\n");
                continue;
            }

            println!("Not skipping");

            if instruction.instruction_type == InstructionType::BETWEEN {
                // println!("BETWEEN");
                if instruction.dependencies.len() != 2 {
                    println!("Invalid number of dependencies for a BETWEEN instruction");
                    panic!();
                }

                let a = &instruction.dependencies[0];
                let b = &instruction.dependencies[1];
                let a_coords = coordinates[a];
                let b_coords = coordinates[b];
                let x_diff = b_coords.x - a_coords.x;
                let y_diff = b_coords.y - a_coords.y;

                // println!("{a} {a_coords}, {b} {b_coords}");
                // println!("{x_diff}, {y_diff}");

                coordinates.insert(
                    current.to_string(),
                    Coordinate2D {
                        x: a_coords.x + (x_diff / 2),
                        y: a_coords.y + (y_diff / 2),
                    },
                );
            } else if instruction.instruction_type == InstructionType::FROM {
                // println!("FROM");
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
                let dependency_coords = coordinates[dependency];

                coordinates.insert(
                    current.to_string(),
                    Coordinate2D {
                        x: dependency_coords.x + add_coordinate.x,
                        y: dependency_coords.y + add_coordinate.y,
                    },
                );
            } else if instruction.instruction_type == InstructionType::EQUIDISTANT {
                // println!("EQUIDISTANT");
                // println!("inspecting equidistant instruction");
                if instruction.dependencies.len() != 2 {
                    println!("Invalid number of dependencies for a EQUIDISTANT instruction");
                    panic!();
                }

                let other = &instruction.dependencies[0];
                let mid = &instruction.dependencies[1]; // Mid point is always 2nd
                let other_coords = coordinates[other];
                let mid_coords = coordinates[mid];
                let x_diff = mid_coords.x - other_coords.x;
                let y_diff = mid_coords.y - other_coords.y;

                coordinates.insert(
                    current.to_string(),
                    Coordinate2D {
                        x: mid_coords.x + x_diff,
                        y: mid_coords.y + y_diff,
                    },
                );
            } else if instruction.instruction_type == InstructionType::EQUALS {
                if instruction.dependencies.len() != 1 {
                    println!("Invalid number of dependencies for a EQUALS instruction");
                    panic!();
                }

                let other = &instruction.dependencies[0];
                let other_coords = coordinates[other];

                coordinates.insert(current.to_string(), other_coords.clone());
            } else {
                println!("Found unresolved AT instruction");
                panic!()
            }
        }

        if !coordinates.contains_key(current) {
            queue.push(current);
        } else {
            //println!("------- coordinate is found for {current}");
            //println!("{:?}", coordinates[current]);

            if current == target {
                break;
            }
        }
    }

    let coordinate = coordinates[target];
    let result = format!("{},{}", coordinate.x, coordinate.y);

    return result;
}
