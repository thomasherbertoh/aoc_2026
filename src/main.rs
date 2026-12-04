mod day_01;
mod day_02;
mod utils;

fn main() {
    let days: &[(&str, fn() -> String, fn() -> String)] = &[
        ("Day 01", day_01::part1, day_01::part2),
        ("Day 02", day_02::part1, day_02::part2),
    ];

    for (name, p1, p2) in days {
        println!("{name}");
        timeit!("Part 1", p1());
        timeit!("Part 2", p2());
    }
}
