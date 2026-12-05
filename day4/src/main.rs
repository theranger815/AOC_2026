use std::env;
use std::fs;
// use std::slice::Iter;
// use std::string;
// #[derive(Debug, Clone, Copy)]
// struct CartesianIterator {
//     x: usize,
//     y: usize,
// }
// fn create_cartesian_iterator(
//     iterator_1: impl Iterator<Item = usize>,
//     iterator_2: impl Iterator<Item = usize>,
// ) -> impl Iterator<Item = CartesianIterator> {
//     let mut cartesian_vector: Vec<CartesianIterator> = Vec::new();
//     // let iter_1: Vec<usize> = iterator_1.collect();
//     let iter_2: Vec<usize> = iterator_2.collect();
//     for y in iterator_1 {
//         for x in &iter_2 {
//             cartesian_vector.push(CartesianIterator { x: *x, y: y });
//         }
//     }
//     cartesian_vector.into_iter()
// }
//
//
// pattern_str must be at least length 1
fn pattern_builder(pattern_str: &str, length: usize) -> String {
    let mut output: String = String::new();
    //Start pattern with first byte
    if let Some(char) = pattern_str.chars().nth(0) {
        output.push(char);
    }

    while output.len() < length {
        if let Some(char) = pattern_str.chars().nth(output.len() % pattern_str.len()) {
            output.push(char);
        }
        // output.push(pattern_str.chars().nth();
    }

    output
}
fn pattern_checker(pattern_to_check: &str, check_string: &str) -> (bool, String) {
    let mut possible_pattern_perm = pattern_to_check.to_string();
    let mut output: bool = false; // Automatically asume false 

    for (indice, character_in_string) in check_string.char_indices() {
        //buiilt this into a Vec<char> because this is easier to indice
        let built_pattern: Vec<char> = pattern_builder(&possible_pattern_perm, check_string.len())
            .chars()
            .collect();

        match character_in_string {
            //if the pattern and string to check matcch, continue to next char
            character if character == (built_pattern[indice]) => (),
            //If the character we are checking is a ?, it does not matter and continue to next char
            '?' => (),
            //If the character we are checking matches to a ? in the built pattern, change that
            //specific indice in the pattern to the character and continue to next char
            character if built_pattern[indice] == '?' => {
                let range = (indice % possible_pattern_perm.len())
                    ..((indice % possible_pattern_perm.len()) + 1);
                possible_pattern_perm.replace_range(range, &character.to_string());
            }
            //If we have any other possible scenario, we should break out of loop at return false
            _ => break,
        }
        if indice == check_string.len() - 1 {
            output = true;
        }
    }

    (output, possible_pattern_perm)
}
fn create_unoptimized_solution(line_input: &str) -> String {
    // let mut indice: usize = 0;
    let mut unoptimized_solution: String = "".to_string();
    let temp: String;
    let mut char_iter = line_input.chars().rev();
    //Go through list backwards to trim excess ?? which should not matter to produce an uptomized_solution
    for (i, character) in (&mut char_iter).enumerate() {
        if character == '?' && i < (line_input.len() - 1) {
            continue;
        } else if i == line_input.len() - 1 {
            unoptimized_solution.push(character);
            break;
        }
        temp = char_iter.rev().collect();
        unoptimized_solution.push(character);
        unoptimized_solution.insert_str(0, &temp);
        break;
    }

    // println!("DEBUG: unoptimized_solution is \"{}\"")
    unoptimized_solution
    //At this point we should have an ideally smaller unoptimized_solution
}
fn create_optimized_solution(line_input: &str) -> String {
    let unoptimized_solution: String = create_unoptimized_solution(line_input);
    let mut optimized_solution: String = "".to_string();

    // println!("Debug: line is {}", line_input);

    // println!(
    //     "DEBUG: unoptimized_solution is \"{}\"",
    //     unoptimized_solution
    // );

    //Case check, if unoptimized_solution is already optimized if length is 1
    if unoptimized_solution.len() == 1 {
        optimized_solution.push_str(&unoptimized_solution);
        return optimized_solution;
    };

    let mut pattern_len: usize = 1;
    while pattern_len < unoptimized_solution.len() {
        let (pattern, string_to_check) = unoptimized_solution.split_at(pattern_len);

        let (solution_check, possible_solution) = pattern_checker(pattern, string_to_check);
        if solution_check {
            optimized_solution.push_str(&possible_solution);
            return optimized_solution;
        }
        pattern_len += 1;
    }

    unoptimized_solution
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
    let mut instruction_count: usize = 0;
    let mut solutions: Vec<String> = vec!["Debug".to_string(); 1];
    let mut biginput = String::new(); //big string for part 2, not used during part 1 

    /* part 1 logic*/
    for line in input_vectors.iter() {
        // let len = line.len();
        biginput.push_str(line);
        let output_solution: String = create_optimized_solution(line);
        instruction_count += output_solution.len();

        // println!("Debug: pattern is {}\n", output_solution);

        solutions.push(output_solution);
    }

    println!("Part 1 solution is {}", instruction_count);

    //Part two begins here
    println!("Debug: input length is {}", biginput.len());
    let output_solution: String = create_optimized_solution(&biginput);
    println!("Debug: pattern is {}\n", output_solution);
    println!("Part 2 solution is {}", output_solution.len());
}
