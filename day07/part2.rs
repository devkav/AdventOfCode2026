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
    fn get_midpoint(&self) -> Option<String> {
        None
    }
    fn replace_dependency(&mut self, to_replace: &String, value: String);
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
    pub midpoint: String,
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

    fn replace_dependency(&mut self, to_replace: &String, value: String) {
        if let Some(index) = self
            .dependencies
            .iter()
            .position(|dependency| dependency == to_replace)
        {
            self.dependencies.remove(index);
            self.dependencies.push(value);
        }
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
        return Some(Coordinate2D {
            x: self.x_diff,
            y: self.y_diff,
        });
    }

    fn replace_dependency(&mut self, to_replace: &String, value: String) {
        if let Some(index) = self
            .dependencies
            .iter()
            .position(|dependency| dependency == to_replace)
        {
            self.dependencies.remove(index);
            self.dependencies.push(value);
        }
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

    fn get_midpoint(&self) -> Option<String> {
        return Some(self.midpoint.clone());
    }

    fn replace_dependency(&mut self, to_replace: &String, value: String) {
        if let Some(index) = self
            .dependencies
            .iter()
            .position(|dependency| dependency == to_replace)
        {
            self.dependencies.remove(index);
            self.dependencies.push(value);
        } else if &self.midpoint == to_replace {
            self.midpoint = value;
        }
    }
}

