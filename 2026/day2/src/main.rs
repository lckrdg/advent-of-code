use utils::structs::stopwatch::{ReportDuration, Stopwatch};

/// Greedy color order for Part 2: start on 'r' (index 0) and walk backwards
/// through `roygbv` (v=5, b=4, g=3, y=2, o=1).
///
/// From 'r', distances to each color are strictly decreasing in this order
/// (r=6, v=5, b=4, g=3, y=2, o=1). Once every copy of a color is exhausted,
/// every earlier color in this list is already empty, so the furthest remaining
/// color is always the next non-empty entry in this same fixed order.
const PART2_ORDER: [usize; 6] = [0, 5, 4, 3, 2, 1];

fn main() -> Result<(), std::io::Error> {
    let mut watch = Stopwatch::new();
    let input_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("input");
    let input = std::fs::read_to_string(input_path)?;

    // Start timing after file I/O; measure both parts before `println!` so
    // Part 1's stdout flush isn't counted inside Part 2's lap time.
    watch.start();
    let ans1 = part1(&input);
    let time1 = watch.lap();
    let ans2 = part2(&input);
    let time2 = watch.lap();
    println!("1. {} ({})", ans1, time1.report());
    println!("2. {} ({})", ans2, time2.report());
    Ok(())
}

/// Maps an ASCII color byte in `roygbv` to its position (0..6) in the repeating cycle.
/// Whitespace / newlines return `None` and are skipped.
#[inline]
const fn color_idx(b: u8) -> Option<usize> {
    match b {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}

/// Computes the forward distance from `from` to the next `to` waypoint in `roygbv`.
/// - If `to` is ahead in the current cycle (`to > from`), the distance is `to - from`.
/// - Otherwise (`to <= from`, including staying on the same color), we wrap past the
///   end of the 6-color cycle, giving `to + 6 - from` (which equals 6 when `to == from`).
#[inline]
const fn step_distance(from: usize, to: usize) -> usize {
    if to > from {
        to - from
    } else {
        to + 6 - from
    }
}

/// Part 1: Follow each instruction in order, summing O(1) cyclic jumps directly over raw bytes.
fn part1(input: &str) -> usize {
    let mut distance = 0;
    let mut pos = 0; // Robot starts on red ('r' = 0).

    for b in input.bytes() {
        let Some(next) = color_idx(b) else { continue };
        distance += step_distance(pos, next);
        pos = next;
    }

    distance
}

/// Part 2: Instead of sorting the instructions (O(n log n) + allocations), count how many
/// times each of the 6 colors appears in a single O(n) pass, then score each color group
/// in `PART2_ORDER` in O(1) (at most 6 iterations).
fn part2(input: &str) -> usize {
    // Stack-allocated frequency table for the 6 colors (zero heap allocations).
    let mut counts = [0usize; 6];
    for b in input.bytes() {
        if let Some(c) = color_idx(b) {
            counts[c] += 1;
        }
    }

    let mut distance = 0;
    let mut pos = 0; // Robot starts on red ('r' = 0).

    for color in PART2_ORDER {
        let count = counts[color];
        if count > 0 {
            // First copy jumps from `pos` to `color`; each remaining copy repeats
            // the same color for a full 6-step wrap around the cycle.
            distance += step_distance(pos, color) + 6 * (count - 1);
            pos = color;
        }
    }

    distance
}

#[test]
fn test1() {
    assert_eq!(part1("obbvb"), 16);
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
}

#[test]
fn test2() {
    assert_eq!(part2("rybryb"), 32);
    assert_eq!(part2("vrvbvg"), 33);
    assert_eq!(part2("groovyyoyo"), 55);
    assert_eq!(part2("roygbvroygbvroygbv"), 103);
}
