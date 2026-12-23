use std::{
    collections::{HashMap, VecDeque},
    fmt::Display,
};

pub fn day_7(inp: &str) {
    timed_part!(1, part_1(inp));
}

type NodeId = usize;
type Point = (i32, i32);

#[derive(Debug)]
enum Op {
    Be(NodeId, NodeId, NodeId), // between id1 = (id2 + id3) / 2
    Re(NodeId, NodeId, Point),  // relative id1 = id2 + p
}

impl Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Op::Be(i, l, r) => write!(f, "P_{i:<10} = (P_{l} + P_{r}) / 2"),
            Op::Re(i, j, r) => write!(f, "P_{i:<10} = P_{j} + {r:?}"),
        }
    }
}

fn to_id(i: &str) -> usize {
    i.chars()
        .map(|c| c as usize - 'A' as usize)
        .enumerate()
        .fold(0, |a, (i, c)| a + 26u32.pow(i as u32) as usize * c)
}

fn to_i32(i: &str) -> i32 {
    i.parse().unwrap()
}

fn update_idxs(i: NodeId, i2i: &mut HashMap<usize, usize>) -> NodeId {
    let idx = i2i.len();
    *i2i.entry(i).or_insert(idx)
}

fn parse_ops(inp: &str) -> (Vec<Vec<usize>>, Vec<Op>, Vec<Option<Point>>, usize) {
    let content = std::fs::read_to_string(inp).unwrap();
    let lines = content.lines();

    // keep track of &str -> id -> idx
    let mut id_to_idx = HashMap::new();
    let mut values: HashMap<usize, Point> = HashMap::new();
    let mut ops = Vec::new();

    for line in lines {
        // <ID>" is "<...>
        let (i, o) = line.split_once(" is ").unwrap();

        // convert string id to uzize and insert
        let i = update_idxs(to_id(i), &mut id_to_idx);

        // "at", "between", "from"
        let first_char = o.chars().nth(0).unwrap();

        match first_char {
            'b' => {
                // parse between
                let (l, r) = o["between ".len()..].split_once(" and ").unwrap();
                let l = update_idxs(to_id(l), &mut id_to_idx);
                let r = update_idxs(to_id(r), &mut id_to_idx);

                // add edges: i = (l + r) / 2
                ops.push(Op::Be(i, l, r));
            }
            'a' => {
                // parse at
                let (l, r) = o["at ".len()..].split_once(",").unwrap();
                let x = to_i32(l);
                let y = to_i32(r);

                // add value
                values.insert(i, (x, y));
            }
            _ => {
                // parse from
                let (coord, r) = o.split_once(" from ").unwrap();
                let (dx, dy) = coord.split_once(",").unwrap();
                let r = update_idxs(to_id(r), &mut id_to_idx);
                let dx = to_i32(dx);
                let dy = to_i32(dy);

                // i = r + p
                ops.push(Op::Re(i, r, (dx, dy)));
            }
        }
    }

    // for (k, v) in id_to_idx.iter() {
    //     println!("{k:<10} --> {v:<10?}");
    // }
    // println!("");
    // get max idx
    let mut i2i: Vec<Vec<usize>> = Vec::new();
    i2i.resize_with(id_to_idx.len(), || Vec::new());

    for (i, op) in ops.iter().enumerate() {
        match op {
            Op::Be(j, l, r) => {
                i2i[*j].push(i);
                i2i[*l].push(i);
                i2i[*r].push(i);
            }
            Op::Re(l, r, _) => {
                i2i[*l].push(i);
                i2i[*r].push(i);
            }
        }
    }

    // convert hashmap to vec of values
    // .remove moves out of hashmap ownership? Nice!
    let values = (0..id_to_idx.len())
        .map(|i| values.remove(&i))
        .collect::<Vec<_>>();

    (i2i, ops, values, id_to_idx[&to_id("SHOVEL")])
}

fn connected(node_eqs: &Vec<Vec<usize>>, ops: &Vec<Op>, start: usize) -> Vec<bool> {
    // looks for connected parts of the graph
    // starting from "start" index.

    let mut queue = VecDeque::from(vec![start]);
    let mut visit = vec![false; node_eqs.len()];

    while let Some(idx) = queue.pop_front() {
        // ignore already visited
        if visit[idx] {
            continue;
        }

        // get connected nodes
        let eqs = &node_eqs[idx];

        // add all connections
        for eq in eqs {
            match &ops[*eq] {
                Op::Be(i, l, r) => queue.extend([i, l, r]),
                Op::Re(i, j, _) => queue.extend([i, j]),
            }
        }

        visit[idx] = true;
    }

    visit
}

fn part_1(inp: &str) -> String {
    let (node_eqs, eqs, mut values, shovel) = parse_ops(inp);

    // flood the graphstarting at SHOVEL to get initial set of leaves
    // this avoids having to propagate all leaves.
    let conn = connected(&node_eqs, &eqs, shovel);
    let leaves = conn
        .iter()
        .enumerate()
        .filter(|(_, b)| **b)
        .map(|(i, _)| i)
        .filter(|&i| values[i].is_some())
        .collect::<Vec<_>>();

    // start from leaves and propagate values through
    // graph. If not all information is available, then
    // wait untill it is, if never available can't solve
    let mut visit = vec![false; node_eqs.len()];
    let mut queue = VecDeque::from(leaves);

    while let Some(idx) = queue.pop_front() {
        if visit[idx] {
            continue;
        }

        // mark visited
        visit[idx] = true;

        if idx == shovel {
            break;
        }

        // check which edges we can compute, if
        // we can compute any we add to queu

        for eq in node_eqs[idx].iter().filter_map(|&i| eqs.get(i)) {
            match &eq {
                Op::Be(i, l, r) => match (values[*i], values[*l], values[*r]) {
                    (None, Some(p1), Some(p2)) => {
                        // set new value
                        let ix = p1.0 + p2.0;
                        let iy = p1.1 + p2.1;
                        values[*i] = Some((ix / 2, iy / 2));

                        // add this node to queue
                        queue.push_back(*i);
                    }
                    (Some(p1), None, Some(p2)) => {
                        // set new value
                        let ix = p1.0 * 2 - p2.0;
                        let iy = p1.1 * 2 - p2.1;
                        values[*l] = Some((ix, iy));

                        // add this node to queue
                        queue.push_back(*l);
                    }
                    (Some(p1), Some(p2), None) => {
                        // set new value
                        let ix = p1.0 * 2 - p2.0;
                        let iy = p1.1 * 2 - p2.1;
                        values[*r] = Some((ix, iy));

                        // add this node to queue
                        queue.push_back(*r);
                    }
                    _ => {}
                },
                Op::Re(i, j, shift) => match (values[*i], values[*j]) {
                    (None, Some(p)) => {
                        values[*i] = Some((p.0 + shift.0, p.1 + shift.1));
                        queue.push_back(*i);
                    }
                    (Some(p), None) => {
                        values[*i] = Some((p.0 - shift.0, p.1 - shift.1));
                        queue.push_back(*i);
                    }
                    _ => {}
                },
            }
        }
    }

    let (x, y) = values[shovel].unwrap();

    format!("{x},{y}")
}
