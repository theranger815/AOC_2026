//use std::env;
use std::fs;

//Establish Structs
#[derive(Copy, Clone)]
struct HitStruct(usize, usize);

fn mergesort(unsorted_vector: &mut Vec<HitStruct>, mut low: usize, length: usize) {
    let mut new_low: usize = (length / 2) + low;
    let edge: usize = low + length;

    if length > 2 {
        /* First half */
        mergesort(unsorted_vector, low, new_low - low);
        /* Second half */
        mergesort(unsorted_vector, new_low, (length) + low - new_low);

        //At the end of this you should have two sorted slices

        let mut temp: HitStruct;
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

            if unsorted_vector[n + low].0 >= unsorted_vector[new_low].0 {
                //keep track of stored value if it needs to be moved
                temp = unsorted_vector[new_low];
                unsorted_vector.copy_within(low + n..new_low, low + n + 1);
                unsorted_vector[n + low] = temp;
                low += 1;
                new_low += 1;
            } else {
                n += 1;
            }
        }
    } else if length == 2 && unsorted_vector[low].0 > unsorted_vector[low + 1].0 {
        unsorted_vector.swap(low, low + 1);
        // Debug: Demonstrates swapping for manual checking
        // println!("{} and {} swapped", low, low + 1);
    }
}

fn main() {
    let file_path = "./AOCinput";
    let contents = fs::read_to_string(file_path).expect("File Path {file_path} does not exist");
    let length: usize;
    let mut input_number: Vec<HitStruct> = Vec::new();
    let mut hit_counts: Vec<HitStruct> = Vec::new();
    let result_most_common: u64;

    let result_least_common: u64;
    for line in (contents).lines() {
        match line.parse::<usize>() {
            Ok(number) => input_number.push(HitStruct(number, 0)),
            Err(error) => println!("Failed to parse {}\n Error is {}", line, error),
        };
    }
    length = input_number.len();

    // Sort vector

    mergesort(&mut input_number, 0, length);

    let mut unique: usize = 0;
    for HitStruct(number, _) in input_number.iter() {
        if unique != *number {
            unique = *number;
            hit_counts.push(HitStruct(1, *number))
        } else {
            if let Some(last) = hit_counts.last_mut() {
                last.0 += 1
            }; // += 1
        };
        // print!("{} \n", number.0);
    }
    let length = hit_counts.len();
    mergesort(&mut hit_counts, 0, length);
    for HitStruct(count, number) in hit_counts.iter() {
        println!("count {}, number is {}", count, number);
    }
    // println!("Debug: Length of unsorted_vector is {}", input_number.len());

    // Calculate results
    result_most_common = (hit_counts[length - 1].1 as u64)
        * (hit_counts[length - 2].1 as u64)
        * (hit_counts[length - 3].1 as u64);

    result_least_common =
        (hit_counts[0].1 as u64) * (hit_counts[1].1 as u64) * (hit_counts[2].1 as u64);

    println!(
        "Final most common value is {}\nFinal least common value is {}",
        result_most_common, result_least_common
    );
}
