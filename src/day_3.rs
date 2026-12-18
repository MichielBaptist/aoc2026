use std::{cmp::min, vec};

pub fn day_3(path: &str) {
    let start = std::time::Instant::now();
    let res = part_1(path);
    println!(
        "Part 1: {res} ({} ms)",
        start.elapsed().as_secs_f64() * 1000.0f64
    );

    let start = std::time::Instant::now();
    let res = part_2(path);
    println!(
        "Part 2: {res} ({} ms)",
        start.elapsed().as_secs_f64() * 1000.0f64
    )
}

// #[derive(Debug, Copy, Clone)]
// struct BitMap([u64; 3]);

// impl From<[u64; 3]> for BitMap {
//     fn from(value: [u64; 3]) -> Self {
//         Self(value)
//     }
// }

// impl BitMap {
//     fn idx(&self, bit: usize) -> (usize, usize) {
//         let i = bit / u64::BITS as usize;
//         let j = bit % u64::BITS as usize;
//         (i, j)
//     }

//     fn get(&self, bit: usize) -> u64 {
//         let (i, j) = self.idx(bit);
//         (self.0[i] >> j) & 1
//     }

//     fn set(&mut self, bit: usize) {
//         let (i, j) = self.idx(bit);
//         self.0[i] = self.0[i] | 1 << j;
//     }

//     fn show(&self) {
//         for bit in 0..141 {
//             print!("{}", self.get(bit));
//         }
//         println!();
//     }

//     fn and(&self, &other: &BitMap) -> BitMap {
//         let mut new_mask: [u64; 3] = [0; 3];

//         for i in 0..3 {
//             new_mask[i] = self.0[i] & other.0[i];
//         }

//         Self(new_mask)
//     }

//     fn count(&self) -> u32 {
//         self.0.map(|e| e.count_ones()).iter().sum()
//     }
// }

// fn part_1(path: &str) -> u32 {
//     let chars = std::fs::read(path).unwrap();

//     // make a bitmap for all rows
//     let mut bitmaps: [BitMap; 141] = [BitMap::from([0, 0, 0]); 141];

//     let mut row = 0;
//     let mut col = 0;
//     for c in chars {
//         println!("{row} {col}: {c}");

//         match c {
//             b'#' => bitmaps[row].set(col),
//             b'\n' => {
//                 row = row + 1;
//                 col = 0;
//                 continue;
//             }
//             b'.' => (),
//             _ => panic!(),
//         }

//         // increase col
//         col = col + 1;
//     }

//     let mut total = 0;
//     // loop all rows and check how many squares we got
//     for i in 0..5 {
//         for j in (i + 1)..5 {
//             let r1 = bitmaps[i];
//             let r2 = bitmaps[j];

//             // and bitmaps
//             let r3 = r1.and(&r2);
//             let n = r3.count();

//             println!("{i: <3} {j: <3}: {n}");

//             total += n * (n - 1) / 2;
//         }
//     }

//     return total;
// }

// fn part_1(inp: &str) -> u32 {
//     const COLS: usize = 141;
//     const ROWS: usize = 141;

//     // create 4 data structures:
//     // 1. a simple list of [(row, col)...] ordered by (row, col)
//     // 2. a vec of size ROWS of (i, n)
//     // 3. a simple list of [(row, col)...] ordered by (col, row)
//     // 4. a vec of size COLS of (i, n)
//     let mut coords = vec![];
//     let mut row_idx: [(usize, usize); ROWS] = [(0, 0); ROWS];
//     let mut row: usize = 0;
//     let mut col: usize = 0;
//     let mut grid: [[bool; COLS]; ROWS] = [[false; COLS]; ROWS];
//     for (i, &c) in std::fs::read(inp).unwrap().iter().enumerate() {
//         match c {
//             b'#' => {
//                 // found a tree
//                 coords.push((row, col));
//                 grid[row][col] = true;

//                 // update row count
//                 row_idx[row].1 += 1;
//             }
//             b'.' => (),
//             b'\n' => {
//                 row += 1;
//                 col = 0;

//                 // update row_idx
//                 row_idx[row].0 = coords.len();
//                 continue;
//             }
//             _ => (),
//         }

//         col += 1;
//     }

//     // construct col table and
//     let mut sorted_cols = (0..coords.len()).collect::<Vec<usize>>();
//     sorted_cols.sort_by_key(|&i| (coords[i].1, coords[i].0));

//     for (idx, &i) in sorted_cols.iter().enumerate() {
//         println!("[{idx}] {:?}", coords[i])
//     }
//     // make col idxs
//     let mut col_idx: [(usize, usize); COLS] = [(0, 0); COLS];
//     let mut curr_col = 0;
//     let mut col_count = 0;
//     for (_row, col) in sorted_cols.iter().map(|&e| coords[e]) {
//         if curr_col != col {
//             col_idx[col].0 = col_count;
//             curr_col = col;
//         }
//         col_idx[col].1 += 1;
//         col_count += 1;
//     }
//     println!("Col index mapping:");
//     println!("{sorted_cols:?}");
//     for (col, &(start, count)) in col_idx.iter().enumerate() {
//         println!("[{col:<3}]: {start} -> {}", start + count);
//         for i in start..(start + count) {
//             println!("  {i}");
//         }
//     }
//     println!();

