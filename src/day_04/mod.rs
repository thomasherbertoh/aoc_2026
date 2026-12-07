use crate::{Day, utils::read_lines};

const INPUT: &str = include_str!("../../inputs/day_04.txt");

pub struct Day04;

impl Day for Day04 {
    fn name(&self) -> &'static str {
        "Day 04"
    }

    fn part1(&self) -> String {
        format!(
            "{}",
            read_lines(INPUT)
                .iter()
                .map(|barcode| min_instruction_len(barcode).unwrap())
                .sum::<usize>()
        )
    }

    fn part2(&self) -> String {
        format!("{}", {
            min_instruction_len(
                &read_lines(INPUT)
                    .iter()
                    .fold(String::new(), |mut acc, line| {
                        acc.push_str(line);
                        acc
                    }),
            )
            .unwrap()
        })
    }
}

fn min_instruction_len(barcode: &str) -> Option<usize> {
    let chars = barcode.chars().collect::<Vec<char>>();
    let n = chars.len();
    if 0 == n {
        return None;
    }

    for len in 1..=n {
        let mut bucket_char = vec![None; len];
        let mut valid = true;

        for (ind, &ch) in chars.iter().enumerate() {
            if '?' == ch {
                continue;
            }
            let slot = &mut bucket_char[ind % len];
            match *slot {
                Some(existing) if existing != ch => {
                    valid = false;
                    break;
                }
                Some(_) => {}
                None => *slot = Some(ch),
            }
        }
        if valid {
            return Some(len);
        }
    }

    None
}
