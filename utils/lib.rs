use std::fs;

pub mod coordinate_2d;
pub mod coordinate_3d;
pub mod coordinate_generic;
pub mod grid_2d;
pub mod network;

pub fn read_input(day: u32, test: bool) -> String {
    let file = if test { "test" } else { "input" };
    let path = format!(
        "{}/inputs/day{day:02}/{}.txt",
        env!("CARGO_MANIFEST_DIR"),
        file
    );
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("Could not read {path}: {e}"))
}
