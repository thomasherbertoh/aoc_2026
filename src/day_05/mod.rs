use std::{
    collections::{HashMap, HashSet},
    fmt::Debug,
};

use crate::{Day, utils::read_lines};

const INPUT: &str = include_str!("../../inputs/day_05.txt");

trait Button: Debug {
    fn apply(&self, number: usize) -> usize;
}

#[derive(Debug)]
struct Append {
    digit: usize,
}

#[derive(Debug)]
struct Multiply {
    digit: usize,
}

#[derive(Debug)]
struct Divide {
    digit: usize,
}

#[derive(Debug)]
struct Replace {
    from: char,
    to: char,
}

#[derive(Debug)]
struct ToOct {}

#[derive(Debug)]
struct Backspace {}

impl Button for Append {
    fn apply(&self, number: usize) -> usize {
        number * 10 + self.digit
    }
}

impl Button for Multiply {
    fn apply(&self, number: usize) -> usize {
        number * self.digit
    }
}

impl Button for Divide {
    fn apply(&self, number: usize) -> usize {
        number / self.digit
    }
}

impl Button for Replace {
    fn apply(&self, number: usize) -> usize {
        if self.from == self.to {
            number
        } else {
            number
                .to_string()
                .chars()
                .map(|c| if c == self.from { self.to } else { c })
                .fold(0usize, |acc, ch| {
                    acc.checked_mul(10)
                        .unwrap()
                        .checked_add(ch.to_digit(10).unwrap() as usize)
                        .unwrap()
                })
        }
    }
}

impl Button for ToOct {
    fn apply(&self, number: usize) -> usize {
        // :o formats as octal
        format!("{:o}", number).parse().unwrap()
    }
}

impl Button for Backspace {
    fn apply(&self, number: usize) -> usize {
        number / 10
    }
}

pub struct Day05;

impl Day for Day05 {
    fn name(&self) -> &'static str {
        "Day 05"
    }

    fn part1(&self) -> String {
        let buttons = parse_buttons(
            read_lines(INPUT)
                .first()
                .unwrap()
                .split(" ")
                .map(|s| s[1..s.len() - 1].to_string())
                .collect::<Vec<String>>(),
        );

        let mut possible_numbers = HashSet::new();
        possible_numbers.insert(0);
        push_buttons(
            &buttons,
            &mut possible_numbers,
            &mut HashMap::new(),
            0,
            0,
            &|pressed| 3 == pressed,
            &|_| true,
        );

        format!("{:?}", possible_numbers.iter().sum::<usize>())
    }

    fn part2(&self) -> String {
        let buttons = parse_buttons(
            read_lines(INPUT)
                .first()
                .unwrap()
                .split(" ")
                .map(|s| s[1..s.len() - 1].to_string())
                .collect::<Vec<String>>(),
        );

        let mut possible_numbers = HashSet::new();
        possible_numbers.insert(0);
        push_buttons(
            &buttons,
            &mut possible_numbers,
            &mut HashMap::new(),
            0,
            0,
            &|_| false,
            &|number| number < 10000,
        );

        format!("{:?}", possible_numbers.iter().sum::<usize>())
    }
}

fn parse_buttons(strings: Vec<String>) -> Vec<Box<dyn Button>> {
    let mut buttons: Vec<Box<dyn Button>> = Vec::new();

    for s in strings {
        if 1 == s.len() {
            buttons.push(Box::new(Append {
                digit: s.parse().unwrap(),
            }));
        } else if 2 == s.len() {
            buttons.push(match s.chars().next() {
                Some('*') => Box::new(Multiply {
                    digit: s.chars().nth(1).unwrap().to_digit(10).unwrap() as usize,
                }),
                Some('/') => Box::new(Divide {
                    digit: s.chars().nth(1).unwrap().to_digit(10).unwrap() as usize,
                }),
                v => panic!("Expected '*' or '/', but found {:?} instead.", v),
            });
        } else if "oct".eq_ignore_ascii_case(&s) {
            buttons.push(Box::new(ToOct {}));
        } else if "bksp".eq_ignore_ascii_case(&s) {
            buttons.push(Box::new(Backspace {}));
        } else {
            buttons.push(Box::new(Replace {
                from: s.chars().next().unwrap(),
                to: s.chars().nth(3).unwrap(),
            }));
        }
    }

    buttons
}

fn push_buttons<PressCheck, ValidCheck>(
    buttons: &Vec<Box<dyn Button>>,
    possible_numbers: &mut HashSet<usize>,
    best_presses: &mut HashMap<usize, usize>,
    pressed: usize,
    number: usize,
    enough_presses: &PressCheck,
    number_valid: &ValidCheck,
) where
    PressCheck: Fn(usize) -> bool,
    ValidCheck: Fn(usize) -> bool,
{
    // Pushed enough buttons already
    if enough_presses(pressed) {
        return;
    }

    if let Some(&prev_best) = best_presses.get(&number)
        && pressed >= prev_best
    {
        return;
    }

    best_presses.insert(number, pressed);

    // Try pushing every button
    for button in buttons {
        let new_number = button.apply(number);
        if new_number != number && number_valid(new_number) {
            possible_numbers.insert(new_number);
            if let Some(pressed) = pressed.checked_add(1) {
                push_buttons(
                    buttons,
                    possible_numbers,
                    best_presses,
                    pressed,
                    new_number,
                    enough_presses,
                    number_valid,
                );
            }
        }
    }
}
