use std::collections::{HashSet, VecDeque};

pub fn day_5(inp: &str) {
    timed_part!(1, part_1(&inp));
    timed_part!(2, part_2(&inp));
}
#[derive(Debug)]
enum Op {
    Num(usize),
    Map(usize, usize),
    Div(usize),
    Mul(usize),
    Bck,
    Oct,
}

impl Op {
    fn apply(&self, v: usize) -> usize {
        match self {
            Op::Num(n) => v * 10 + n,
            Op::Div(n) => v / n,
            Op::Mul(n) => v * n,
            Op::Bck => v / 10,
            Op::Map(i, j) => v
                .to_string()
                .replace(&i.to_string(), &j.to_string())
                .parse()
                .unwrap(),
            Op::Oct => format!("{v:o}").parse().unwrap(),
        }
    }
}

fn digit_to_usize(b: u8) -> usize {
    (b - b'0') as usize
}

fn parse_op(bs: &[u8]) -> Op {
    if bs.len() == 1 {
        return Op::Num(digit_to_usize(bs[0]));
    }

    match bs[0] {
        b'/' => Op::Div(digit_to_usize(bs[1])),
        b'*' => Op::Mul(digit_to_usize(bs[1])),
        b'o' => Op::Oct,
        b'b' => Op::Bck,
        _ => Op::Map(digit_to_usize(bs[0]), digit_to_usize(bs[3])),
    }
}

fn parse(inp: &str) -> Vec<Op> {
    let bs = std::fs::read(inp).unwrap();

    // parse
    bs.split(|&b| (b == b'[') || (b == b']'))
        .filter(|b| !b.is_empty())
        .filter(|b| b[0] != b' ')
        .map(parse_op)
        .collect()
}

fn part_1(inp: &str) -> usize {
    let ops = parse(inp);

    // Note: not using itertools here for caching results.
    let mut unique = HashSet::new();
    for r1 in ops.iter().map(|o| o.apply(0)) {
        for r2 in ops.iter().map(|o| o.apply(r1)) {
            for r3 in ops.iter().map(|o| o.apply(r2)) {
                unique.insert(r3);
            }
        }
    }
    unique.iter().sum()
}

fn part_2(inp: &str) -> usize {
    // get ops
    let ops = parse(inp);

    // bfs
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut visit: HashSet<usize> = HashSet::new();
    queue.push_back(0 as usize);

    while let Some(state) = queue.pop_front() {
        // ignore states that exceed 4 digits
        if state > 9999 {
            continue;
        }
        if visit.contains(&state) {
            continue;
        }

        visit.insert(state);

        // apply all ops to this state
        queue.extend(ops.iter().map(|op| op.apply(state)));
    }

    visit.iter().sum()
}
