use utils::structs::stopwatch::{ ReportDuration, Stopwatch };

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
    let input_path_2 = std::path::Path
        ::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("input2");
    let input = std::fs::read_to_string(input_path)?;
    let input2 = std::fs::read_to_string(input_path_2)?;
    watch.start();
    println!("1. {} ({})", part1(&parse_input(&input)), watch.lap().report());
    println!("2. {} ({})", part2(&parse_input(&input2)), watch.lap().report());
    Ok(())
}

type Input<'a> = Vec<&'a str>;

fn parse_input(input: &str) -> Input<'_> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.trim().is_empty())
        .collect()
}

fn part1(_input: &Input) -> i64 {
    let mut p = 0;
    for barcode in _input {
        let n = barcode.len() as i64;
        p += (1..=n)
            .find(|&predicate| {
                let mut slot = vec![b'?'; predicate as usize];
                barcode
                    .as_bytes()
                    .iter()
                    .enumerate()
                    .all(|(i, &ch)| {
                        if ch == b'?' {
                            return true;
                        }
                        let k = i % (predicate as usize);
                        if slot[k] == b'?' {
                            slot[k] = ch;
                            true
                        } else {
                            slot[k] == ch
                        }
                    })
            })
            .unwrap_or(1);
    }
    p
}

fn part2(_input: &Input) -> i64 {
    part1(_input)
}

#[test]
fn test1() {
    let input = r"
    o??v???y
";
    assert_eq!(part1(&parse_input(input)), 5);
}

#[test]
fn test2() {
    let input = r"
    ??bg?v??
";
    assert_eq!(part2(&parse_input(input)), 0);
}
