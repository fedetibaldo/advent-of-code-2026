use core::panic;
use std::{fs, path::Path, println};

fn main() {
    let input_path = Path::new(file!()).parent().unwrap().join("input.txt");

    let contents = fs::read_to_string(input_path).expect("Should have been able to read the file");

    println!("{}", count_squares(&contents, false));
    println!("{}", count_squares(&contents, true));
}

fn count_squares(input: &String, allow_diagonals: bool) -> i32 {
    let mut verified_count = 0;

    let mut origins: Vec<(i32, i32)> = Vec::new();
    let mut couples_to_verify: Vec<((i32, i32), (i32, i32))> = Vec::new();
    let mut singles_to_verify: Vec<(i32, i32)> = Vec::new();

    let mut width = None;
    for (row, line) in (0..).zip(input.split_whitespace()) {
        let mut last_col = 0;
        for (col, char) in (0..).zip(line.chars()) {
            last_col = col;

            let coord = (row, col);

            singles_to_verify.retain(|vertex| {
                if tuples_match(vertex, &coord) {
                    if char == '#' {
                        verified_count += 1;
                    }
                    false
                } else {
                    vertex.0 >= row
                }
            });

            couples_to_verify.retain(|(vertex_c, vertex_d)| {
                if tuples_match(vertex_c, &coord) {
                    if char == '#' {
                        singles_to_verify.push(*vertex_d);
                    }
                    false
                } else if tuples_match(vertex_d, &coord) {
                    if char == '#' {
                        singles_to_verify.push(*vertex_c);
                    }
                    false
                } else {
                    vertex_c.0 >= row && vertex_d.0 >= row
                }
            });

            if char == '#' {
                for origin in origins.iter() {
                    let row_diff = row - origin.0;
                    let col_diff = col - origin.1;

                    let col_diff_sign = col_diff.signum();
                    let angle = if row_diff == 0 {
                        None
                    } else {
                        Some(col_diff as f64 / row_diff as f64)
                    };

                    if angle.is_none()
                        || allow_diagonals
                            && ((col_diff_sign == -1 && angle.is_some_and(|a| a <= -1.0))
                                || (col_diff_sign == 1 && angle.is_some_and(|a| a > 1.0)))
                    {
                        let offset = (col_diff.abs(), -row_diff * col_diff_sign);
                        let vertex_c = add_tuple(origin, &offset);
                        let vertex_d = add_tuple(&(row, col), &offset);

                        if vertex_c.1 >= 0
                            && vertex_d.1 >= 0
                            && (width.is_none()
                                || width.is_some_and(|w| vertex_c.1 <= w && vertex_d.1 <= w))
                        {
                            couples_to_verify.push((vertex_c, vertex_d));
                        }
                    }
                }

                origins.push((row, col));
            }
        }

        if width.is_none() {
            width = Some(last_col);
        } else if width.is_some_and(|w| w < last_col) {
            panic!("Row length should stay constant");
        }
    }

    return verified_count;
}

fn add_tuple(a: &(i32, i32), b: &(i32, i32)) -> (i32, i32) {
    return (a.0 + b.0, a.1 + b.1);
}

fn tuples_match(a: &(i32, i32), b: &(i32, i32)) -> bool {
    return a.0 == b.0 && a.1 == b.1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let examples_of_1 = [
            "#...#
			 .....
			 .....
			 .....
			 #...#",
            ".#...
			 ....#
			 .....
			 #....
			 ...#.",
            "..#..
			 .....
			 #...#
			 .....
			 ..#..",
            "....#..
			 .......
			 #......
			 .......
			 ......#
			 .......
			 ..#....",
        ];

        for example_of_1 in examples_of_1 {
            assert_eq!(count_squares(&example_of_1.to_string(), true), 1);
        }
    }
}
