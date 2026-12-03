use std::path::Path;
use std::{fs, println};

fn main() {
    let input_path = Path::new(file!()).parent().unwrap().join("input.txt");

    let contents = fs::read_to_string(input_path).expect("Should have been able to read the file");

    let stops = "roygbv";
    let stop_count = stops.chars().count();

    let mut distance = 0;
    let mut current_stop_idx = 0;

    for char in contents.trim().chars() {
        let stop_idx = stops.find(char).expect("Should be a known stop");
        if stop_idx <= current_stop_idx {
            distance += stop_count - (current_stop_idx - stop_idx);
        } else {
            distance += stop_idx - current_stop_idx;
        }
        current_stop_idx = stop_idx;
    }

    println!("{}", distance);
}
