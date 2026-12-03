mod day_01;
mod utils;

fn main() {
    let days = &[("Day 01", day_01::part1, day_01::part2)];

    for (name, p1, p2) in days {
        println!("{name}");
        timeit!("Part 1", p1());
        timeit!("Part 2", p2());
    }
}
