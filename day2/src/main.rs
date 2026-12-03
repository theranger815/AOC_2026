use std::env;
use std::fs;
use std::thread::current;
// use std::io;
// use std::io::Read;
// use std::path;
// roygbv
// 123456
//
// Struct to store the remaining instructions and directions
struct DirectionStore {
    direction: usize,
    number: usize,
}

fn main() {
    // fs::read()
    let args: Vec<String> = env::args().collect();
    let filename: String = String::from(&args[1]);

    let directions = match fs::read_to_string(&filename) {
        Ok(vec) => vec,
        Err(errcode) => panic!("file: {} panicked with {}", &filename, errcode),
    };
    let length = directions.len();

    let mut directions_coded: Vec<u8> = Vec::with_capacity(length);

    for char in directions.chars() {
        if char == '\n' {
            break;
        }
        match char {
            'r' => directions_coded.push(1),
            'o' => directions_coded.push(2),
            'y' => directions_coded.push(3),
            'g' => directions_coded.push(4),
            'b' => directions_coded.push(5),
            'v' => directions_coded.push(6),
            _ => panic!("Error, invalid char {char}"),
        };

        //Debug print statement
        // println!("Debug: Char is {}", char);
    }

    //Debug encoding print statement

    // println!("Debug: u8 vec is {:?}", directions_coded);
    let mut current_direction: u8 = 1;
    let mut distance: u32 = 0;

    //Establish store of directions for part 2 solutions
    let mut number_of_directions: usize = 0;
    let mut stored_directions: Vec<DirectionStore> = Vec::with_capacity(6);
    //Populate stored_directions with custom struct DirectionStore
    for iter in 1..=6 {
        stored_directions.push(DirectionStore {
            direction: iter,
            number: 0,
        })
    }

    /* First solution for challenge */
    for direction in directions_coded {
        /* Update stored_directions collection with valid number*/
        stored_directions[(direction - 1) as usize].number += 1;
        number_of_directions += 1;
        //PART ONE logic

        match direction {
            direction if direction > current_direction => {
                distance += (direction - current_direction) as u32
            }
            direction if direction <= current_direction => {
                distance += (6 + direction - current_direction) as u32
            }
            _ => panic!("Debug: Should never reach this segment"),
        }
        current_direction = direction;
    }
    println!("First Total distance solution is {}", distance);

    //Beginning of part 2 solution

    for direction in stored_directions.iter() {
        println!(
            "Debug: direction {} has {} directions stored",
            direction.direction, direction.number
        )
    }

    distance = 0;
    current_direction = 1;

    while number_of_directions > 0 {
        //Check if max distance direction is availalbe
        match current_direction as usize {
            direction if stored_directions[direction - 1].number > 0 => {
                stored_directions[direction - 1].number -= 1;
                distance += 6;
                number_of_directions -= 1;
                continue;
            }
            _ => println!("Debug: reached end of {} values", current_direction),
        }
        for iter in 1..6 {
            let new_direction: u8;
            match current_direction > iter {
                true => new_direction = current_direction - iter,
                false => new_direction = current_direction + (6 - iter),
            }
            /*Check if there is any of a specific direction remaining */
            if stored_directions[(new_direction as usize) - 1].number == 0 {
                continue;
            }
            //Update directions store
            stored_directions[(new_direction as usize) - 1].number -= 1;
            number_of_directions -= 1;
            //Perform logic to determine distance added
            match new_direction {
                new_direction if new_direction > current_direction => {
                    distance += (new_direction - current_direction) as u32
                }
                new_direction if new_direction < current_direction => {
                    distance += (6 + new_direction - current_direction) as u32
                }
                _ => panic!("Debug: Should never reach this segment"),
            }
            current_direction = new_direction;
            break;
        }
    }

    println!("Part 2 solution distance is {}", distance);
    // println!(
    //     "Bytes read {} \n Resulting text: {:?}",
    //     directions.len(),
    //     directions
    // );
}

/* useless file read code */

// let path = path::Path::new(&filename);

// let mut open_file = match fs::File::open(path) {
//     Err(code) => panic!("file {} gave error{}", filename, code),
//     Ok(file) => file,
// };
// let mut buffer = [0; 10];
// let n = open_file.read(&mut buffer);
