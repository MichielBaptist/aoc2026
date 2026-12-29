macro_rules! timed_part {
    ($part:expr, $call:expr) => {{
        let start = std::time::Instant::now();
        let result = $call;
        let elapsed_ms = start.elapsed().as_secs_f64() * 1_000.0;
        println!("Part {}: {result:<16} {elapsed_ms:>12.6} ms", $part);
    }};
}

macro_rules! day {
    ($f:ident) => {{
        println!("--- {} ---", stringify!($f));
        $f(concat!("data/", stringify!($f), ".txt"));
    }};
}

mod day_1;
mod day_10;
mod day_11;
mod day_2;
mod day_3;
mod day_4;
mod day_5;
mod day_6;
mod day_7;
mod day_8;
mod day_9;

use day_1::day_1;
use day_2::day_2;
use day_3::day_3;
use day_4::day_4;
use day_5::day_5;
use day_6::day_6;
use day_7::day_7;
use day_8::day_8;
use day_9::day_9;
use day_10::day_10;
use day_11::day_11;

fn main() {
    day!(day_1);
    day!(day_2);
    day!(day_3);
    day!(day_4);
    day!(day_5);
    day!(day_6);
    day!(day_7);
    day!(day_8);
    day!(day_9);
    day!(day_10);
    day!(day_11);
}
