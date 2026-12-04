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
    // let index_char: char;
    // let iter_chars: str::Chars<'_>; //: Chars<'_>;

    let iter_chars = vec_square[desired_point.y_coord].chars();
    iter_chars.collect::<Vec<char>>()[desired_point.x_coord]
    // DEBUG print statement showing determined char
    // println!("Debug: Char determined is {}", index_char);
    // return index_char;
}

fn calculate_squares_from_point(
    vec_square: &Vec<String>,
    point: &Coordinate,
    max_square_size: usize,
    squarecount: &mut usize,
) {
    //Check if our original point is even a '#'
    if return_char_at_xy(vec_square, point) == '.' {
        return;
    }
    //Check if we exhausted squares
    if max_square_size > 2 {
        calculate_squares_from_point(vec_square, point, max_square_size - 1, squarecount);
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
        *squarecount += 1;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        panic!("No filename CLI given");
    };
    let filename = &args[1];
    let mut input_vectors: Vec<String> = Vec::new();

    //Read output
    if let Ok(input) = fs::read_to_string(filename) {
        for line in input.lines() {
            if !line.is_empty() {
                input_vectors.push(String::from(line))
            }
        }
    } else {
        panic!("Debug: {} does not exist", filename)
    };
    let square_max_height = input_vectors.len();
    let mut square_num: usize = 0;
    // for line in input_vectors.iter() {
    // println!("Debug: line length is {}", line.len());
    // }

    //Debug check on return_char_at_xy function
    // return_char_at_xy(input_vectors, Coordinate { x: (0), y: (0) });
    let mut x: usize = 0;
    let mut y: usize = 0;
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
        );
        x += 1;
    }
    // println!("Debug: number of rows is {}", square_max_height);
    println!("Part 1 solution is {}", square_num);
}
