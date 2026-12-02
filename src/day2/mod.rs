pub fn run_day2(input: String) {
    let pattern: &str = "roygbv";

    // map the input to pattern indices directly
    let input_vec: Vec<usize> = input.chars().map(|c| pattern.find(c).unwrap()).collect();
    let task1_results = calc_dist(0, &input_vec, pattern.len());

    let sorted_input_vec = rearrange_for_max_dist(0, &input_vec, pattern.len());
    let task2_results = calc_dist(0, &sorted_input_vec, pattern.len());

    println!("Task 1 result: {}", task1_results);
    println!("Task 2 result: {}", task2_results);
}

// calculate the total distance based on the starting index, which represents the color
// the robot is starting on
fn calc_dist(start_idx: usize, steps: &[usize], num_colors: usize) -> usize {
    let mut prev = start_idx;
    let mut result = 0;

    for &next in steps {
        result += if next > prev { next - prev } else { num_colors + next - prev };
        prev = next;
    }

    result
}

// sort using buckets based on starting index (starting color)
fn rearrange_for_max_dist(start_idx: usize, input: &[usize], num_colors: usize) -> Vec<usize> {
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); num_colors];

    for &c_idx in input {
        let curr_bucket = (start_idx + num_colors - c_idx) % num_colors;

        buckets[curr_bucket].push(c_idx);
    }

    buckets.into_iter().flatten().collect()
}
