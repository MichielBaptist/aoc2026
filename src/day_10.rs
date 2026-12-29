use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use itertools::izip;
use ndarray::{Array2, ArrayView2, ArrayViewMut2};

pub fn day_10(inp: &str) {
    timed_part!(1, part_1(inp));
    timed_part!(2, part_2(inp));
}

fn parse_map(s: &str) -> Array2<u8> {
    let parse_line = |l: &str| l.bytes().collect::<Vec<u8>>();

    let grid = s.split('\n').map(parse_line).collect::<Vec<_>>();
    let rows = grid.len();
    let cols = grid.get(0).map_or(0, |row| row.len());

    let shape = (rows, cols);
    let flat = grid.into_iter().flatten().collect::<Vec<u8>>();

    Array2::from_shape_vec(shape, flat).unwrap()
}

fn parse(inp: &str) -> Vec<Array2<u8>> {
    let s = std::fs::read_to_string(inp).unwrap();
    s.split("\n\n")
        .filter(|chunk| !chunk.trim().is_empty())
        .map(parse_map)
        .collect()
}

fn find_2D(grid: &Array2<u8>, target: u8) -> Vec<(usize, usize)> {
    grid.indexed_iter()
        .filter(|(_, v)| **v == target)
        .map(|(p, _)| p)
        .collect()
}

fn valid(g: ArrayView2<u8>, r: usize, c: usize) -> bool {
    r < g.nrows() && c < g.ncols() && g[(r, c)] != b'#'
}

fn solve_grid(
    grid: Array2<u8>,
    starts: Vec<(usize, usize)>,
    targets: Vec<(usize, usize)>,
) -> usize {
    let mut total = 0;

    for (r, c) in starts {
        // flood from start to first goal
        let mut visit = HashSet::new();
        let mut queue = VecDeque::from([(r, c, 0)]);

        while let Some((r, c, d)) = queue.pop_front() {
            // found a target
            if targets.contains(&(r, c)) {
                total += d;
                break;
            }
            if !visit.insert((r, c)) {
                continue;
            }

            let ns = [(0, -1), (0, 1), (1, 0), (-1, 0)]
                .iter()
                .map(|(dr, dc)| (r as isize + dr, c as isize + dc))
                .map(|(nr, nc)| (nr as usize, nc as usize))
                .filter(|&(nr, nc)| valid(grid.view(), nr, nc))
                .filter(|p| !visit.contains(p))
                .map(|(nr, nc)| (nr, nc, d + 1));

            queue.extend(ns);
        }
    }

    total
}

fn part_1(inp: &str) -> usize {
    let grids = parse(inp);

    // find all goals
    let starts = grids.iter().map(|g| find_2D(g, b'@')).collect::<Vec<_>>();
    let targets = grids.iter().map(|g| find_2D(g, b'S')).collect::<Vec<_>>();

    izip!(grids, starts, targets)
        .map(|(g, gs, ts)| solve_grid(g, gs, ts))
        .product()
}

fn flood(grid: ArrayView2<u8>, mut h: ArrayViewMut2<usize>, target: &(usize, usize)) {
    let mut queue = VecDeque::from([(target.0, target.1, 0)]);
    let mut visit = HashSet::new();

    while let Some((r, c, d)) = queue.pop_front() {
        if !visit.insert((r, c)) {
            continue;
        }
        h[(r, c)] = d;

        let ns = [(0, -1), (0, 1), (1, 0), (-1, 0)]
            .iter()
            .map(|(dr, dc)| (r as isize + dr, c as isize + dc))
            .map(|(nr, nc)| (nr as usize, nc as usize))
            .filter(|&(nr, nc)| valid(grid, nr, nc))
            .filter(|p| !visit.contains(p))
            .map(|(nr, nc)| (nr, nc, d + 1));

        queue.extend(ns);
    }
}

fn solve_broadcast_astar(
    grid: Array2<u8>,
    starts: Vec<(usize, usize)>,
    targets: Vec<(usize, usize)>,
) -> usize {
    // assume starts map directly to targets
    // this is valid from looking at the examples

    // find rows and cols per subgrid
    let n = starts.len();
    let rows = grid.nrows() - 2;
    let cols = (grid.ncols() - 1 - n) / n;
    let m = u128::BITS as usize / (n * 2);

    // required bits to represent coords
    let bits_per_coord = (rows as f64).log2();

    // println!("Rows: {rows} ({bits_per_coord}) cold: {cols} ({bits_per_coord})");
    // println!("Bits per value: {m}");

    // println!("{targets:?}");

    let move_subgrid = |&(r, c): &(usize, usize), dr, dc| {
        let nr = r as isize + dr;
        let nc = c as isize + dc;

        // new position needs to be valid, otherwise
        // remain in the same position
        if valid(grid.view(), nr as usize, nc as usize) {
            (nr as usize, nc as usize)
        } else {
            (r, c)
        }
    };

    // flood all subgrids from the final position to
    // construct the h-value for all subgrids
    let mut h = Array2::<usize>::zeros(grid.raw_dim());
    for target in targets.iter() {
        flood(grid.view(), h.view_mut(), target);
    }

    // state is just position of all subgrids
    let mut queue = BinaryHeap::from([(Reverse(0), starts.clone())]);
    let mut gscore: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();
    gscore.insert(starts, 0);

    while let Some((depth, state)) = queue.pop() {
        // check if all targets are reached
        if state.iter().zip(&targets).all(|(s, t)| s == t) {
            return depth.0;
        }

        // get gscore for current state
        let g = *gscore.get(&state).unwrap_or(&usize::MAX);

        // loop neighbours
        for (dr, dc) in [(0, -1), (0, 1), (1, 0), (-1, 0)] {
            let new_state = state
                .iter()
                .map(|p| move_subgrid(p, dr, dc))
                .collect::<Vec<_>>();

            // compare new g and old g
            let new_g = g + 1;
            let old_g = *gscore.get(&new_state).unwrap_or(&usize::MAX);
            if new_g < old_g {
                // update g score and f-score if necessary
                gscore.insert(new_state.clone(), new_g);

                // f score is just negative g-score(state) + h(state)
                // The heuristic is just the maximum remaining distance among all subgrids
                let h_score = state.iter().map(|p| h[*p]).max().unwrap_or(0);
                let f_score = new_g + h_score;
                queue.push((Reverse(f_score), new_state));
            }
        }
    }

    0
}

fn part_2(inp: &str) -> usize {
    let grids = parse(inp);

    // find all goals
    let starts = grids.iter().map(|g| find_2D(g, b'@')).collect::<Vec<_>>();
    let targets = grids.iter().map(|g| find_2D(g, b'S')).collect::<Vec<_>>();

    izip!(grids, starts, targets)
        .map(|(g, gs, ts)| solve_broadcast_astar(g, gs, ts))
        .product()
}
