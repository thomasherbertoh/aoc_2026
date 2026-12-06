use crate::{day_01::Day01, day_02::Day02, day_03::Day03, day_04::Day04, day_05::Day05};

mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod utils;

pub trait Day {
    fn name(&self) -> &'static str;
    fn part1(&self) -> String;
    fn part2(&self) -> String;
}

fn main() {
    let days: Vec<Box<dyn Day>> = vec![
        Box::new(Day01),
        Box::new(Day02),
        Box::new(Day03),
        Box::new(Day04),
        Box::new(Day05),
    ];

    for day in &days {
        println!("{}", day.name());
        timeit!("Part 1", day.part1());
        timeit!("Part 2", day.part2());
    }
}
