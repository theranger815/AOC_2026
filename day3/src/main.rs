use std::env;
use std::fs;
// use std::str;
// use std::io;
/* need 4 # in 4 corners for a square, everything else is a . */

#[derive(Debug, Clone, Copy)]
struct Coordinate {
    x_coord: usize,
    y_coord: usize,
}

/* Assumes a square input, not rectangle*/
fn return_char_at_xy(vec_square: &Vec<String>, desired_point: &Coordinate) -> char {
    let iter_chars = vec_square[desired_point.y_coord].chars();
    iter_chars.collect::<Vec<char>>()[desired_point.x_coord]
}

//Checks the only possible rotation for a specific x at the top of a sub square
fn check_rotation_from_x_in_square(
    vec_square: &Vec<String>,
    point: &Coordinate,
    max_square_size: usize,
    x_to_check: usize, //  specifically x within sub square
    squarecount: &mut usize,
) {
    let new_coord = Coordinate {
        x_coord: point.x_coord + x_to_check,
        y_coord: point.y_coord,
    };
    //easy check to see if we even start looking
    if return_char_at_xy(vec_square, &new_coord) == '.' {
        return;
    }
    let modifier_1: usize = max_square_size - 1 - x_to_check; //4
    let modifier_2: usize = max_square_size - 1 - modifier_1; //2

    let coord2 = Coordinate {
        x_coord: new_coord.x_coord + modifier_1,
        y_coord: new_coord.y_coord + modifier_2,
    };
    let coord3 = Coordinate {
        x_coord: new_coord.x_coord - modifier_2,
        y_coord: new_coord.y_coord + modifier_1,
    };
    let coord4 = Coordinate {
        x_coord: coord3.x_coord + modifier_1,
        y_coord: coord3.y_coord + modifier_2,
    };
    if (return_char_at_xy(vec_square, &coord2) == '#')
        && (return_char_at_xy(vec_square, &coord3) == '#')
        && (return_char_at_xy(vec_square, &coord4) == '#')
    {
        *squarecount += 1;
    }
}

fn calculate_squares_from_point(
    vec_square: &Vec<String>,
    point: &Coordinate,
    max_square_size: usize,
    squarecount: &mut usize,
    part_1_square: &mut usize,
) {
    //Check if we exhausted squares
    if max_square_size > 2 {
        calculate_squares_from_point(
            vec_square,
            point,
            max_square_size - 1,
            squarecount,
            part_1_square,
        );
        //Check for rotations after we exhaust squares
        for x_candidate in 1..(max_square_size - 1) {
            check_rotation_from_x_in_square(
                vec_square,
                point,
                max_square_size,
                x_candidate,
                squarecount,
            );
        }
    }
    //Check if our original point is even a '#'
    if return_char_at_xy(vec_square, point) == '.' {
        return;
    }

    let coord2 = Coordinate {
        x_coord: point.x_coord + max_square_size - 1,
        y_coord: point.y_coord,
    };
    let coord3 = Coordinate {
        x_coord: point.x_coord,
        y_coord: point.y_coord + max_square_size - 1,
    };
    let coord4 = Coordinate {
        x_coord: point.x_coord + max_square_size - 1,
        y_coord: point.y_coord + max_square_size - 1,
    };
    if (return_char_at_xy(vec_square, &coord2) == '#')
        && (return_char_at_xy(vec_square, &coord3) == '#')
        && (return_char_at_xy(vec_square, &coord4) == '#')
    {
        *part_1_square += 1;
        *squarecount += 1;
    }
}

fn main() {
    let mut input_vectors: Vec<String> = Vec::new();

    //Check if CLI args are given
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        panic!("No filename CLI given");
    };

    let filename = &args[1];

    //Read input into Vec<String>
    if let Ok(input) = fs::read_to_string(filename) {
        for line in input.lines() {
            if !line.is_empty() {
                input_vectors.push(String::from(line))
            }
        }
    } else {
        panic!("Debug: {} does not exist", filename)
    };
    //
    //
    //Establish runtime variables
    let square_max_height = input_vectors.len();
    let mut square_num: usize = 0;
    let mut part_1_square_num: usize = 0;
    let mut x: usize = 0;
    let mut y: usize = 0;
    //
    //
    //
    //
    while y < square_max_height - 1 {
        //Evaluate if you need to go to a new line
        if x == square_max_height - 1 {
            x = 0;
            y += 1;
            continue;
        }

        //Assign new coordinate candidate
        let coordinate_candidate = Coordinate {
            x_coord: (x),
            y_coord: (y),
        };
        let small_square_max: usize;
        //Calculate max square height from given x and y
        if x >= y {
            small_square_max = square_max_height - x;
        } else {
            small_square_max = square_max_height - y;
        }
        calculate_squares_from_point(
            &input_vectors,
            &coordinate_candidate,
            small_square_max,
            &mut square_num,
            &mut part_1_square_num,
        );
        x += 1;
    }
    println!(
        "Part 1 solution is {}\nPart 2 solution is {}",
        part_1_square_num, square_num
    );
}
