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
    let input = std::fs::read_to_string(input_path)?;
    watch.start();
    println!("1. {} ({})", part1(&parse_input(&input)), watch.lap().report());
    println!("2. {} ({})", part2(&parse_input(&input)), watch.lap().report());
    Ok(())
}

type Input<'a> = Vec<&'a str>;

fn parse_input(input: &str) -> Input<'_> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect()
}

fn part1(_input: &Input) -> i64 {
    let grid = _input.as_slice();
    let rows = grid.len();
    let mut count = 0;

    let mut cols = Vec::new();

    for (r, row) in grid.iter().enumerate() {
        cols.clear();
        for (c, b) in row.bytes().enumerate() {
            if b == b'#' {
                cols.push(c);
            }
        }

        // Treat every pair of trees (c1, c2) on row `r` as the top edge of a square.
        for i in 0..cols.len() {
            let c1 = cols[i];
            for &c2 in &cols[i + 1..] {
                let side = c2 - c1;
                let bottom = r + side;

                // `cols` is sorted, so larger `c2` only makes `bottom` larger.
                if bottom >= rows {
                    break;
                }

                let bottom_row = grid[bottom].as_bytes();
                if bottom_row[c1] == b'#' && bottom_row[c2] == b'#' {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(_input: &Input) -> i64 {
    let grid = _input.as_slice();
    let rows = grid.len();
    let mut trees = Vec::new();

    // Collect all tree coordinates in row-major order (guarantees `r2 >= r1` for `i < j`).
    for (r, row) in grid.iter().enumerate() {
        for (c, b) in row.bytes().enumerate() {
            if b == b'#' {
                trees.push((r, c));
            }
        }
    }

    let mut count = 0;

    for i in 0..trees.len() {
        let (r1, c1) = trees[i];

        for &(r2, c2) in &trees[i + 1..] {
            let dr = r2 - r1;

            // `trees` is sorted by row, so `dr` only increases from here.
            // Once `dr > c1`, `c1 - dr` falls off the left edge for all remaining trees.
            if dr > c1 {
                break;
            }

            // Canonical clockwise edge requires `dr >= 0` (guaranteed) and `dc > 0`.
            // Every square has exactly one edge in this quadrant, preventing 4x double-counting.
            if c2 <= c1 {
                continue;
            }
            let dc = c2 - c1;

            // Rotating edge `(dr, dc)` 90° clockwise gives perpendicular vector `(dc, -dr)`.
            // Since `r1 <= r2`, checking `r2 + dc < rows` covers both new corners' rows.
            if r2 + dc >= rows {
                continue;
            }

            let d_is_tree = grid[r1 + dc].as_bytes()[c1 - dr] == b'#';
            let c_is_tree = grid[r2 + dc].as_bytes()[c2 - dr] == b'#';
            if d_is_tree && c_is_tree {
                count += 1;
            }
        }
    }

    count
}

#[test]
fn test1() {
    let input = r"#.#.#
.....
#.#.#
.....
#.#.#
";
    assert_eq!(part1(&parse_input(input)), 5);
}

#[test]
fn test2() {
    let input = r"#####
#####
#####
#####
#####
";
    assert_eq!(part1(&parse_input(input)), 30);
}

#[test]
fn test3() {
    let input = r"#######
#######
#######
#######
#######
#######
#######
";
    assert_eq!(part2(&parse_input(input)), 196);
}
