pub fn day_11(inp: &str) {
    timed_part!(1, part_1(inp));
    timed_part!(2, part_2(inp));
}

#[derive(Debug)]
enum Guard {
    Gt(i64), // > g
    Lt(i64), // < g
    No,      // no guard
}
#[derive(Debug)]
enum Op {
    Add(i64), // acc + x
    Sub(i64), // x - acc
}

impl Op {
    fn eval(&self, x: i64) -> i64 {
        match self {
            Op::Add(k) => x + k, // y = x + k
            Op::Sub(k) => k - x, // y = k - x
        }
    }

    // fn inv(&self, y: i64) -> i64 {
    //     match self {
    //         Op::Add(k) => y - k, // x = y - k
    //         Op::Sub(k) => k - y, // x = k - y
    //     }
    // }
}

impl Guard {
    fn eval(&self, acc: i64) -> bool {
        match self {
            &Guard::Gt(x) => acc > x,
            &Guard::Lt(x) => acc < x,
            &Guard::No => true,
        }
    }
}

fn parse_guard(parts: &[&str]) -> Guard {
    // either empty or ["if", "acc", "<" or ">", number]
    if parts.is_empty() {
        return Guard::No;
    }

    let g = parts[3].parse::<i64>().unwrap();
    match parts[2] {
        ">" => Guard::Gt(g),
        "<" => Guard::Lt(g),
        c => panic!("Unknown comparison: {c}"),
    }
}

fn parse_line(s: &str) -> (Op, Guard) {
    // remove
    let (_, line) = s.split_once("acc = ").unwrap();

    // check 'acc' or other
    match &line[0.."acc + ".len()] {
        "acc + " => {
            // acc + x [if acc > g]
            let rest = &line["acc + ".len()..];
            let parts: Vec<_> = rest.split(" ").collect();
            let x = parts[0].parse::<i64>().unwrap();

            (Op::Add(x), parse_guard(&parts[1..]))
        }
        _ => {
            // x - acc [if acc > g]
            let parts: Vec<_> = line.split(" ").collect();
            let x = parts[0].parse::<i64>().unwrap();

            (Op::Sub(x), parse_guard(&parts[3..]))
        }
    }
}

fn apply_op(acc: i64, (op, guard): (Op, Guard)) -> i64 {
    if guard.eval(acc) { op.eval(acc) } else { acc }
}

// fn apply_rev_op(cs: HashSet<i64>, (o, g): (Op, Guard)) -> HashSet<i64> {
//     println!("Size: {}", cs.len());

//     let inverse = cs.iter().map(|c| o.inv(*c)).filter(|x| g.eval(*x));
//     let fallthru = cs.iter().filter(|c| !g.eval(**c)).map(|x| *x);

//     inverse.chain(fallthru).collect()
// }

fn apply_range(mut r: Vec<(i64, i64, usize)>, (o, g): (Op, Guard)) -> Vec<(i64, i64, usize)> {
    // if the op has a guard we need to
    // check if a range must be cut or not.
    // ranges are inclusive both ends
    match g {
        Guard::Gt(t) => {
            if let Some(idx) = r.iter().position(|(s, e, _)| *s <= t && t < *e) {
                let (s, e, c) = r.remove(idx);
                r.push((s, t, c)); // t inclusive, fails guard
                r.push((t + 1, e, c)); // t not inclusive
            };
        }
        Guard::Lt(t) => {
            if let Some(idx) = r.iter().position(|(s, e, _)| *s < t && t <= *e) {
                let (s, e, c) = r.remove(idx);
                r.push((s, t - 1, c)); // t not inclusive
                r.push((t, e, c)); // t inclusive, fails guard
            };
        }
        Guard::No => {}
    };

    let mut new_ranges: Vec<_> = Vec::new();
    for (s, e, c) in r.iter() {
        let s_valid = g.eval(*s);
        let e_valid = g.eval(*e);

        match (s_valid, e_valid) {
            (true, true) => {
                let new_s = o.eval(*s);
                let new_e = o.eval(*e);
                new_ranges.push((new_s.min(new_e), new_s.max(new_e), *c));
            }
            (false, false) => {
                new_ranges.push((*s, *e, *c));
            }
            _ => panic!(),
        }
    }

    // merge ranges
    // count goes up at the start of a range
    // and down again right after the end
    let mut events: Vec<(i64, i64)> = Vec::new();
    for (s, e, c) in new_ranges.iter() {
        events.push((*s, *c as i64));
        events.push((*e + 1, -(*c as i64)));
    }
    events.sort();

    // sweep over events, keeping track of current count
    let mut merged = Vec::new();
    let mut count = 0;
    let mut prev = 0;
    for (x, delta) in events {
        // skip gaps and empty ranges
        if count > 0 && prev < x {
            merged.push((prev, x - 1, count as usize));
        }
        count += delta;
        prev = x;
    }

    merged
}

fn part_1(inp: &str) -> i64 {
    // parse
    let lines = std::fs::read_to_string(inp).unwrap();
    let lines = lines.lines();

    lines.map(parse_line).fold(2026, apply_op)
}

fn part_2(inp: &str) -> usize {
    // parse
    let lines = std::fs::read_to_string(inp).unwrap();
    let lines = lines.lines();

    // all possible starts, not i64::MIN/MAX since ops would overflow
    let start = vec![(-(1 << 62), 1 << 62, 1)];
    let ranges = lines.map(parse_line).fold(start, apply_range);

    // find the range which contains our target
    ranges
        .iter()
        .find(|(s, e, _)| *s <= 2026 && 2026 <= *e)
        .map_or(0, |(_, _, c)| *c)
}
