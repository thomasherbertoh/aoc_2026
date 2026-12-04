use crate::{
    Day,
    utils::{get_frequencies, read_lines},
};

const INPUT: &str = include_str!("../../inputs/day_02.txt");
pub struct Day02;

const WAYPOINTS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

fn get_furthest(current_char_ind: usize, options: Vec<char>) -> char {
    let mut furthest_jump = 0;
    let mut furthest = 'r';
    for option in &options {
        // The biggest jump is going to the next occurrence of the current char
        if *option == WAYPOINTS[current_char_ind % WAYPOINTS.len()] {
            return *option;
        }

        let mut dist = 0;

        while *option != WAYPOINTS[(current_char_ind + dist) % WAYPOINTS.len()] {
            dist += 1;
        }

        if dist > furthest_jump {
            furthest_jump = dist;
            furthest = *option;
        }
    }
    furthest
}

fn get_dist_from_ind(from_ind: usize, to: char) -> usize {
    let mut dist = 1;
    while to != WAYPOINTS[(from_ind + dist) % WAYPOINTS.len()] {
        dist += 1;
    }
    dist
}

impl Day for Day02 {
    fn name(&self) -> &'static str {
        "Day 02"
    }

    fn part1(&self) -> String {
        let mut out = Vec::new();
        let lines = read_lines(INPUT);
        for program in lines {
            let mut curr_pos = 0;
            let mut total_distance = 0;
            for instruction in program.chars() {
                // if we're already here, we jump straight to the next one as we can't use this one
                if WAYPOINTS[curr_pos % WAYPOINTS.len()] == instruction {
                    total_distance += 6;
                    curr_pos += 6;
                }
                while WAYPOINTS[curr_pos % WAYPOINTS.len()] != instruction {
                    total_distance += 1;
                    curr_pos += 1;
                }
            }
            out.push(total_distance);
        }
        if out.len() > 1 {
            format!("{:?}", out)
        } else {
            out.first().unwrap().to_string()
        }
    }

    fn part2(&self) -> String {
        let mut out = Vec::new();
        let lines = read_lines(INPUT);

        for program in lines {
            let mut curr_pos = 0;
            let mut total_distance = 0;
            let mut frequency_map = get_frequencies(program.chars());
            // while there are letters available
            while frequency_map.keys().len() > 0 {
                // find the furthest available char
                let keys: Vec<&char> = frequency_map.keys().collect();
                let available_chars: Vec<char> = keys.into_iter().copied().collect();
                let furthest = get_furthest(curr_pos, available_chars);

                let distance = get_dist_from_ind(curr_pos, furthest);
                curr_pos += distance;
                total_distance += distance;

                frequency_map
                    .entry(furthest)
                    .and_modify(|entry| *entry -= 1);

                frequency_map.retain(|_, count| *count > 0);
            }
            out.push(total_distance);
        }
        if out.len() > 1 {
            format!("{:?}", out)
        } else {
            out.first().unwrap().to_string()
        }
    }
}
