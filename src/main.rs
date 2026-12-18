macro_rules! timed_part {
    ($part:expr, $call:expr) => {{
        let start = std::time::Instant::now();
        let result = $call;
        let elapsed_ms = start.elapsed().as_secs_f64() * 1_000.0;
        println!("Part {}: {result:<16} {elapsed_ms:>12.6} ms", $part);
    }};
}

mod day_1;
mod day_2;
mod day_3;

use day_1::day_1;
use day_2::day_2;
use day_3::day_3;

fn print_day(i: i32) {
    println!("--- Day {} ---", i);
}

fn main() {
    print_day(1);
    day_1("data/day_1.txt");
    print_day(2);
    day_2("data/day_2.txt");
    print_day(3);
    day_3("data/day_3.txt");
}
