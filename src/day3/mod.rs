pub fn run_day3(input: String) {
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|row| row
            .chars()
            .collect::<Vec<char>>())
        .collect();

    // The tuple represents the (row, col) of a tree
    let trees: Vec<(usize, usize)> = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| { row
            .iter()
            .enumerate()
            .filter(|&(_, &point)| point == '#')
            .map(move |(j, _)| (i, j))})
        .collect();

    let squares_count = count_squares(&grid, &trees);

    println!("Task 1 results: {}", squares_count.0);
    println!("Task 2 results: {}", squares_count.1);
}

fn count_squares(grid: &Vec<Vec<char>>, trees: &Vec<(usize, usize)>) -> (usize, usize) {
    let mut squares = 0;
    let mut rotated_squares = 0;

    for (i, (row1, col1)) in trees.iter().enumerate() {
        for (row2, col2) in trees.iter().skip(i+1) {
            // avoid counting duplicates
            if col2 <= col1 {
                continue;
            }

            let d_row = row2 - row1;
            let d_col = col2 - col1;

            // check if all corners are within bounds
            if row2 + d_col >= grid.len() || col1 < &d_row {
                continue;
            }

            // check if the other two trees are present creating a square
            if grid[row2+d_col][col2-d_row] == '#' && grid[row1+d_col][col1-d_row] == '#' {
                if d_row == 0 {
                    squares += 1;
                } else {
                    rotated_squares += 1;
                }
            }
        }
    }

    (squares, squares + rotated_squares)
}

