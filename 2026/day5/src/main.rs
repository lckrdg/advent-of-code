use utils::structs::stopwatch::{ ReportDuration, Stopwatch };
use std::{ collections::HashSet, str::FromStr };

fn main() -> Result<(), std::io::Error> {
    let mut watch = Stopwatch::new();
    let input_path = std::path::Path
        ::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("input");
    let input = std::fs::read_to_string(input_path)?;
    watch.start();
    println!("1. {} ({})", part1(&parse_input(&input)), watch.lap().report());
    println!("2. {} ({})", part2(&parse_input(&input)), watch.lap().report());
    Ok(())
}

type Input<'a> = Vec<&'a str>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Button {
    Append(String), // [A]
    Mul(u64), // [*A]
    Div(u64), // [/A]
    Replace {
        from: String,
        to: String,
    }, // [A->B]
    Oct, // [oct]
    Backspace, // [bksp]
}

impl Button {
    /// Apply this button to the displayed value.
    fn apply(&self, v: u64) -> Option<u64> {
        match self {
            Button::Append(a) => format!("{v}{a}").parse().ok(),
            Button::Mul(a) => v.checked_mul(*a),
            Button::Div(a) => v.checked_div(*a),
            Button::Replace { from, to } => v.to_string().replace(from.as_str(), to).parse().ok(),
            Button::Oct => format!("{v:o}").parse().ok(),
            Button::Backspace => Some(v / 10),
        }
    }
}

impl FromStr for Button {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .trim()
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("not a button: {s}"))?;

        Ok(match inner {
            "oct" => Button::Oct,
            "bksp" => Button::Backspace,
            _ if inner.contains("->") => {
                let (from, to) = inner.split_once("->").unwrap();
                Button::Replace { from: from.into(), to: to.into() }
            }
            _ if inner.starts_with('*') =>
                Button::Mul(inner[1..].parse().map_err(|e| format!("{e}"))?),
            _ if inner.starts_with('/') =>
                Button::Div(inner[1..].parse().map_err(|e| format!("{e}"))?),
            _ => Button::Append(inner.into()),
        })
    }
}

fn parse_input(input: &str) -> Input<'_> {
    input
        .split_whitespace()
        .filter(|line| !line.trim().is_empty())
        .collect()
}

fn part1(input: &Input) -> i64 {
    let mut levels: Vec<HashSet<u64>> = Vec::new();
    let mut start = HashSet::new();
    start.insert(0u64);
    levels.push(start);
    for depth in 0..3 {
        let mut next = HashSet::new();
        for &v in &levels[depth] {
            let buttons = input
                .iter()
                .map(|s| s.parse::<Button>().unwrap())
                .collect::<Vec<_>>();
            for b in buttons {
                if let Some(new_value) = b.apply(v) {
                    next.insert(new_value);
                }
            }
        }
        levels.push(next);
    }
    let all: HashSet<u64> = levels.into_iter().flatten().collect();
    all.iter().sum::<u64>() as i64
}

fn part2(input: &Input) -> i64 {
    let buttons = input
        .iter()
        .map(|s| s.parse::<Button>().unwrap())
        .collect::<Vec<_>>();
    let limit = 9999u64;
    let mut seen = HashSet::from([0u64]);
    let mut frontier = vec![0u64];

    while !frontier.is_empty() {
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().filter_map(move |b| b.apply(v)))
            .filter(|&n| n <= limit)
            .filter(|&n| seen.insert(n))
            .collect();
    }

    seen.into_iter().sum::<u64>() as i64
}

#[test]
fn test1() {
    let input = r"[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part1(&parse_input(input)), 4268);
}

#[test]
fn test2() {
    let input = r"[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part2(&parse_input(input)), 35332647);
}
