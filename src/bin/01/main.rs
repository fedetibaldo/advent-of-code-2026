use std::collections::HashMap;
use std::path::Path;
use std::{fs, println};

fn main() {
    let input_path = Path::new(file!()).parent().unwrap().join("input.txt");

    let contents = fs::read_to_string(input_path).expect("Should have been able to read the file");

    let mut input_count: HashMap<i32, i32> = HashMap::new();

    let mut discovery_order: Vec<i32> = Vec::new();

    for input_line in contents.split_whitespace() {
        let input = input_line
            .parse::<i32>()
            .expect("Should have been able to parse input line");
        let count = *input_count.get(&input).unwrap_or(&0);
        if count == 0 {
            discovery_order.push(input);
        }
        input_count.insert(input, count + 1);
    }

    let mut top_entries = [(-1, 0), (-1, 0), (-1, 0)];

    for key in discovery_order.iter() {
        let count = *input_count.get(&key).unwrap_or(&0);
        for idx in 0..=top_entries.len() {
            let top_entry = top_entries.get(idx).unwrap_or(&(-1, i32::MAX));
            if count <= top_entry.1 {
                if idx > 0 {
                    for shift_idx in 0..(idx - 1) {
                        top_entries[shift_idx] = top_entries[shift_idx + 1];
                    }
                    top_entries[idx - 1] = (*key, count);
                }
                break;
            }
        }
    }

    println!("({} {})", top_entries[0].0, top_entries[0].1);
    println!("({} {})", top_entries[1].0, top_entries[1].1);
    println!("({} {})", top_entries[2].0, top_entries[2].1);

    let part_one_result = top_entries.iter().fold(1, |acc, item| acc * item.0);

    println!("{}", part_one_result);

    let mut bottom_entries = [(-1, i32::MAX), (-1, i32::MAX), (-1, i32::MAX)];

    for key in discovery_order.iter() {
        let count = *input_count.get(&key).unwrap_or(&0);
        for idx in 0..=bottom_entries.len() {
            let bottom_entry = bottom_entries.get(idx).unwrap_or(&(-1, i32::MIN));
            if count >= bottom_entry.1 {
                if idx > 0 {
                    for shift_idx in 0..(idx - 1) {
                        bottom_entries[shift_idx] = bottom_entries[shift_idx + 1];
                    }
                    bottom_entries[idx - 1] = (*key, count);
                }
                break;
            }
        }
    }

    println!("({} {})", bottom_entries[0].0, bottom_entries[0].1);
    println!("({} {})", bottom_entries[1].0, bottom_entries[1].1);
    println!("({} {})", bottom_entries[2].0, bottom_entries[2].1);

    let part_two_result = bottom_entries.iter().fold(1, |acc, item| acc * item.0);

    println!("{}", part_two_result);
}
