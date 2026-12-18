pub fn day_2(pth: &str) {
    // read program
    let prog = std::fs::read_to_string(pth).expect("Failed to read file");

    let start = std::time::Instant::now();
    let p1 = part_1(&prog);
    let elapsed = start.elapsed().as_secs_f64() * 1000.0f64;
    println!("Part 1: ({} ms) {}", elapsed, p1);

    let start = std::time::Instant::now();
    let p2 = part_2(&prog);
    let elapsed = start.elapsed().as_secs_f64() * 1000.0f64;
    println!("Part 2: ({} ms) {}", elapsed, p2);
}

fn part_1(prog: &String) -> i32 {
    // create symbol table mapping symbol char to value
    let seq = std::collections::HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    // start at 'r'
    let mut prev_value: i32 = 0;
    let mut sm = 0;

    for curr_char in prog.chars() {
        let curr_value = seq[&curr_char];

        // compute distance between prev and curr
        let lt = curr_value <= prev_value;
        let mut distance = curr_value - prev_value;
        distance = distance + lt as i32 * 6;
        sm = sm + distance;

        // println!(
        //     "{} -> {} ({}): {}",
        //     prev_value, curr_value, curr_char, distance
        // );

        // set prev value
        prev_value = curr_value;
    }

    return sm;
}

fn part_2(prog: &String) -> i32 {
    // see derivation on tablet
    prog.len() as i32 * 6 - (6 - 1)
}
