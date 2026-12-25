pub fn day_8(inp: &str) {
    timed_part!(1, part_1(inp));
}

fn parse(inp: &str) -> (String, usize, usize) {
    let lines = std::fs::read_to_string(inp).unwrap();

    let mut parts = lines.lines().map(|s| s.split_once(": ").unwrap().1);

    let seed = parts.next().unwrap();
    let start = parts.next().unwrap().parse::<usize>().unwrap();
    let size = parts.next().unwrap().parse::<usize>().unwrap();

    (seed.to_owned(), start, size)
}
fn part_1(inp: &str) -> String {
    let (seed, start, size) = parse(inp);

    // let seed = "abcde";
    // let start = 60;
    // let size = 8;

    let end = start + size;

    let mut a = vec!['0'; end];

    // set initial chars
    for (i, c) in seed.chars().enumerate() {
        a[i] = c;
    }

    let mut it = 0;
    loop {
        // copy over [(n-1) : 2n - 1] if allowed
        let src_s = it;
        let src_e = src_s + it;

        let dst_s = seed.len() + (it + 1) * it / 2;
        let dst_e = (dst_s + it + 1).min(end);

        println!("[{it:<2}]: [{src_s} : {src_e}] --> [{dst_s} : {dst_e}]");

        // reverse src
        let src_idx = src_s..=src_e;
        let dst_idx = dst_s..dst_e;

        for (dst, src) in dst_idx.zip(src_idx.rev()) {
            a[dst] = a[src];
            println!("  {src} --> {dst} ({})", a[dst]);
        }

        // check if dst_e is over end
        if dst_e >= end {
            break;
        }

        it += 1;
    }

    a[start - 1..end - 1].iter().collect()
}
