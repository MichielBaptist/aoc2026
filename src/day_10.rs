use std::collections::{HashSet, VecDeque};

use itertools::izip;
use ndarray::Array2;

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

fn valid(g: &Array2<u8>, r: usize, c: usize) -> bool {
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
                .filter(|&(nr, nc)| valid(&grid, nr, nc))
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

fn part_2(inp: &str) -> usize {
    0
}
