use std::collections::HashMap;

pub fn run_day1(input: String) {
    let mut count_map: HashMap<u32, usize> = HashMap::new();

    count_ids(&input, &mut count_map);

    let mut ids: Vec<(u32, usize)> = count_map.into_iter().collect();
    ids.sort_by_key(|&(_, count)| count);

    let mut id_prods: [u32; 2] = [1; 2];

    for i in 0..3 {
        id_prods[0] *= ids[ids.len() - 1 - i].0;
        id_prods[1] *= ids[i].0;
    }

    println!("Task 1 result: {}", id_prods[0]);
    println!("Task 2 result: {}", id_prods[1]);
}

fn count_ids(input: &String, count_map: &mut HashMap<u32, usize>) {
    for line in input.lines() {
        *count_map.entry(line.parse().unwrap()).or_insert(0) += 1;
    }
}
