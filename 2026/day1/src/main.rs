use std::{collections::{HashMap}};

use utils::structs::stopwatch::{ReportDuration, Stopwatch};

fn main() -> Result <(), std::io::Error> {
    let mut watch = Stopwatch::new();
    let input_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("input");
    let input = std::fs::read_to_string(input_path)?;
    println!("1. {} ({})", part1(&parse_input(input.clone())), watch.lap().report());
    println!("2. {} ({})", part2(&parse_input(input.clone())), watch.lap().report());
    Ok(())
}

type Input = Vec<i64>;
type Histogram = HashMap<i64, usize>;

fn part1(input: &Input) -> i64 {
    let mut histogram = Histogram::new();
    input.iter().for_each(|f| *histogram.entry(*f).or_insert(0) += 1);
    let mut sorted_histogram: Vec<(i64, usize)> = histogram.iter().map(|(index, count)| (*index, *count)).collect();
    sorted_histogram.sort_by(|a, b| b.1.cmp(&a.1));
    sorted_histogram.iter().take(3).map(|(index, _)| *index).product::<i64>()
}

fn part2(input: &Input) -> i64 {
   let mut histogram = Histogram::new();
    input.iter().for_each(|f| *histogram.entry(*f).or_insert(0) += 1);
    let mut sorted_histogram: Vec<(i64, usize)> = histogram.iter().map(|(index, count)| (*index, *count)).collect();
    sorted_histogram.sort_by(|a, b| a.1.cmp(&b.1));
    sorted_histogram.iter().take(3).map(|(index, _)| *index).product::<i64>()
}

fn parse_input(input: String) -> Input {
    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap())
        .collect()
}

#[test]
fn test1() {
    let input = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    assert_eq!(186276, part1(&parse_input(input.to_string())));
}

#[test]
fn test2() {
    let input = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    assert_eq!(193050, part2(&parse_input(input.to_string())));
}