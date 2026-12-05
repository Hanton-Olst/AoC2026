pub fn run_day4(input: &str) {
    let part1_result = get_num_instructions(input);
    let part2_result = get_num_instructions(input
        .lines()
        .collect::<String>()
        .trim_end());

    println!("Task 1 results: {}", part1_result);
    println!("Task 2 results: {}", part2_result);
}

fn get_num_instructions(input: &str) -> usize {
    let mut result = 0;

    for code in input.lines() {
        let chars: Vec<char> = code.chars().collect();
        let code_len = chars.len();

        // check for repeating patterns in the color codes
        for i in 1..=code_len {
            let is_valid = (0..i)
                .all(|offset| {
                    let mut expected = None;
                    chars
                        .iter()
                        .skip(offset)
                        .step_by(i)
                        .all(|&c| {
                            // wildcard '?' being an automatic match
                            c == '?' || *expected.get_or_insert(c) == c 
                        })});

            if is_valid {
                result += i;
                break;
            }
        }
    }

    result
}
