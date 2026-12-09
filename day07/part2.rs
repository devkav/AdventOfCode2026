use std::{
    cmp::{max, min},
    collections::{HashMap, HashSet},
    fmt,
    rc::Rc,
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
pub enum EquationType {
    AT,
    FROM,
    BETWEEN,
}

pub trait Equation {
    fn solve(&self, points: Vec<Coordinate2D>) -> Coordinate2D;
    fn get_type(&self) -> EquationType;
    fn get_dependencies(&self) -> &Vec<String>;
    fn no_dependencies(&self) -> bool;
    fn only_dependency(&self, dependency: &String) -> bool;
    fn get_offset(&self) -> Option<Coordinate2D> {
        None
    }
}

struct AtEquation {
    pub coordinate: Coordinate2D,
    pub dependencies: Vec<String>,
}

struct FromEquation {
    pub x_diff: i64,
    pub y_diff: i64,
    pub dependencies: Vec<String>,
}

struct BetweenEquation {
    pub dependencies: Vec<String>,
}

impl Equation for AtEquation {
    fn solve(&self, _points: Vec<Coordinate2D>) -> Coordinate2D {
        return self.coordinate;
    }

    fn get_type(&self) -> EquationType {
        return EquationType::AT;
    }

    fn get_dependencies(&self) -> &Vec<String> {
        return &self.dependencies;
    }

    fn only_dependency(&self, dependency: &String) -> bool {
        return self.dependencies.contains(&dependency) && self.dependencies.len() == 1;
    }

    fn no_dependencies(&self) -> bool {
        return self.dependencies.len() == 0;
    }
}

impl Equation for FromEquation {
    fn solve(&self, points: Vec<Coordinate2D>) -> Coordinate2D {
        assert_eq!(points.len(), 1);
        let point = points[0];

        return Coordinate2D {
            x: point.x + self.x_diff,
            y: point.y + self.y_diff,
        };
    }

    fn get_type(&self) -> EquationType {
        return EquationType::FROM;
    }

    fn get_dependencies(&self) -> &Vec<String> {
        return &self.dependencies;
    }

    fn only_dependency(&self, dependency: &String) -> bool {
        return self.dependencies.contains(&dependency) && self.dependencies.len() == 1;
    }

    fn no_dependencies(&self) -> bool {
        return self.dependencies.len() == 0;
    }

    fn get_offset(&self) -> Option<Coordinate2D> {
        return Some(Coordinate2D { x: self.x_diff, y: self.y_diff });
    }
}

impl Equation for BetweenEquation {
    fn solve(&self, points: Vec<Coordinate2D>) -> Coordinate2D {
        assert_eq!(points.len(), 2);

        let a = points[0];
        let b = points[1];

        return Coordinate2D {
            x: (a.x + b.x) / 2,
            y: (a.y + b.y) / 2,
        };
    }

    fn get_type(&self) -> EquationType {
        return EquationType::BETWEEN;
    }

    fn get_dependencies(&self) -> &Vec<String> {
        return &self.dependencies;
    }

    fn only_dependency(&self, dependency: &String) -> bool {
        return self.dependencies.contains(&dependency) && self.dependencies.len() == 1;
    }

    fn no_dependencies(&self) -> bool {
        return self.dependencies.len() == 0;
    }
}

fn inverse_from_offset(self_coords: Coordinate2D, known: Coordinate2D) -> Coordinate2D {
    return Coordinate2D {
        x: self_coords.x - (known.x / 2),
        y: self_coords.y - (known.y / 2),
    };
}

fn inverse_point(self_coords: Coordinate2D, known: Coordinate2D) -> Coordinate2D {
    return Coordinate2D {
        x: (2 * self_coords.x) - known.x,
        y: (2 * self_coords.y) - known.y,
    };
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
    let mut coordinates: HashMap<String, Coordinate2D> = HashMap::new();
    let mut equations: HashMap<String, Vec<Rc<dyn Equation>>> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();
        let tokens: Vec<&str> = line.split(" ").collect();
        let num_tokens = tokens.len();

        if line.contains("from") {
            let a = tokens[0];
            let b = tokens[num_tokens - 1];
            let coordinate_str = tokens[2];
            let coordinate = process_coordinate_str(coordinate_str, true);

            equations
                .entry(a.to_string())
                .or_insert(Vec::new())
                .push(Rc::new(FromEquation {
                    x_diff: coordinate.x,
                    y_diff: coordinate.y,
                    dependencies: vec![b.to_string()],
                }));

            equations
                .entry(b.to_string())
                .or_insert(Vec::new())
                .push(Rc::new(FromEquation {
                    x_diff: coordinate.x * -1,
                    y_diff: coordinate.y * -1,
                    dependencies: vec![a.to_string()],
                }));
        } else if line.contains("is between") {
            let mid = tokens[0];
            let a = tokens[num_tokens - 1];
            let b = tokens[num_tokens - 3];

            equations
                .entry(mid.to_string())
                .or_insert(Vec::new())
                .push(Rc::new(BetweenEquation {
                    dependencies: vec![a.to_string(), b.to_string()],
                }));
        } else {
            let point = tokens[0];
            let coordinate_str = tokens[num_tokens - 1];
            let coordinate = process_coordinate_str(coordinate_str, false);

            equations
                .entry(point.to_string())
                .or_insert(Vec::new())
                .push(Rc::new(AtEquation {
                    dependencies: Vec::new(),
                    coordinate: coordinate,
                }));

            coordinates.insert(point.to_string(), coordinate);
        }
    }

    // TODO: Represent lines as functions. Maybe create a struct
    // with an anonymous function and a list of dependencies.
    // Wrap functions with other functions once dependencies have been resolved.
    //
    // May need to keep track of inverse functions or functions to solve unknowns.
    // Or maybe just a method to derive those functions. Maybe it should be general
    // and used for everything.

    let target = "X";

    while !coordinates.contains_key(target) {
        for (current, current_equations) in &equations {
            let current_equations = &equations[current];

            println!("{current}");

            for equation in current_equations {
                let mut all_solved = true;
                let dependencies = equation.get_dependencies();

                for dependency in dependencies {
                    let solved = coordinates.contains_key(dependency);

                    if !solved {
                        all_solved = false;
                    }
                }

                if all_solved {
                    let points: Vec<Coordinate2D> = dependencies
                        .iter()
                        .map(|dependency| coordinates[dependency])
                        .collect();
                    let coordinate = equation.solve(points);
                    coordinates.insert(current.to_string(), coordinate);
                    break;
                }

                if equation.get_type() == EquationType::BETWEEN && coordinates.contains_key(current)
                {
                    assert_eq!(dependencies.len(), 2);
                    let a = &dependencies[0];
                    let b = &dependencies[1];
                    let a_equations = &equations[a];
                    let b_equations = &equations[b];
                    let mut other: Option<String> = None;
                    let mut solved_coordinates: Option<Coordinate2D> = None;
                    let current_coordinates = coordinates[current];

                    if let Some(a_coordinates) = coordinates.get(a) {
                        solved_coordinates = Some(a_coordinates.clone());
                    } else if let Some(b_coordinates) = coordinates.get(b) {
                        solved_coordinates = Some(b_coordinates.clone());
                    } else if let Some(a_solved) = a_equations
                        .iter()
                        .find(|a_equation| a_equation.no_dependencies())
                    {
                        solved_coordinates = Some(a_solved.solve(Vec::new()));
                        other = Some(b.to_string());
                    } else if let Some(b_solved) = b_equations
                        .iter()
                        .find(|b_equation| b_equation.no_dependencies())
                    {
                        solved_coordinates = Some(b_solved.solve(Vec::new()));
                        other = Some(a.to_string());
                    }

                    if let Some(solved_coordinates) = solved_coordinates && let Some(other) = &other {
                        let other_coordinates =
                            inverse_point(current_coordinates, solved_coordinates);
                        coordinates.insert(other.to_string(), other_coordinates);
                    }

                    let mut shared_dep_equation: Option<&Rc<dyn Equation>> = None;

                    if let Some(a_shared_dep) = a_equations
                        .iter()
                        .find(|equation| equation.only_dependency(b) && equation.get_type() == EquationType::FROM)
                    {
                        shared_dep_equation = Some(a_shared_dep);
                        other = Some(b.to_string());
                    } else if let Some(b_shared_dep) = b_equations
                        .iter()
                        .find(|equation| equation.only_dependency(a) && equation.get_type() == EquationType::FROM)
                    {
                        shared_dep_equation = Some(b_shared_dep);
                        other = Some(a.to_string());
                    }

                    if let Some(shared_dep_equation) = shared_dep_equation && let Some(other) = other {
                        let offset = shared_dep_equation.get_offset().unwrap();
                        let other_coordinates = inverse_from_offset(current_coordinates, offset);
                        coordinates.insert(other, other_coordinates);
                    }
                }
            }
        }
    }

    let coordinate = coordinates[target];
    let result = format!("{},{}", coordinate.x, coordinate.y);

    return result;
}
