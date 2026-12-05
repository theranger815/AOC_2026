// use core::num;
use regex::Regex;
use std::env;
// use std::fmt;
use std::fs;

use std::collections::HashSet;
mod mergesort;
macro_rules! debug_println {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        {
            println!($($arg)*);
        }
    };
}

#[derive(Debug, Clone, Copy)]
struct CartesianIterator {
    x: usize,
    y: usize,
    z: usize,
}

//#[derive(Debug, Clone, Copy)]
#[derive(Hash, PartialEq, Eq)]
struct SolutionPerm {
    current: usize,
    button: usize,
}

fn perform_buttons_to_solution(
    buttons_vec: &[String],
    solution: usize,
    solution_set: &mut Vec<usize>,
    solution_hashset: &mut HashSet<usize>,
    solution_perm_hashset: &mut HashSet<SolutionPerm>,
) {
    for but_num in 0..buttons_vec.len() {
        let button = &buttons_vec[but_num];
        let solution_perm = SolutionPerm {
            current: solution,
            button: but_num,
        };
        if solution_perm_hashset.insert(solution_perm) {
            //If it is a unique solution, perform stuff :)
            let solution_new = match_button_part2(button, solution);
            if solution_hashset.insert(solution_new) {
                solution_set.push(solution_new);
            }
        }
    }
}

//avoids nested for loops in main code
fn create_cubic_cartesian_iterator(side_length: usize) -> impl Iterator<Item = CartesianIterator> {
    let mut cartesian_vectors: Vec<CartesianIterator> = Vec::new();
    // let iter_1: Vec<usize> = iterator_1.collect();
    for z in 0..side_length {
        for y in 0..side_length {
            for x in 0..side_length {
                // if x != y && y != z {
                // Custom logic here ensures only unique combinations, nvm we don't care about uniqueness
                cartesian_vectors.push(CartesianIterator { x: x, y: y, z: z });
                // }
            }
        }
    }
    cartesian_vectors.into_iter()
}

fn replace_num(current_number: usize, number_to_change: &str) -> usize {
    let (num1, num2) = number_to_change.split_once("->").unwrap();
    let current_num_to_string: String = current_number.to_string();

    let new_num = current_num_to_string.replace(num1, num2);
    new_num.parse::<usize>().unwrap()
} // [a->b]
fn oct_num(current_number: usize) -> usize {
    format!("{:o}", current_number).parse().unwrap()
} // [oct]
fn bksp(current_number: usize) -> usize {
    let mut current_num_to_string: String = current_number.to_string();
    if current_num_to_string.len() == 1 {
        return 0;
    };
    current_num_to_string.pop();
    current_num_to_string.parse::<usize>().unwrap()
} // bksp

