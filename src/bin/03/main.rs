use std::{fs, path::Path, println};

fn main() {
    let input_path = Path::new(file!()).parent().unwrap().join("input.txt");

    let contents = fs::read_to_string(input_path).expect("Should have been able to read the file");

    let mut verified_count = 0;

    // Vertices to be verified. Format is (row, col_c, col_d)
    let mut to_verify: Vec<(usize, usize, usize)> = Vec::new();

    for (row, line) in contents.split_whitespace().enumerate() {
        let mut starting_vertices = Vec::new();
        for (col, char) in line.chars().enumerate() {
            if char == '#' {
                for (row_to_verify, _col_c, col_d) in to_verify.iter() {
                    if *row_to_verify == row && *col_d == col {
                        verified_count += 1;
                    }
                }

                for starting_vertex in starting_vertices.iter() {
                    let distance = col - starting_vertex;
                    let supporting_row = row + distance;
                    to_verify.push((supporting_row, *starting_vertex, col));
                }
                starting_vertices.push(col);
            } else {
                to_verify = to_verify
                    .into_iter()
                    .filter(|(row_to_verify, col_c, col_d)| {
                        *row_to_verify != row || (*col_c != col && *col_d != col)
                    })
                    .collect();
            }
        }
    }

    println!("{}", verified_count);
}
