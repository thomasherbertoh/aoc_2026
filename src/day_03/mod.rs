use std::cmp::max;

use crate::{Day, utils::parse_bool_grid};

const INPUT: &str = include_str!("../../inputs/day_03.txt");

const NO_TREE: char = '.';
const TREE: char = '#';

/// `true` if ok, `false` if no
fn bounds_check(x: usize, y: usize, grid: &Vec<Vec<bool>>) -> bool {
    x < grid.len() && y < grid[x].len()
}

/// `true` if square, `false` if no
fn check_square_of_side_n_at_x_y(n: usize, x: usize, y: usize, grid: &Vec<Vec<bool>>) -> bool {
    bounds_check(x, y, grid)
        && grid[x][y]
        && bounds_check(x + n, y, grid)
        && grid[x + n][y]
        && bounds_check(x, y + n, grid)
        && grid[x][y + n]
        && bounds_check(x + n, y + n, grid)
        && grid[x + n][y + n]
}

pub struct Day03;

impl Day for Day03 {
    fn name(&self) -> &'static str {
        "Day 03"
    }

    fn part1(&self) -> String {
        let input = parse_bool_grid(INPUT, |c| {
            if c == NO_TREE {
                Some(false)
            } else if c == TREE {
                Some(true)
            } else {
                None
            }
        });

        let max_square_side = max(input.len(), input.first().unwrap().len());

        let mut count = 0;

        for (x, v) in input.iter().enumerate() {
            for (y, _) in v.iter().enumerate() {
                for n in 1..=max_square_side {
                    count += if check_square_of_side_n_at_x_y(n, x, y, &input) {
                        1
                    } else {
                        0
                    }
                }
            }
        }
        count.to_string()
    }

    fn part2(&self) -> String {
        todo!()
    }
}
