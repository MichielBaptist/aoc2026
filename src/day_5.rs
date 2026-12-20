use std::collections::HashSet;

pub fn day_5(inp: &str) {
    timed_part!(1, part_1(&inp));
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
    for o1 in ops.iter() {
        let r1 = o1.apply(0);
        for o2 in ops.iter() {
            let r2 = o2.apply(r1);
            for o3 in ops.iter() {
                let r3 = o3.apply(r2);
                unique.insert(r3);
            }
        }
    }
    unique.iter().sum()
}
