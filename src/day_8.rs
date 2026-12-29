pub fn day_8(inp: &str) {
    timed_part!(1, part_1(inp));
    timed_part!(2, part_2(inp));
}

fn parse(inp: &str) -> (String, usize, usize) {
    let lines = std::fs::read_to_string(inp).unwrap();

    let mut parts = lines.lines().map(|s| s.split_once(": ").unwrap().1);

    let seed = parts.next().unwrap();
    let start = parts.next().unwrap().parse::<usize>().unwrap();
    let size = parts.next().unwrap().parse::<usize>().unwrap();

    (seed.to_owned(), start, size)
}

fn block(i: usize) -> usize {
    // integer inverse of n*(n-1)/2 = i
    // n = (sqrt(8i + 1) - 1) / 2
    (((8 * i + 1) as f64).sqrt().floor() as usize - 1) / 2
}

fn src_start(n: usize) -> usize {
    n * (n + 1) / 2
}

fn step_back(j: usize) -> usize {
    // get block
    let n = block(j);
    let s = src_start(n);

    // 2n - (j -s)
    2 * n - (j - s)
}

fn find_source(j: usize, base: usize) -> usize {
    // take steps back until valid
    let mut i = j;
    while i >= base {
        i = step_back(i - base);
    }

    i
}

fn part_1(inp: &str) -> String {
    let (seed, start, size) = parse(inp);
    let b = seed.len();
    let s = start - 1;
    let e = s + size;

    // map all indices to source chars
    (s..e)
        .map(|i| find_source(i, b))
        .map(|i| seed.chars().nth(i).unwrap())
        .collect()
}

fn part_2(inp: &str) -> String {
    let (seed, start, size) = parse(inp);

    let base = 100000000000000usize;
    let b = seed.len();
    let s = base + start - 1;
    let e = s + size;

    // map all indices to source chars
    (s..e)
        .map(|i| find_source(i, b))
        .map(|i| seed.chars().nth(i).unwrap())
        .collect()
}
