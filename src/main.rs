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
