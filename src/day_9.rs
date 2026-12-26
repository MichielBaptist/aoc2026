use std::{
    collections::HashMap,
    fmt::Display,
    ops::{BitAnd, BitOr, BitOrAssign, BitXor, Not, Shl, Shr},
};

pub fn day_9(inp: &str) {
    timed_part!(1, part_1(inp));
}

const COLS: usize = 140;
const ROWS: usize = 140;
// const COLS: usize = 10;
// const ROWS: usize = 10;

const B: u8 = 0b10000;
const L: u8 = 0b01000;
const R: u8 = 0b00100;
const U: u8 = 0b00010;
const D: u8 = 0b00001;

// type Row = [u64; 3];

#[derive(Debug, Copy, Clone)]
struct Row {
    vals: [u64; 3],
}

impl Row {
    fn full() -> Row {
        Self {
            vals: [u64::MAX; 3],
        }
    }

    fn empty() -> Row {
        Self { vals: [0; 3] }
    }

    fn with_bit(b: usize) -> Row {
        let mut s = Self::empty();
        s.set(b, true);
        s
    }

    fn addr(&self, n: usize) -> (usize, usize) {
        let chunk = n / 64;
        let bit = 63 - n % 64;

        (chunk, bit)
    }

    fn set(&mut self, bit: usize, b: bool) {
        let (i, j) = self.addr(bit);
        self.vals[i] = (self.vals[i] & !(1u64 << j)) | ((b as u64) << j);
    }

    fn get(&self, bit: usize) -> bool {
        let (i, j) = self.addr(bit);
        self.vals[i] & (1u64 << j) > 0
    }

    fn show(&self) {
        print!("{:0>64b}", self.vals[0]);
        print!("{:0>64b}", self.vals[1]);
        print!("{:0>12b}", self.vals[2] >> 52);
        println!();
    }

    fn count_ones(&self) -> u32 {
        self.vals.map(|e| e.count_ones()).iter().sum()
    }
}

impl Shl<usize> for Row {
    type Output = Row;

    fn shl(self, rhs: usize) -> Self::Output {
        let chunk = rhs / 64;
        let off = rhs % 64;
        let mut m = [0u64; 3];

        // For some reason the compiler can
        // optimize this branching to make it really efficient?
        // at least for fixed shifts it seems.

        for i in 0..3 {
            // get source chunk
            let lft_src = i + chunk;
            let rgt_src = lft_src + 1;

            if lft_src < 3 {
                // get the left source chunk and fully
                // shift left, all irrelevant bits are zero.
                m[i] = self.vals[lft_src] << off;
            }

            if off > 0 && rgt_src < 3 {
                // shift right chunk "off" to the right
                // all irrelevant bits are zero
                m[i] |= self.vals[rgt_src] >> (64 - off);
            }
        }

        Row { vals: m }
    }
}

impl Shr<usize> for Row {
    type Output = Row;

    fn shr(self, rhs: usize) -> Self::Output {
        let chunk = rhs / 64;
        let off = rhs % 64;
        let mut m = [0u64; 3];

        // For some reason the compiler can
        // optimize this branching to make it really efficient?
        // at least for fixed shifts it seems.

        for i in 0..3 {
            // source chunk is "chunk" places to the left
            if i >= chunk {
                // shift right, all irrelevant bits are zero.
                m[i] = self.vals[i - chunk] >> off;
            }

            if off > 0 && i > chunk {
                // low "off" bits of the chunk one further left
                // move to the top, all irrelevant bits are zero
                m[i] |= self.vals[i - chunk - 1] << (64 - off);
            }
        }

        Row { vals: m }
    }
}

impl Not for Row {
    type Output = Self;

    fn not(self) -> Self::Output {
        return Self {
            vals: self.vals.map(|e| !e).into(),
        };
    }
}

impl BitAnd for Row {
    type Output = Row;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self {
            vals: [
                self.vals[0] & rhs.vals[0],
                self.vals[1] & rhs.vals[1],
                self.vals[2] & rhs.vals[2],
            ],
        }
    }
}