//     println!("coord ordered (row):");
//     for (i, (r, c)) in coords.iter().enumerate() {
//         println!("[{i:<3}]: ({r}, {c})")
//     }
//     println!();

//     let mut boxes = 0;

//     // current encountered number on row
//     // used to index into coords
//     let mut curr_row = 0;
//     let mut row_count = 0;
//     for (i, &(top, left)) in coords.iter().enumerate() {
//         // Reset curr if needed
//         if curr_row != top {
//             // if new row, reset count slight efficiency gain, don't need to
//             // go over all indices for this row again.
//             row_count = 0;
//             curr_row = top;
//         }

//         // add to row count
//         row_count += 1;

//         // gen number of trees to the right
//         let idx_start = row_idx[top].0 + row_count;
//         let idx_end = row_idx[top].0 + row_idx[top].1;

//         println!("[{i:<3}]: Top left: ({top} {left}). Testing top right: {idx_start} -> {idx_end}");

//         for tr in idx_start..idx_end {
//             // copy
//             let (_, right) = coords[tr];

//             // what is the target?
//             let size = right - left;
//             let bot = top + size;

//             if bot >= ROWS {
//                 // ignore any cases where bottom is outside
//                 // inefficient, will be the same for all next ones.
//                 continue;
//             }

//             // actually check if we can find bottom left and bottom right
//             let (bottom_idx_start, bottom_idx_count) = row_idx[bot];
//             let bottom_idx_end = bottom_idx_start + bottom_idx_count;
//             println!(
//                 "  [{tr}] Top right: ({top}, {right}) Size: {size:<3}. indices bottom: {bottom_idx_start} -> {bottom_idx_end}",
//             );

//             // check for bottom left
//             let (left_start, left_count) = col_idx[left]; // left
//             let left_end = left_start + left_count;
//             let mut has_bl = false;
//             for i in left_start..left_end {
//                 let idx = sorted_cols[i];
//                 if (bottom_idx_start <= idx) && (idx < bottom_idx_end) {
//                     has_bl = true;
//                     break;
//                 }
//             }
//             println!("      botm left: ({bot}, {left}) {has_bl:?}");

//             if !has_bl {
//                 continue;
//             }

//             // check for bottom right
//             let (right_start, right_count) = col_idx[right]; // left
//             let right_end = right_start + right_count;
//             let mut has_br = false;
//             for i in right_start..right_end {
//                 let idx = sorted_cols[i];
//                 if (bottom_idx_start <= idx) && (idx < bottom_idx_end) {
//                     has_br = true;
//                     break;
//                 }
//             }
//             println!("      bot right: ({bot}, {right}) {has_br:?}");

//             boxes += 1 * has_br as u32;
//         }
//     }

//     boxes
// }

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

fn find(s: usize, e: usize, coords: &Coords, c: usize) -> Option<usize> {
    // Note: branchless search is faster for this case.

    // find index of first value with (row, col) where col > c
    (s..e).find(|i| coords[*i].1 > c)
}

// fn find(s: usize, e: usize, coords: &Coords, c: usize) -> Option<usize> {
//     // Note: this assumes that there is at least one i \in [s, e]
//     // such that coords[i].1 == c
//     // But we can assume this anyways.

//     // println!("Looking for c = {c} in:");
//     // (s..e).for_each(|i| println!("  {i}: {:?}", coords[i]));

//     fn mid(i: usize, j: usize) -> usize {
//         i + (j - i) / 2
//     }

//     let mut l = s;
//     let mut r = e - 1;
//     let mut m;
//     let mut res: Option<usize> = None;

//     while l <= r {
//         m = mid(l, r);
//         let mc = coords[m].1;

//         if mc <= c {
//             l = m + 1;
//         } else {
//             // found an element larger than c!
//             // save the result and keep scanning.
//             r = m - 1;
//             res = Some(m);
//         }
//     }
//     res
// }

// fn oob(p: &(usize, i32)) -> bool {
//     p.1 < 0 || p.0 >= ROWS || p.1 >= COLS as i32
// }

fn part_2(inp: &str) -> u32 {
    // get data
    let (coords, row_start, row_count, grid) = make_data(inp);

    // NOTE: instead of performing a search for each
    // candidate row to get first tree past col, we
    // could just make a grid of "next" index.

    let mut boxes = 0;
    for &(top, left) in coords.iter() {
        // 1. c <= cols - l
        // 2. r <= l
        // 3. r < ROWS - t
        let max_c = COLS - left - 1;
        let max_r = min(left + 1, ROWS - top);

        for r in 0..max_r {
            let row = top + r;

            // get indices of this row
            let start = row_start[row];
            let end = start + row_count[row];

            // scan the coords for the first tree to the right.
            let Some(right_start) = find(start, end, &coords, left) else {
                // No candidate trees found on row.
                continue;
            };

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
