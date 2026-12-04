use std::{collections::HashMap, hash::Hash, num::ParseIntError};

#[macro_export]
macro_rules! timeit {
    ($label: expr, $expr:expr) => {{
        let start = std::time::Instant::now();
        let result = $expr;
        println!("\t{}: {} Took: {:?}", $label, result, start.elapsed());
        result
    }};
}

pub fn read_lines(input: &str) -> Vec<&str> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect()
}

pub fn parse_bool_grid<Pred>(input: &str, mut pred: Pred) -> Vec<Vec<bool>>
where
    Pred: FnMut(char) -> Option<bool>,
{
    input
        .lines()
        .map(|line| line.chars())
        .map(|chars| {
            chars
                .map(|c| if let Some(b) = pred(c) { b } else { false })
                .collect::<Vec<bool>>()
        })
        .collect::<Vec<Vec<bool>>>()
}

pub fn parse_usize_lines(input: &str) -> Result<Vec<usize>, ParseIntError> {
    input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| line.parse())
        .collect()
}

pub fn get_frequencies<T, I>(iter: I) -> HashMap<T, usize>
where
    T: Eq + Hash,
    I: IntoIterator<Item = T>,
{
    let mut out = HashMap::new();

    for val in iter {
        *out.entry(val).or_default() += 1;
    }

    out
}
