use std::collections::HashMap;
use std::path::Path;
use std::{fs, println};

fn main() {
    let input_path = Path::new(file!()).parent().unwrap().join("input.txt");

    let contents = fs::read_to_string(input_path).expect("Should have been able to read the file");

    let sequence = contents.trim();

    let distance = compute_distance(sequence);

    println!("{}", distance);

    let mut stop_tallies: HashMap<char, usize> = HashMap::new();

    for char in contents.trim().chars() {
        let stop_tally = stop_tallies.get(&char).unwrap_or(&0);
        stop_tallies.insert(char, *stop_tally + 1);
    }

    let stops_ideal_order = "rvbgyo";

    let mut ideal_sequence: String = "".to_owned();

    for stop in stops_ideal_order.chars() {
        let tally = stop_tallies.get(&stop).unwrap_or(&0);
        ideal_sequence.push_str(&std::iter::repeat(stop).take(*tally).collect::<String>());
    }

    let max_distance = compute_distance(&ideal_sequence);

    println!("{}", max_distance);
}

fn compute_distance(str: &str) -> usize {
    let stops = "roygbv";
    let stop_count = stops.chars().count();

    let mut distance = 0;
    let mut current_stop_idx = 0;

    for char in str.chars() {
        let stop_idx = stops.find(char).expect("Should be a known stop");
        if stop_idx <= current_stop_idx {
            distance += stop_count - (current_stop_idx - stop_idx);
        } else {
            distance += stop_idx - current_stop_idx;
        }
        current_stop_idx = stop_idx;
    }

    return distance;
}