impl BitOr for Row {
    type Output = Row;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self {
            vals: [
                self.vals[0] | rhs.vals[0],
                self.vals[1] | rhs.vals[1],
                self.vals[2] | rhs.vals[2],
            ],
        }
    }
}

impl BitXor for Row {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        Self {
            vals: std::array::from_fn(|i| self.vals[i] ^ rhs.vals[i]),
        }
    }
}

impl BitOrAssign for Row {
    fn bitor_assign(&mut self, rhs: Self) {
        self.vals[0] |= rhs.vals[0];
        self.vals[1] |= rhs.vals[1];
        self.vals[2] |= rhs.vals[2];
    }
}

fn directions(c: u8) -> u8 {
    match c {
        b'-' => B | L | R,
        b'|' => B | U | D,
        b'J' => B | L | U,
        b'F' => B | R | D,
        b'7' => B | L | D,
        b'L' => B | R | U,
        b'#' => B,
        b'.' => 0u8,
        _ => panic!("Found unknown character..."),
    }
}

const U64: usize = 64usize;

fn parse(
    inp: &str,
) -> (
    [Row; ROWS],
    [Row; ROWS],
    [Row; ROWS],
    [Row; ROWS],
    [Row; ROWS],
) {
    // alloc on stack, ok for now
    let mut l = [Row { vals: [0; 3] }; ROWS];
    let mut r = [Row { vals: [0; 3] }; ROWS];
    let mut u = [Row { vals: [0; 3] }; ROWS];
    let mut d = [Row { vals: [0; 3] }; ROWS];
    let mut b = [Row { vals: [0; 3] }; ROWS];

    // read lines
    let lines = std::fs::read(inp).unwrap();

    for (row, line) in lines.split(|c| *c == b'\n').enumerate() {
        for (col, ch) in line.iter().enumerate() {
            let ds = directions(*ch);

            let b_set = (ds & B) >> 4;
            let l_set = (ds & L) >> 3;
            let r_set = (ds & R) >> 2;
            let u_set = (ds & U) >> 1;
            let d_set = (ds & D) >> 0;

            l[row].set(col, l_set > 0);
            r[row].set(col, r_set > 0);
            u[row].set(col, u_set > 0);
            d[row].set(col, d_set > 0);
            b[row].set(col, b_set > 0);
        }
    }

    (l, r, u, d, b)
}

fn propagate(
    l: &mut [Row; ROWS],
    r: &mut [Row; ROWS],
    u: &mut [Row; ROWS],
    d: &mut [Row; ROWS],
    b: &mut [Row; ROWS],
) {
    let mut changed = true;

    while changed {
        changed = false;

        // propagate down
        for row in 0..(ROWS - 1) {
            u[row + 1] = u[row + 1] | (!b[row + 1] & d[row]);
        }
        // propgate up
        for row in 1..ROWS {
            d[row - 1] = d[row - 1] | (!b[row - 1] & u[row]);
        }
        // propgate left & right
        for row in 0..ROWS {
            r[row] = r[row] | (!b[row] & (l[row] << 1));
            l[row] = l[row] | (!b[row] & (r[row] >> 1));
        }

        // latch "blocked" grid
        for row in 0..ROWS {
            // count how many bits we have in any direction
            let mut acc = Row { vals: [0u64; 3] };

            for mask in [&l, &r, &u, &d] {
                // blocked if already blocked or have at least 2 directions
                let dup = acc & mask[row];

                // get difference of dup and current blocked
                let n_new = (dup & !b[row]).count_ones();

                // latch changed if a new cell is now blocked.
                changed |= n_new > 0;
                b[row] = b[row] | dup;

                // accumulate
                acc = acc | mask[row];
            }
        }

        // show(&l, &r, &u, &d, &b);
        // println!();

        for row in 0..ROWS {
            // Looks for blocked cells, forcing them to
            // be the non blocked positions and update their
            // blocked status (b).
            //
            // latch change if any mask contains 1s

            // left and righ bounds only count for non blocked
            // cels themselves. If you are filled in already
            // mask out the blocked state
            let lb = ((b[row] >> 1) & (!r[row] >> 1) | Row::with_bit(0)) & !b[row];
            let rb = ((b[row] << 1) & (!l[row] << 1) | Row::with_bit(COLS - 1)) & !b[row];

            let ub = if row == 0 {
                Row::full() & !b[row]
            } else {
                b[row - 1] & !d[row - 1] & !b[row]
            };

            let bb = if row >= ROWS - 1 {
                Row::full() & !b[row]
            } else {
                b[row + 1] & !u[row + 1] & !b[row]
            };

            let mut acc = Row::empty();

            let mask = lb & ub;
            acc |= mask;
            r[row] |= mask;
            d[row] |= mask;
            b[row] |= mask;

            let mask = lb & rb;
            acc |= mask;
            u[row] |= mask;
            d[row] |= mask;
            b[row] |= mask;

            let mask = lb & bb;
            acc |= mask;
            u[row] |= mask;
            r[row] |= mask;
            b[row] |= mask;

            let mask = ub & rb;
            acc |= mask;
            d[row] |= mask;
            l[row] |= mask;
            b[row] |= mask;

            let mask = ub & bb;
            acc |= mask;
            l[row] |= mask;
            r[row] |= mask;
            b[row] |= mask;

            let mask = rb & bb;
            acc |= mask;
            l[row] |= mask;
            u[row] |= mask;
            b[row] |= mask;

            // latch changed
            changed |= acc.count_ones() > 0;
        }
    }
}