impl PartialEq for dyn Equation {
    fn eq(&self, other: &Self) -> bool {
        let self_type = self.get_type();

        if self_type != other.get_type() {
            return false;
        }

        let self_dependencies = self.get_dependencies();
        let other_dependencies = other.get_dependencies();

        if self_type == EquationType::BETWEEN {
            assert_eq!(self_dependencies.len(), 2);
            assert_eq!(other_dependencies.len(), 2);

            let mut similair_deps = 0;

            for dependency in other_dependencies {
                if self_dependencies.contains(dependency) {
                    similair_deps += 1;
                }
            }

            if self.get_midpoint().unwrap() == other.get_midpoint().unwrap() {
                similair_deps += 1;
            }

            return similair_deps >= 2;
        } else if self_type == EquationType::AT {
            return self.solve(Vec::new()) == other.solve(Vec::new());
        } else if self_type == EquationType::FROM {
            assert_eq!(self_dependencies.len(), 1);
            assert_eq!(other_dependencies.len(), 1);

            if self_dependencies[0] != other_dependencies[0] {
                return false;
            }

            return self.get_offset().unwrap() == other.get_offset().unwrap();
        }

        return false;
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
    let mut equations: HashMap<String, Vec<Box<dyn Equation>>> = HashMap::new();
    let mut to_add: HashMap<String, Vec<Box<dyn Equation>>> = HashMap::new();
    let mut to_replace: HashMap<String, String> = HashMap::new();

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
                .push(Box::new(FromEquation {
                    x_diff: coordinate.x,
                    y_diff: coordinate.y,
                    dependencies: vec![b.to_string()],
                }));

            equations
                .entry(b.to_string())
                .or_insert(Vec::new())
                .push(Box::new(FromEquation {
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
                .push(Box::new(BetweenEquation {
                    midpoint: mid.to_string(),
                    dependencies: vec![a.to_string(), b.to_string()],
                }));
        } else {
            let point = tokens[0];
            let coordinate_str = tokens[num_tokens - 1];
            let coordinate = process_coordinate_str(coordinate_str, false);

            equations
                .entry(point.to_string())
                .or_insert(Vec::new())
                .push(Box::new(AtEquation {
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
        for a in equations.keys() {
            let a_equations = &equations[a];

            for b in equations.keys() {
                let b_equations = &equations[b];

                if a == b {
                    continue;
                }

                for equation_a in a_equations {
                    let dependencies_a = equation_a.get_dependencies();

                    for equation_b in b_equations {
                        let dependencies_b = equation_b.get_dependencies();

                        if equation_a.get_type() == EquationType::BETWEEN
                            && equation_b.get_type() == EquationType::BETWEEN
                        {
                            if equation_a != equation_b {
                                continue;
                            }

                            let midpoint_a = equation_a.get_midpoint().unwrap();
                            let midpoint_b = equation_b.get_midpoint().unwrap();
                            let mut mutuals: Vec<&String> = Vec::new();

                            for dep_a in dependencies_a {
                                for dep_b in dependencies_b {
                                    if dep_a == dep_b {
                                        mutuals.push(dep_a);
                                    }
                                }
                            }

                            let other_a = dependencies_a.iter().find(|dep| *dep != mutuals[0]);
                            let other_b = dependencies_b.iter().find(|dep| *dep != mutuals[0]);

                            if other_a == None || other_b == None {
                                continue;
                            }

                            let other_a = other_a.unwrap();
                            let other_b = other_b.unwrap();

                            if midpoint_a == midpoint_b && mutuals.len() == 1 {
                                // println!("toreplace1");
                                if other_a == target {
                                    to_replace.insert(other_b.to_string(), other_a.to_string());
                                } else {
                                    to_replace.insert(other_b.to_string(), other_a.to_string());
                                }
                            } else if midpoint_a != midpoint_b && mutuals.len() == 2 {
                                // println!("toreplace2");
                                if midpoint_a == target {
                                    to_replace
                                        .insert(midpoint_b.to_string(), midpoint_a.to_string());
                                } else {
                                    to_replace
                                        .insert(midpoint_a.to_string(), midpoint_b.to_string());
                                }
                            }
                        } else if equation_a.get_type() == EquationType::FROM
                            && equation_b.get_type() == EquationType::FROM
                        {
                            assert_eq!(dependencies_a.len(), 1);
                            assert_eq!(dependencies_b.len(), 1);

                            let dep_a = dependencies_a[0].to_string();
                            let dep_b = dependencies_b[0].to_string();

                            if &dep_a == a || &dep_b == b {
                                continue;
                            }

                            if a == &dep_b && b == &dep_a {
                                continue;
                            }

                            let mut replace_a: Option<&String> = None;
                            let mut replace_b: Option<&String> = None;

                            if dep_b == dep_a {
                                // println!("1");
                                replace_a = Some(a);
                                replace_b = Some(b);
                            } else if a == &dep_b {
                                // println!("2");
                                //println!("{a}, {dep_a} | {b} {dep_b}");
                                replace_a = Some(b);
                                replace_b = Some(&dep_a);
                            } else if b == &dep_a {
                                // println!("3");
                                replace_a = Some(a);
                                replace_b = Some(&dep_b);
                            }

                            if let Some(replace_a) = replace_a
                                && let Some(replace_b) = replace_b
                            {
                                // println!("toreplace3 for {replace_a} and {replace_b}");
                                if replace_a == target {
                                    to_replace.insert(replace_b.to_string(), replace_a.to_string());
                                } else {
                                    to_replace.insert(replace_a.to_string(), replace_b.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }

        for (current, current_equations) in &equations {
            let current_solved = coordinates.contains_key(current);

            for i in 0..current_equations.len() {
                let equation_a = &current_equations[i];

                for j in i + 1..current_equations.len() {
                    let equation_b = &current_equations[j];
                    let dependencies_a = equation_a.get_dependencies();
                    let dependencies_b = equation_b.get_dependencies();

                    if equation_a.get_type() == EquationType::BETWEEN
                        && equation_b.get_type() == EquationType::BETWEEN
                    {
                        assert_eq!(equation_a.get_midpoint().unwrap(), current.clone());
                        assert_eq!(equation_b.get_midpoint().unwrap(), current.clone());

                        let mut mutuals: Vec<&String> = Vec::new();

                        for dep_a in dependencies_a {
                            for dep_b in dependencies_b {
                                if dep_a == dep_b {
                                    mutuals.push(dep_a);
                                }
                            }
                        }

                        if mutuals.len() != 1 {
                            continue;
                        }

                        let other_a = dependencies_a
                            .iter()
                            .find(|dep| *dep != mutuals[0])
                            .unwrap();
                        let other_b = dependencies_b
                            .iter()
                            .find(|dep| *dep != mutuals[0])
                            .unwrap();

                        println!("toreplace1");
                        if other_a == target {
                            to_replace.insert(other_b.to_string(), other_a.to_string());
                        } else {
                            to_replace.insert(other_b.to_string(), other_a.to_string());
                        }
                    } else if equation_a.get_type() == EquationType::FROM
                        && equation_b.get_type() == EquationType::FROM
                    {
                        assert_eq!(dependencies_a.len(), 1);
                        assert_eq!(dependencies_b.len(), 1);

                        let dep_a = dependencies_a[0].to_string();
                        let dep_b = dependencies_b[0].to_string();

                        if equation_a == equation_b && dep_a != dep_b {
                            if dep_a == target {
                                to_replace.insert(dep_b, dep_a);
                            } else {
                                to_replace.insert(dep_a, dep_b);
                            }
                        }
                    }
                }
            }

            //println!("{current}");
            for equation in current_equations {
                if !current_solved && equation.get_type() == EquationType::AT {
                    coordinates.insert(current.to_string(), equation.solve(Vec::new()));
                    println!("AT was not inserted. {current}");
                }

                let dependencies = equation.get_dependencies();
                let mut all_solved = true;

                if !current_solved {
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
                        println!("Solved (1) {current} as {coordinate}");
                        break;
                    }
                }

                if equation.get_type() == EquationType::BETWEEN {
                    assert_eq!(dependencies.len(), 2);

                    let a = &dependencies[0];
                    let b = &dependencies[1];
                    let a_solved = coordinates.contains_key(a);
                    let b_solved = coordinates.contains_key(b);

                    let empty: Vec<Box<dyn Equation>> = Vec::new();
                    let a_equations = equations.get(a).unwrap_or(&empty);
                    let b_equations = equations.get(b).unwrap_or(&empty);

                    if a_solved && b_solved {
                        continue;
                    }

                    if !current_solved {
                        if let Some(a_from_b) = a_equations.iter().find(|eq| eq.only_dependency(b))
                        {
                            let offset = a_from_b.get_offset().unwrap();

                            to_add
                                .entry(current.to_string())
                                .or_insert(Vec::new())
                                .push(Box::new(FromEquation {
                                    x_diff: (offset.x / 2) * -1,
                                    y_diff: (offset.y / 2) * -1,
                                    dependencies: vec![b.to_string()],
                                }));

                            to_add
                                .entry(current.to_string())
                                .or_insert(Vec::new())
                                .push(Box::new(FromEquation {
                                    x_diff: offset.x / 2,
                                    y_diff: offset.y / 2,
                                    dependencies: vec![a.to_string()],
                                }));
                            /*
                            let coordinate = inverse_from_offset(
                                current_coordinates,
                                Coordinate2D {
                                    x: offset.x / 2,
                                    y: offset.y / 2,
                                },
                            );
                            */
                            //coordinates.insert(b.to_string(), coordinate);
                            //println!("Solved for (4) {b}");
                        } else if let Some(b_from_a) =
                            b_equations.iter().find(|eq| eq.only_dependency(a))
                        {
                            let offset = b_from_a.get_offset().unwrap();
                            to_add
                                .entry(current.to_string())
                                .or_insert(Vec::new())
                                .push(Box::new(FromEquation {
                                    x_diff: offset.x / 2,
                                    y_diff: offset.y / 2,
                                    dependencies: vec![b.to_string()],
                                }));

                            to_add
                                .entry(current.to_string())
                                .or_insert(Vec::new())
                                .push(Box::new(FromEquation {
                                    x_diff: (offset.x / 2) * -1,
                                    y_diff: (offset.y / 2) * -1,
                                    dependencies: vec![a.to_string()],
                                }));
                            /*
                            let coordinate = inverse_from_offset(
                                current_coordinates,
                                Coordinate2D {
                                    x: offset.x / 2,
                                    y: offset.y / 2,
                                },
                            );
                            coordinates.insert(b.to_string(), coordinate);
                            println!("Solved for (5) {b}");
                            */
                        }
                    } else {
                        // println!("{current} between {a} {b}");

                        let mut other: Option<String> = None;
                        let mut solved_coordinates: Option<Coordinate2D> = None;
                        let current_coordinates = coordinates[current];

                        if a_solved {
                            println!("{a} has coords");
                            solved_coordinates = Some(coordinates[a]);
                            other = Some(b.to_string());
                        } else if b_solved {
                            println!("{b} has coords");
                            solved_coordinates = Some(coordinates[b]);
                            other = Some(a.to_string());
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

                        if let Some(solved_coordinates) = solved_coordinates
                            && let Some(other) = &other
                        {
                            let other_coordinates =
                                inverse_point(current_coordinates, solved_coordinates);
                            println!("Solved (2) {other}");
                            coordinates.insert(other.to_string(), other_coordinates);
                        }

                        let mut shared_dep_equation: Option<&Box<dyn Equation>> = None;

                        if let Some(a_shared_dep) = a_equations.iter().find(|equation| {
                            equation.only_dependency(b) && equation.get_type() == EquationType::FROM
                        }) {
                            shared_dep_equation = Some(a_shared_dep);
                            other = Some(b.to_string());
                        } else if let Some(b_shared_dep) = b_equations.iter().find(|equation| {
                            equation.only_dependency(a) && equation.get_type() == EquationType::FROM
                        }) {
                            shared_dep_equation = Some(b_shared_dep);
                            other = Some(a.to_string());
                        }

                        if let Some(shared_dep_equation) = shared_dep_equation
                            && let Some(other) = other
                        {
                            let offset = shared_dep_equation.get_offset().unwrap();
                            let other_coordinates =
                                inverse_from_offset(current_coordinates, offset);
                            println!("Solved (3) {other} as {other_coordinates}");
                            coordinates.insert(other, other_coordinates);
                        }
                    }
                }
            }
        }

        for (key, key_equations) in to_add.drain() {
            for equation in key_equations {
                if equations
                    .entry(key.to_string())
                    .or_insert(Vec::new())
                    .contains(&equation)
                {
                    continue;
                }

                equations
                    .entry(key.to_string())
                    .or_insert(Vec::new())
                    .push(equation);
            }
        }

        // REPLACE
        if let Some(replacing) = to_replace.keys().next() {
            let value = &to_replace[replacing];
            println!("Replacing {replacing} with {value}");

            for current_equations in equations.values_mut() {
                for equation in current_equations.iter_mut() {
                    equation.replace_dependency(replacing, value.to_string());
                }
            }

            if let Some(replacing_equations) = equations.remove(replacing) {
                equations
                    .entry(value.to_string())
                    .or_insert(Vec::new())
                    .extend(replacing_equations);
            }

            to_replace.clear()
        }
    }

    let coordinate = coordinates[target];
    let result = format!("{},{}", coordinate.x, coordinate.y);

    return result;
}
