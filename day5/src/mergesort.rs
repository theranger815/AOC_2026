pub fn mergesort(unsorted_vector: &mut Vec<usize>, mut low: usize, length: usize) {
    let mut new_low: usize = (length / 2) + low;
    let edge: usize = low + length;

    if length > 2 {
        /* First half */
        mergesort(unsorted_vector, low, new_low - low);
        /* Second half */
        mergesort(unsorted_vector, new_low, (length) + low - new_low);

        //At the end of this you should have two sorted slices

        let mut temp: usize;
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
            } else {
                n += 1;
            }
        }
    } else if length == 2 && unsorted_vector[low] > unsorted_vector[low + 1] {
        unsorted_vector.swap(low, low + 1);
        // Debug: Demonstrates swapping for manual checking
        // println!("{} and {} swapped", low, low + 1);
    }
}