fn to_char(l: bool, r: bool, u: bool, d: bool, b: bool) -> char {
    // println!("{} {} {} {} {}", l, r, u, d, b);
    match (l, r, u, d, b) {
        (false, false, false, false, true) => '#',
        (true, true, false, false, _) => '-',
        (true, false, true, false, _) => 'J',
        (true, false, false, true, _) => '7',
        (false, true, true, false, _) => 'L',
        (false, true, false, true, _) => 'F',
        (false, false, true, true, _) => '|',

        // partial
        // (true, false, false, false, _) => 'l',
        // (false, true, false, false, _) => 'r',
        // (false, false, true, false, _) => 'u',
        // (false, false, false, true, _) => 'd',
        (.., false) => '.',
        _ => panic!(),
    }
}

fn show(l: &[Row; ROWS], r: &[Row; ROWS], u: &[Row; ROWS], d: &[Row; ROWS], b: &[Row; ROWS]) {
    for row in 0..ROWS {
        for col in 0..COLS {
            print!(
                "{}",
                to_char(
                    l[row].get(col),
                    r[row].get(col),
                    u[row].get(col),
                    d[row].get(col),
                    b[row].get(col),
                )
            );
        }
        println!();
    }
}

fn cell_cost(l: bool, r: bool, u: bool, d: bool) -> usize {
    match (l, r, u, d) {
        (false, false, true, true) => 2,  // |
        (true, true, false, false) => 3,  // -
        (false, true, false, true) => 5,  // F
        (true, false, false, true) => 7,  // 7
        (false, true, true, false) => 11, // L
        (true, false, true, false) => 13, // J
        _ => 0,                           // . or #
    }
}

fn grid_cost(l: &[Row; ROWS], r: &[Row; ROWS], u: &[Row; ROWS], d: &[Row; ROWS]) -> usize {
    let mut cost = 0;
    for row in 0..ROWS {
        for col in 0..COLS {
            let ccost = cell_cost(
                l[row].get(col),
                r[row].get(col),
                u[row].get(col),
                d[row].get(col),
            );
            cost += (1 + row + col * 1000) * ccost;
        }
    }
    cost
}

fn part_1(inp: &str) -> usize {
    let (mut l, mut r, mut u, mut d, mut b) = parse(inp);

    // show(&l, &r, &u, &d, &b);
    // println!();
    propagate(&mut l, &mut r, &mut u, &mut d, &mut b);
    show(&l, &r, &u, &d, &b);
    // b[0].show();

    // for row in 0..COLS {
    //     b[row].show();
    // }

    grid_cost(&l, &r, &u, &d)
}
