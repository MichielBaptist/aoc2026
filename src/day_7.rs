use std::{
    collections::{HashMap, VecDeque},
    fmt::Display,
    iter,
};

pub fn day_7(inp: &str) {
    timed_part!(1, part_1(inp));
    timed_part!(2, part_2(inp));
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

fn parse_ops(
    inp: &str,
) -> (
    Vec<Vec<usize>>,       // node -> [idx]
    Vec<Op>,               // [ops]
    Vec<Option<Point>>,    // node -> value
    HashMap<usize, usize>, // to_id(str) -> idx
) {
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

    (i2i, ops, values, id_to_idx)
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

fn find_value(
    node_eqs: &Vec<Vec<usize>>,
    eqs: &Vec<Op>,
    values: &mut Vec<Option<Point>>,
    target: usize,
) -> (i32, i32) {
    // flood the graphstarting at SHOVEL to get initial set of leaves
    // this avoids having to propagate all leaves.
    let conn = connected(&node_eqs, &eqs, target);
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

        if idx == target {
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
                        values[*j] = Some((p.0 - shift.0, p.1 - shift.1));
                        queue.push_back(*j);
                    }
                    _ => {}
                },
            }
        }
    }

    values[target].unwrap()
}

fn part_1(inp: &str) -> String {
    let (node_eqs, eqs, mut values, id_to_idx) = parse_ops(inp);
    let shovel = id_to_idx[&to_id("SHOVEL")];
    let (x, y) = find_value(&node_eqs, &eqs, &mut values, shovel);
    format!("{x},{y}")
}

fn build_system(
    node_eqs: &Vec<Vec<usize>>,
    eqs: &Vec<Op>,
    values: &Vec<Option<Point>>,
    target: usize,
) -> (Vec<Vec<f64>>, Vec<(f64, f64)>) {
    let conn = connected(node_eqs, eqs, target);

    // get all nodes that are connected to the main graph
    let mut nodes = (0..conn.len())
        .filter(|&i| conn[i] && i != target)
        .collect::<Vec<_>>();
    nodes.push(target);
    let n = nodes.len();

    // node idx -> column in A
    let mut col = vec![0; conn.len()];
    for (c, &i) in nodes.iter().enumerate() {
        col[i] = c;
    }

    // Ax = b
    let mut a = Vec::new();
    let mut b = Vec::new();

    // [0, 0, ..., 1, ...] = [(x,y)]
    for &i in &nodes {
        if let Some(p) = values[i] {
            let mut row = vec![0.0; n];
            row[col[i]] = 1.0;
            a.push(row);
            b.push((p.0 as f64, p.1 as f64));
        }
    }

    // get only ops that belong in the connected graph
    // checks if the op contains a node in the main graph
    // since we know that there is no connection between
    // main graph and other subgraphs, we only need to check 1 node.
    let conn_eqs = eqs.iter().filter(|eq| match eq {
        Op::Be(i, _, _) => conn[*i],
        Op::Re(i, _, _) => conn[*i],
    });

    for eq in conn_eqs {
        let mut row = vec![0.0; n];
        match eq {
            // P_i = (P_l + P_r) / 2  -->  2 P_i - P_l - P_r = 0
            Op::Be(i, l, r) => {
                row[col[*i]] = 2.0;
                row[col[*l]] = -1.0;
                row[col[*r]] = -1.0;
                b.push((0.0, 0.0));
            }
            // P_i = P_j + shift  -->  P_i - P_j = shift
            Op::Re(i, j, shift) => {
                row[col[*i]] = 1.0;
                row[col[*j]] = -1.0;
                b.push((shift.0 as f64, shift.1 as f64));
            }
        }
        a.push(row);
    }

    (a, b)
}

fn solve(a: &mut Vec<Vec<f64>>, b: &mut Vec<(f64, f64)>) {
    // integer based gaussian elimination ended up with overflows...
    // https://en.wikipedia.org/wiki/Gaussian_elimination

    let mut r = 0;
    let mut c = 0;

    let rows = a.len();
    let cols = a[0].len();

    while r < rows && c < cols {
        let pivot_row = (r..rows)
            .max_by(|i, j| a[*i][c].abs().total_cmp(&a[*j][c].abs()))
            .unwrap();
        let p = a[pivot_row][c];

        // println!("{r:<3} {c:<3}. {pivot_row:<3} {p:<3}");

        // for i in r..rows {
        //     println!("[{i}] {}", a[i][c]);
        // }

        if p.abs() < 1e-9 {
            c += 1;
            continue;
        }

        a.swap(r, pivot_row);
        b.swap(r, pivot_row);

        for i in (r + 1)..rows {
            let v = a[i][c] / p;
            if v == 0.0 {
                continue;
            }

            // update rows
            for j in (c + 1)..cols {
                a[i][j] -= v * a[r][j];
            }
            a[i][c] = 0.0;

            // update b
            b[i].0 -= v * b[r].0;
            b[i].1 -= v * b[r].1;
        }

        r += 1;
        c += 1;
    }
}

fn part_2(inp: &str) -> String {
    // of course, the graph navigation method
    // does not work since information cannot
    // propagate beyond the "between" nodes

    let (node_eqs, eqs, values, id_to_idx) = parse_ops(inp);
    let x = id_to_idx[&to_id("X")];

    let (mut a, mut b) = build_system(&node_eqs, &eqs, &values, x);

    solve(&mut a, &mut b);

    // X is the last column, so the last row is p * X = b
    let m = a.len();
    let n = a[0].len();
    let p = a[m - 1][n - 1];
    let (x, y) = b[m - 1];
    let (x, y) = (x / p, y / p);
    format!("{},{}", x.round(), y.round())
}
