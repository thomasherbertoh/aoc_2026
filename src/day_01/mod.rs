use crate::{
    Day,
    utils::{self, get_frequencies},
};

const INPUT: &str = include_str!("../../inputs/day_01.txt");

pub struct Day01;

#[derive(Clone, Copy, Debug, Default)]
struct ValAndOccurrences {
    value: usize,
    occurrences: usize,
}

impl ValAndOccurrences {
    fn default_big() -> Self {
        Self {
            value: usize::MIN,
            occurrences: usize::MAX,
        }
    }

    fn default_small() -> Self {
        Self {
            value: usize::MIN,
            occurrences: usize::MIN,
        }
    }
}

fn get_ind_of_least_frequent(maxes: &[ValAndOccurrences]) -> usize {
    let mut least_frequent = usize::MAX;
    let mut ind = 0;
    for (i, max) in maxes.iter().enumerate() {
        if max.occurrences < least_frequent {
            least_frequent = max.occurrences;
            ind = i;
        }
    }
    ind
}

fn get_ind_of_most_frequent(mins: &[ValAndOccurrences]) -> usize {
    let mut most_frequent = usize::MIN;
    let mut ind = 0;
    for (i, min) in mins.iter().enumerate() {
        if min.occurrences > most_frequent {
            most_frequent = min.occurrences;
            ind = i;
        }
    }
    ind
}

impl Day for Day01 {
    fn name(&self) -> &'static str {
        "Day 01"
    }

    fn part1(&self) -> String {
        let lines = utils::read_lines(INPUT);
        match utils::parse_usize_lines(INPUT) {
            Ok(lines) => {
                // map containing a value and its number of occurrences
                let frequency_map = get_frequencies(lines);

                let mut maxes = [(ValAndOccurrences::default_small()); 3];
                let frequencies: Vec<ValAndOccurrences> = frequency_map
                    .iter()
                    .map(|entry| ValAndOccurrences {
                        value: *entry.0,
                        occurrences: *entry.1,
                    })
                    .collect();

                for frequency in frequencies {
                    let ind = get_ind_of_least_frequent(&maxes);
                    if frequency.occurrences > maxes[ind].occurrences {
                        maxes[ind] = frequency;
                    }
                }

                return maxes.iter().fold(1, |acc, x| acc * x.value).to_string();
            }
            Err(err) => println!("Error while parsing input: {err}"),
        }
        lines.len().to_string()
    }

    fn part2(&self) -> String {
        let lines = utils::read_lines(INPUT);
        match utils::parse_usize_lines(INPUT) {
            Ok(lines) => {
                // map containing a value and its number of occurrences
                let frequency_map = get_frequencies(lines);

                let mut mins = [(ValAndOccurrences::default_big()); 3];
                let frequencies: Vec<ValAndOccurrences> = frequency_map
                    .iter()
                    .map(|entry| ValAndOccurrences {
                        value: *entry.0,
                        occurrences: *entry.1,
                    })
                    .collect();

                for frequency in frequencies {
                    let ind = get_ind_of_most_frequent(&mins);
                    if frequency.occurrences < mins[ind].occurrences {
                        mins[ind] = frequency;
                    }
                }

                return mins.iter().fold(1, |acc, x| acc * x.value).to_string();
            }
            Err(err) => println!("Error while parsing input: {err}"),
        }
        lines.len().to_string()
    }
}
