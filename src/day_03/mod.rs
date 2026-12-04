use std::{
    cmp::max,
    collections::{BTreeSet, HashSet},
};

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

type Point = (isize, isize);

fn collect_true_points(grid: &[Vec<bool>]) -> (Vec<Point>, HashSet<Point>) {
    let mut points = Vec::new();
    let mut set = HashSet::new();

    for (x, row) in grid.iter().enumerate() {
        for (y, &val) in row.iter().enumerate() {
            if val {
                let pt = (x as isize, y as isize);
                points.push(pt);
                set.insert(pt);
            }
        }
    }

    (points, set)
}

/// Finds all distinct squares (any rotation) whose 4 corners are `true` in `grid`.
pub fn find_rotated_squares(grid: &[Vec<bool>]) -> Vec<[Point; 4]> {
    let (points, set) = collect_true_points(grid);
    let mut seen: BTreeSet<[Point; 4]> = BTreeSet::new();

    for i in 0..points.len() {
        let (x1, y1) = points[i];
        for j in (i + 1)..points.len() {
            let (x2, y2) = points[j];
            let dx = x2 - x1;
            let dy = y2 - y1;

            // Both 90-degree perpendicular orientations for side (x1, y1) -> (x2, y2)
            let orientations = [
                [(x1, y1), (x2, y2), (x2 - dy, y2 + dx), (x1 - dy, y1 + dx)],
                [(x1, y1), (x2, y2), (x2 + dy, y2 - dx), (x1 + dy, y1 - dx)],
            ];

            for mut corners in orientations {
                if corners[2..].iter().all(|pt| set.contains(pt)) {
                    corners.sort_unstable();
                    seen.insert(corners);
                }
            }
        }
    }

    seen.into_iter().collect()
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
        let input = parse_bool_grid(INPUT, |c| {
            if c == NO_TREE {
                Some(false)
            } else if c == TREE {
                Some(true)
            } else {
                None
            }
        });

        find_rotated_squares(&input).len().to_string()
    }
}
