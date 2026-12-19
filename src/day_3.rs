use std::{cmp::min, vec};

pub fn day_3(path: &str) {
    timed_part!(1, part_1(path));
    timed_part!(2, part_2(path));
}

const COLS: usize = 141;
const ROWS: usize = 141;
type Coord = (usize, usize);
type Coords = Vec<Coord>;
type Grid = [[bool; COLS]; ROWS];

fn make_data(inp: &str) -> (Coords, [usize; ROWS], [usize; ROWS], Grid) {
    // data structures
    let mut coords = vec![];
    let mut row_start = [0; ROWS];
    let mut row_count = [0; ROWS];
    let mut grid = [[false; COLS]; ROWS];

    let mut row: usize = 0;
    let mut col: usize = 0;
    for c in std::fs::read(inp).unwrap() {
        match c {
            b'#' => {
                coords.push((row, col));
                grid[row][col] = true;
                row_count[row] += 1;
            }
            b'.' => (),
            b'\n' => {
                row += 1;
                col = 0;
                row_start[row] = coords.len();
                continue;
            }
            _ => (),
        }

        col += 1;
    }

    (coords, row_start, row_count, grid)
}

fn part_1(inp: &str) -> u32 {
    // get data
    let (coords, row_start, row_count, grid) = make_data(inp);

    // count squares
    let mut boxes = 0;
    let mut cur_row = 0;
    let mut row_cnt = 0;
    for &(top, left) in coords.iter() {
        // reset row count
        if top != cur_row {
            row_cnt = 0;
            cur_row = top;
        }

        // update row count
        row_cnt += 1;

        // get all idxs right of this.
        let ridx_start = row_start[top] + row_cnt;
        let ridx_end = row_start[top] + row_count[top];

        // check if there is a square with these candidates
        for (_, right) in (ridx_start..ridx_end).map(|i| coords[i]) {
            let size = right - left;
            let bot = top + size;

            if bot >= ROWS {
                // ignore all other right candidates,
                // already out of bounds. So next ones too.
                break;
            }

            // check existence of bottom_left and bottom_right
            let bl_exists = grid[bot][left];
            let br_exists = grid[bot][right];

            if bl_exists && br_exists {
                boxes += 1;
            }
        }
    }

    boxes
}

// fn find(s: usize, e: usize, coords: &Coords, c: usize) -> Option<usize> {
//     // Note: branchless search is faster for this case.

//     // find index of first value with (row, col) where col > c
//     (s..e).find(|i| coords[*i].1 > c)
// }

fn part_2(inp: &str) -> u32 {
    // get data
    let (coords, row_start, row_count, grid) = make_data(inp);

    // construct "first_right" grid mapping
    // each grid point to the index of the first
    // element scanning to the left, if none exists
    // then -1;
    let n = coords.len();
    let mut first_right = [[-1; COLS]; ROWS];
    for i in 0..(n - 1) {
        let (r1, c1) = coords[i];
        let (r2, c2) = coords[i + 1];

        let mut start = c1 + 1;
        if r2 != r1 {
            // different rows, start from 0 to c2
            start = 0;
        }

        // +1 make sure to set this too
        for c in start..(c2 + 1) {
            first_right[r2][c] = (i + 1) as i32;
        }
    }

    // println!();
    // for i in 0..ROWS {
    //     for j in 0..COLS {
    //         print!("{} ", first_right[i][j]);
    //     }
    //     println!();
    // }

    let mut boxes = 0;
    for &(top, left) in coords.iter() {
        // 1. c <= cols - l
        // 2. r <= l
        // 3. r < ROWS - t
        let max_c = COLS - left - 1;
        let max_r = min(left + 1, ROWS - top);

        if left == COLS - 1 {
            continue;
        }

        for r in 0..max_r {
            let row = top + r;

            // get indices of this row
            let start = row_start[row];
            let end = start + row_count[row];

            // get first coord from left to right starting
            // at left + 1. Note the +1 since we don't want
            // to look directly below

            let right_start = first_right[row][left + 1];

            if right_start < 0 {
                continue;
            }
            let right_start: usize = right_start as usize;

            // scan the coords for the first tree to the right.
            // let Some(right_start) = find(start, end, &coords, left) else {
            //     // No candidate trees found on row.
            //     continue;
            // };

            for (_, right) in (right_start..end).map(|j| coords[j]) {
                // difference in top left and top right.
                let c = right - left;

                // These sanity checks were derived from my parameterization.
                // If they are not true, at least one point will be oob.
                // [1] r + c < ROWS - t;
                // [2] c < max_c
                let check_1 = r + c < ROWS - top;
                let check_2 = c <= max_c;

                // means some points will be oob anyways
                if !check_1 || !check_2 {
                    // Means we have reached the end of the valid row candidates.
                    // Due to the order in which we are looping candidates.
                    break;
                }

                let br = (top + r + c, (left + c) - r);
                let bl = (top + c, left - r);

                // spot check br and bl for boxes
                let br_tree = grid[br.0][br.1];
                let bl_tree = grid[bl.0][bl.1];

                boxes += (bl_tree && br_tree) as u32;
            }
        }
    }

    boxes
}
