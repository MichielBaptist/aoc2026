use std::collections::HashMap;

pub fn day_1(pth: &str) {
    // load
    let content = std::fs::read_to_string(pth).unwrap();

    let lines =
        content
            .lines()
            .map(|e| e.parse::<i32>().unwrap())
            .fold(HashMap::new(), |mut acc, e| {
                *acc.entry(e).or_insert(0) += 1;
                acc
            });

    part1(&lines);
    part2(&lines);
}

fn part1(lines: &HashMap<i32, i32>) {
    // keep track of highest 3, always sorted
    let mut highest_val = vec![0; 3];
    let mut highest_key = vec![0; 3];

    for (k, v) in lines.iter() {
        // Should never happen, always Some
        let Some(&lowest) = highest_val.last() else {
            continue;
        };

        // check if this value is higher, efficiency gain
        if *v < lowest {
            continue;
        }

        // Look for position
        let pos = highest_val.iter().position(|&x| *v > x).unwrap_or(2);

        // move all elements after pos one step to the right
        for i in (pos..3).rev() {
            if i > 0 {
                highest_val[i] = highest_val[i - 1];
                highest_key[i] = highest_key[i - 1];
            }
        }
        highest_val[pos] = *v;
        highest_key[pos] = *k;
    }

    // multiply highest values
    let mul = highest_key.iter().product::<i32>();
    println!("Part 1: {}", mul);
}

fn part2(lines: &HashMap<i32, i32>) {
    // keep track of highest 3, always sorted
    let mut lowest_val = vec![i32::MAX; 3];
    let mut lowest_key = vec![0; 3];

    for (k, v) in lines.iter() {
        // Should never happen, always Some
        let Some(&lowest) = lowest_val.last() else {
            continue;
        };

        // check if this value is higher, efficiency gain
        if *v > lowest {
            continue;
        }

        // Look for position
        let pos = lowest_val.iter().position(|&x| *v < x).unwrap_or(2);

        // move all elements after pos one step to the right
        for i in (pos..3).rev() {
            if i > 0 {
                lowest_val[i] = lowest_val[i - 1];
                lowest_key[i] = lowest_key[i - 1];
            }
        }
        lowest_val[pos] = *v;
        lowest_key[pos] = *k;
    }

    // multiply lowest values
    let mul = lowest_key.iter().product::<i32>();
    println!("Part 2: {}", mul);
}
