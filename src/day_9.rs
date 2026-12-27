use std::{
    collections::{HashSet, VecDeque},
    ops::{BitAnd, BitOr, BitOrAssign, Not, Shl, Shr},
};

pub fn day_9(inp: &str) {
    timed_part!(1, part_1(inp));
    // timed_part!(2, part_2(inp));
}

// const COLS: usize = 140;
// const ROWS: usize = 140;
const COLS: usize = 10;
const ROWS: usize = 10;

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
            l[row].set(col, (ds & L) > 0);
            r[row].set(col, (ds & R) > 0);
            u[row].set(col, (ds & U) > 0);
            d[row].set(col, (ds & D) > 0);
            b[row].set(col, (ds & B) > 0);
        }
    }

    (l, r, u, d, b)
}

fn propagate(
    l: &[Row; ROWS],
    r: &[Row; ROWS],
    u: &[Row; ROWS],
    d: &[Row; ROWS],
    b: &[Row; ROWS],
    s: usize,
    e: usize,
) -> (
    [Row; ROWS],
    [Row; ROWS],
    [Row; ROWS],
    [Row; ROWS],
    [Row; ROWS],
) {
    let mut changed = true;

    // copy
    let mut l = *l;
    let mut r = *r;
    let mut u = *u;
    let mut d = *d;
    let mut b = *b;

    while changed {
        changed = false;

        // propagate down
        for row in s..e.min(ROWS - 1) {
            u[row + 1] |= !b[row + 1] & d[row];
        }
        // propgate up
        for row in s.max(1)..ROWS {
            d[row - 1] |= !b[row - 1] & u[row];
        }
        // propgate left & right
        for row in s..e {
            r[row] |= !b[row] & (l[row] << 1);
            l[row] |= !b[row] & (r[row] >> 1);
        }

        // latch "blocked" grid
        for row in s..e {
            // count how many bits we have in any direction
            let mut acc = Row { vals: [0u64; 3] };

            for mask in [&l, &r, &u, &d] {
                // blocked if already blocked or have at least 2 directions
                let dup = acc & mask[row];

                // get difference of dup and current blocked
                let n_new = (dup & !b[row]).count_ones();

                // latch changed if a new cell is now blocked.
                changed |= n_new > 0;
                b[row] |= dup;

                // accumulate
                acc |= mask[row];
            }
        }

        // show(&l, &r, &u, &d, &b);
        // println!();

        for row in s..e {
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

    (l, r, u, d, b)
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
    let (l, r, u, d, b) = parse(inp);
    let (l, r, u, d, b) = propagate(&l, &r, &u, &d, &b, 0, ROWS);
    grid_cost(&l, &r, &u, &d)
}

fn in_bound((i, j): &(isize, isize)) -> bool {
    0 <= *i && *i < ROWS as isize && 0 <= *j && *j < COLS as isize
}

fn find_empty(r: usize, c: usize, b: &[Row; ROWS]) -> HashSet<(usize, usize)> {
    // find fully connected hole
    let mut queue = VecDeque::from([(r, c)]);
    let mut visit: HashSet<(usize, usize)> = HashSet::new();
    while let Some((i, j)) = queue.pop_front() {
        // println!("{i},{j}");
        // stop loops
        if visit.contains(&(i, j)) {
            continue;
        }

        // to isize
        let irow = i as isize;
        let icol = j as isize;

        visit.insert((i, j));
        let neigbours = [(-1, 0), (0, 1), (1, 0), (0, -1)]
            .into_iter()
            .map(|(k, l)| (irow + k, icol + l))
            .filter(in_bound)
            .map(|(k, l)| (k as usize, l as usize))
            .filter(|(k, l)| !b[*k].get(*l));

        queue.extend(neigbours);
    }

    visit
}

fn find_states(
    l: &[Row; ROWS],
    r: &[Row; ROWS],
    u: &[Row; ROWS],
    d: &[Row; ROWS],
    b: &[Row; ROWS],
    (i, j): (usize, usize),
) -> Vec<(bool, bool, bool, bool)> {
    let blocked = b[i].get(j);

    // own: is this direction already set on the cell itself
    // neighbour: None if out of bounds, else (is blocked, points back at us)
    let fits = |side: bool, own: bool, neighbour: Option<(bool, bool)>| {
        let own_ok = if blocked { side == own } else { side || !own };
        let neighbour_ok = match neighbour {
            None => !side,
            Some((true, back)) => side == back,
            Some((false, _)) => true,
        };
        own_ok && neighbour_ok
    };

    let left = (j > 0).then(|| (b[i].get(j - 1), r[i].get(j - 1)));
    let right = (j + 1 < COLS).then(|| (b[i].get(j + 1), l[i].get(j + 1)));
    let up = (i > 0).then(|| (b[i - 1].get(j), d[i - 1].get(j)));
    let down = (i + 1 < ROWS).then(|| (b[i + 1].get(j), u[i + 1].get(j)));

    [
        (true, true, false, false),
        (true, false, true, false),
        (true, false, false, true),
        (false, true, true, false),
        (false, true, false, true),
        (false, false, true, true),
    ]
    .into_iter()
    .filter(|&(sl, sr, su, sd)| {
        fits(sl, l[i].get(j), left)
            && fits(sr, r[i].get(j), right)
            && fits(su, u[i].get(j), up)
            && fits(sd, d[i].get(j), down)
    })
    .collect()
}

fn part_2(inp: &str) -> usize {
    let (l, r, u, d, b) = parse(inp);
    let (l, r, u, d, b) = propagate(&l, &r, &u, &d, &b, 0, ROWS);

    show(&l, &r, &u, &d, &b);
    println!();
    // show filled mask
    for row in 0..ROWS {
        b[row].show();
    }
    println!();

    let mut final_l = l;
    let mut final_r = r;
    let mut final_u = u;
    let mut final_d = d;
    let mut final_b = b;

    // find all holes and fill
    for row in 0..ROWS {
        for col in 0..COLS {
            if final_b[row].get(col) {
                continue;
            }

            let empty = find_empty(row, col, &final_b);

            // for this hole, do bfs
            let row_min = empty.iter().map(|(i, _)| *i).min().unwrap();
            let row_max = empty.iter().map(|(i, _)| *i).max().unwrap();
            let mut queue = VecDeque::from([(final_l, final_r, final_u, final_d, final_b, empty)]);
            let mut valid = false;
            while let Some((ls, rs, us, ds, bs, es)) = queue.pop_front() {
                // find next empty
                let Some(&p) = es.iter().min() else {
                    valid = true;

                    // update finals...
                    final_l = ls;
                    final_r = rs;
                    final_u = us;
                    final_d = ds;
                    final_b = bs;
                    break;
                };

                // find possible states of this cell
                let possible = find_states(&ls, &rs, &us, &ds, &bs, p);

                if possible.is_empty() {
                    // found empty with no valid states...
                    // only this branch is dead, others may still work
                    continue;
                }
                for (sl, sr, su, sd) in possible {
                    // copy state and set correct bits
                    let (mut nl, mut nr, mut nu, mut nd, mut nb) = (ls, rs, us, ds, bs);
                    let (i, j) = p;
                    nl[i].set(j, sl);
                    nr[i].set(j, sr);
                    nu[i].set(j, su);
                    nd[i].set(j, sd);
                    nb[i].set(j, true);

                    // propagate state and check
                    // propagte within min and max rows
                    let (nl, nr, nu, nd, nb) =
                        propagate(&nl, &nr, &nu, &nd, &nb, row_min, row_max + 1);

                    // every cell we were still filling needs a valid shape
                    if es
                        .iter()
                        .any(|&c| find_states(&nl, &nr, &nu, &nd, &nb, c).is_empty())
                    {
                        continue;
                    }

                    // update empty cell set for this new state
                    let nes = es.iter().copied().filter(|&(i, j)| !nb[i].get(j)).collect();

                    // append new state to queue
                    queue.push_back((nl, nr, nu, nd, nb, nes));
                }
            }

            if !valid {
                // noticifes me something is wrong...
                // since this should never happen
                panic!();
            }
        }
    }

    grid_cost(&final_l, &final_r, &final_u, &final_d)
}
