pub fn day_4(inp: &str) {
    timed_part!(1, part_1(inp));
    timed_part!(1, part_1_simple(inp));
    timed_part!(2, part_2(inp));
}

const R: u8 = 0;
const O: u8 = 1;
const Y: u8 = 2;
const G: u8 = 3;
const B: u8 = 4;
const V: u8 = 5;
const Q: u8 = 6;

// mapping of symbols to num
const BYTE_TO_IDX: [u8; 256] = {
    let mut table = [Q; 256];
    table[b'r' as usize] = R;
    table[b'o' as usize] = O;
    table[b'y' as usize] = Y;
    table[b'g' as usize] = G;
    table[b'b' as usize] = B;
    table[b'v' as usize] = V;
    table
};

fn to_u64(l: &[u8]) -> (u64, u8, u8) {
    let mut n = 0; // mask
    let mut s = 0; // size
    let mut counts = [0; 6]; // counts

    // println!("{l}");
    for (i, chunk) in l
        .iter()
        .map(|&b| BYTE_TO_IDX[b as usize])
        .enumerate()
        .filter(|(_, s)| *s < 6)
    {
        // Set bit
        let bit = chunk as u32 * 8 + i as u32;
        // let c = to_char(chunk);

        // println!("  Index: {i}. Char: {c}. Chunk: {chunk}. Bit: {bit:<2}");
        n |= 1 << bit;
        s = i + 1;
        counts[chunk as usize] += 1;
    }

    let u = counts.iter().filter(|&&e| e > 0).count();

    // println!("{l}");
    // show_bar(n);
    // println!("size:   {s}");highest_val
    // println!("unique: {u}");
    // println!();

    (n, s as u8, u as u8)
}

const RMASK: [u8; 9] = [
    0b00000000, // 0
    0b00000001, // 1
    0b00000011, //
    0b00000111, //
    0b00001111, //
    0b00011111, //
    0b00111111, //
    0b01111111, //
    0b11111111, // 8
];

const BASE_IDX: [usize; 6] = [
    0,  // size = 2
    4,  // size = 3
    7,  // size = 4
    9,  // size = 5
    11, // size = 6
    13, // suze = 7
];

const NSHIFTS: [usize; 6] = [4, 3, 2, 2, 2, 2];

const SYMBOL_MASK: [u64; 6] = [
    0xFF << 0 * 8, // r
    0xFF << 1 * 8, // o
    0xFF << 2 * 8, // y
    0xFF << 3 * 8, // g
    0xFF << 4 * 8, // b
    0xFF << 5 * 8, // v
];

// can be used with u8 to repeat a pattern
// 0xAB * 0x_01_01 = 0x_AB_AB
const REPEAT: u64 = 0x_0101_0101_0101_0101;

fn shift_matrix() -> [u64; 15] {
    let mut shifts = [0; 15];
    for s in 2..8 {
        let n = NSHIFTS[s - 2];
        let m = RMASK[s];

        // get mask
        for shift in 0..n {
            let shift_mask = m << (shift * s);
            let idx = BASE_IDX[s - 2] + shift;
            // let d = format!("{:08b}", shift_mask);

            let shift_mask = shift_mask as u64;

            // put into u64, repeat 6 times
            let full_mask = shift_mask * REPEAT;

            shifts[idx] = full_mask;
        }
    }
    shifts
}

fn part_1(inp: &str) -> usize {
    // Core idea:
    // given 1 2 3 4 5 6 7 8
    // stack the pattern in different sizes:
    //
    // 2: 1 2
    //    3 4
    //    5 6
    //    7 8
    // Then or-ing along the rows gives us what
    // symbol you must have at that index.
    // Do this for for all symbols.

    // convert each barcode to u64:
    // [0 -7 ]: mask of r
    // [8 -15]: mask of o
    // [16-23]: mask of y
    // [24-31]: mask of g
    // [32-39]: mask of b
    // [40-47]: mask of v
    let f = std::fs::read(inp).unwrap();

    // make initial shift matrix
    let shifts: [u64; 15] = shift_matrix();

    let bars = f.split(|&b| b == b'\n').map(to_u64);

    let mut total: usize = 0;
    for (bar, bsize, bunique) in bars {
        // println!("Prog: {prog:<8}. bsize: {bsize}. bunique: {bunique}");

        // Branching better than just checking anyways?
        // sanity checks:
        // 1. if n unique == 1, return 1
        // 2. if size == 0 (all ?) return 1
        if (bsize < 2) || (bunique == 1) {
            // println!("  Ignored: {bsize} < 2 || {bunique} == 1");
            total += 1;
            continue;
        }

        // don't need size of 1 since we know is more
        // don't need size of bsize since don't need to check (limit)

        let mut found = false;
        for s in 2..bsize {
            // println!("  Checking size: {s}");

            // start and end mask indices
            // Note: size 0 and 1 don't have masks (trivial cases)
            let idx: usize = s as usize - 2;
            let start = BASE_IDX[idx];
            let end = start + NSHIFTS[idx];

            // println!("    Bar     {bar:064b}");

            // collapse rows to get the required positions
            // for each symbol.
            let required = (start..end)
                .map(|i| shifts[i])
                .enumerate()
                .fold(0u64, |acc, (j, m)| acc | ((m & bar) >> (j * s as usize)));

            let mut acc = 0u8;
            let mut val = 0u8;
            for chunk in 0..6 {
                let m = SYMBOL_MASK[chunk];
                let part = ((required & m) >> chunk * 8) as u8;

                // accumulate and check overlap
                val |= part & acc;
                acc |= part;
            }

            if val == 0 {
                total += s as usize;
                found = true;
                break;
            }
        }

        // Note: effect of branchless here is almost zero.
        if !found {
            total += bsize as usize;
        }
    }
    total
}

fn smallest_d(buff: &[u8]) -> usize {
    let buff_vec = buff.to_vec();

    // allocate largest possible up front
    // to avoid allocating the buffer for
    // each try of 'd'
    let mut first = vec![None; buff.len()];

    (1..buff.len())
        .find(|&d| scan(&buff_vec, d, &mut first))
        .unwrap_or(buff.len())
}

fn part_1_simple(inp: &str) -> usize {
    std::fs::read(inp)
        .unwrap()
        .split(|&b| b == b'\n')
        .map(smallest_d)
        .sum()
}

fn scan(buff: &Vec<u8>, d: usize, first: &mut Vec<Option<u8>>) -> bool {
    // keep track of first non '?' in each col
    // reset first vec
    for i in 0..d {
        first[i] = None;
    }

    buff.iter().enumerate().all(|(i, &c)| {
        let r = &mut first[i % d];
        if c == b'?' {
            return true;
        } else {
            match *r {
                None => {
                    *r = Some(c);
                    return true;
                }
                Some(v) => return v == c,
            }
        }
    })
}

fn part_2(inp: &str) -> usize {
    let buff: Vec<u8> = std::fs::read(inp)
        .unwrap() // vec<u8>
        .iter()
        .filter(|&&b| b != b'\n')
        .map(|e| *e)
        .collect();

    smallest_d(&buff)
}