fn match_button_part1(button_input: &str, current_number: usize) -> usize {
    let re_replace = Regex::new(r"[0-9]+->[0-9]+").unwrap();
    let re_oct = Regex::new(r"oct").unwrap();
    //
    let re_mult = Regex::new(r"\*").unwrap();

    let re_bksp = Regex::new(r"bksp").unwrap();
    let re_div = Regex::new(r"/").unwrap();

    match button_input {
        input if re_replace.is_match(input) => {
            replace_num(current_number, re_replace.find(input).unwrap().as_str())
        }
        input if re_bksp.is_match(input) => bksp(current_number),
        input if re_oct.is_match(input) => oct_num(current_number),
        input if re_mult.is_match(input) => {
            // let button_num = 0;
            let re = Regex::new(r"[0-9]+").unwrap();
            //God this spaghetti is ugly
            let button_num = re.find(input).unwrap().as_str().parse::<usize>().unwrap();
            current_number * button_num
        }
        input if re_div.is_match(input) => {
            // let button_num = 0;
            let re = Regex::new(r"[0-9]+").unwrap();
            //God this spaghetti is ugly
            let button_num = re.find(input).unwrap().as_str().parse::<usize>().unwrap();
            current_number / button_num
        }

        // input if re_div.is_match(input) => oct_num(current_number),
        input => {
            let input_chars: Vec<char> = input.chars().collect();
            let input_char = input_chars[1];
            let mut output = current_number.to_string();
            output.push(input_char);
            output.parse().unwrap()
        } // _ => {
          //     debug_println!("Debug: Sam Skyrim");
          //     0
          // }
    }
}
fn match_button_part2(button_input: &str, current_number: usize) -> usize {
    let re_replace = Regex::new(r"[0-9]+->[0-9]+").unwrap();
    let re_oct = Regex::new(r"oct").unwrap();
    //
    let re_mult = Regex::new(r"\*").unwrap();

    let re_bksp = Regex::new(r"bksp").unwrap();
    let re_div = Regex::new(r"/").unwrap();

    match button_input {
        input if re_replace.is_match(input) => {
            replace_num(current_number, re_replace.find(input).unwrap().as_str())
        }
        input if re_bksp.is_match(input) => bksp(current_number),
        input if re_oct.is_match(input) => {
            let result = oct_num(current_number);
            if result.to_string().len() > 4 {
                return current_number;
            }
            result
        }
        input if re_mult.is_match(input) => {
            // let button_num = 0;
            let re = Regex::new(r"[0-9]+").unwrap();
            //God this spaghetti is ugly
            let button_num = re.find(input).unwrap().as_str().parse::<usize>().unwrap();
            let result = current_number * button_num;
            if result.to_string().len() > 4 {
                return current_number;
            }
            result
        }
        input if re_div.is_match(input) => {
            // let button_num = 0;
            let re = Regex::new(r"[0-9]+").unwrap();
            //God this spaghetti is ugly
            let button_num = re.find(input).unwrap().as_str().parse::<usize>().unwrap();
            current_number / button_num
        }

        // input if re_div.is_match(input) => oct_num(current_number),
        input => {
            let input_chars: Vec<char> = input.chars().collect();
            let input_char = input_chars[1];
            let mut output = current_number.to_string();
            if output.len() < 4 {
                output.push(input_char);
            }
            output.parse().unwrap()
        } // _ => {
          //     debug_println!("Debug: Sam Skyrim");
          //     0
          // }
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
        for line in input.split_whitespace() {
            if !line.is_empty() {
                input_vectors.push(String::from(line))
            }
        }
    } else {
        panic!("Debug: {} does not exist", filename)
    };

    #[cfg(debug_assertions)]
    {
        for line in &input_vectors {
            debug_println!("button is {}", line);
        }
    }
    let mut seen_hashset = HashSet::new();
    let mut solution_vector: Vec<usize> = Vec::new();
    // let mut current_num = 0;
    for unique_iter in create_cubic_cartesian_iterator(input_vectors.len()) {
        let mut current_num = 0;
        let button_1 = &input_vectors[unique_iter.x];
        let button_2 = &input_vectors[unique_iter.y];
        let button_3 = &input_vectors[unique_iter.z];
        current_num = match_button_part1(button_1, current_num);
        current_num = match_button_part1(button_2, current_num);
        current_num = match_button_part1(button_3, current_num);
        if seen_hashset.insert(current_num) {
            solution_vector.push(current_num);
        }
        debug_println!(
            "After buttons {},{},{} current num is {}",
            button_1,
            button_2,
            button_3,
            current_num
        );
    }
    let mut part_1_solution: usize = 0;
    for num in &solution_vector {
        debug_println!("{}", num);
        part_1_solution += num;
    }
    println!("Final part 1 solution is {}", part_1_solution);

    seen_hashset.clear();
    let mut solution_perm_hashset: HashSet<SolutionPerm> = HashSet::new();
    solution_vector.clear();
    solution_vector.push(0);
    let mut n = solution_vector.len();
    let mut current_len: usize = 0;
    while n != current_len {
        current_len = solution_vector.len();
        for num in solution_vector.clone() {
            perform_buttons_to_solution(
                &input_vectors,
                num,
                &mut solution_vector,
                &mut seen_hashset,
                &mut solution_perm_hashset,
            );
        }
        n = solution_vector.len();
        println!("set len is {}", n);
    }
    let mut part_2_solution = 0;
    for num in &solution_vector {
        debug_println!("{}", num);
        part_2_solution += num;
    }

    println!("Final part 2 solution is {}", part_2_solution);
}
