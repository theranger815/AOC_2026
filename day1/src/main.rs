//use std::env;
use std::fs;
fn mergesort(unsorted_vector: &mut Vec<i32>, mut low: usize, length: usize) {
    let mut new_low: usize = (length / 2) + low;
    let edge: usize = low + length;

    if length > 2 {
        /* First half */
        mergesort(unsorted_vector, low, new_low - low);
        /* Second half */
        mergesort(unsorted_vector, new_low, (length) + low - new_low);

        //At the end of this you should have two sorted slices
        // will return iterators from 0 to length-1
        let mut temp: i32;
        let mut n: usize = 0;
        while n < (length / 2) && new_low != edge {
            // Debug print statement showing slice states
            // println!(
            //     "first slice {}, second slice {} length {}",
            //     n + low,
            //     new_low,
            //     length
            // );

            //Sorting logic

            if unsorted_vector[n + low] >= unsorted_vector[new_low] {
                //keep track of stored value if it needs to be moved
                temp = unsorted_vector[new_low];
                unsorted_vector.copy_within(low + n..new_low, low + n + 1);
                unsorted_vector[n + low] = temp;
                low += 1;
                new_low += 1;
                // break;
            } else {
                n += 1;
            }
        }
    } else if length == 2 && unsorted_vector[low] > unsorted_vector[low + 1] {
        // if unsorted_vector[low as usize] > unsorted_vector[(low + 1) as usize] {
        unsorted_vector.swap(low, low + 1);
        println!("{} and {} swapped", low, low + 1);
    }
}

fn main() {
    let file_path = "./AOCinput";
    let contents = fs::read_to_string(file_path).expect("File Path {file_path} does not exist");
    // let ownedContents = &contents;
    let mut input_number: Vec<i32> = Vec::new();

    for line in (contents).lines() {
        match line.parse::<i32>() {
            Ok(number) => input_number.push(number),
            Err(error) => println!("Failed to parse {}\n Error is {}", line, error),
        };

        //Debug print statement to check parsing
        // println!("line is {}", line.parse::<i32>().unwrap());
    }
    // Sort vector
    let length = input_number.len();
    mergesort(&mut input_number, 0, length);

    for number in input_number.iter() {
        print!("{number } \n");
    }
    println!("Debug: Length of unsorted_vector is {}", input_number.len());
}
