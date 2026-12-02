use chrono::{Datelike, Local};
use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};

/// Scaffolds a new Advent of Code day folder, boilerplate, and root Cargo.toml [[bin]] entry.
#[derive(Parser)]
#[command(about)]
struct Args {
    /// Day number to create (defaults to next day after the highest existing dayN folder)
    day: Option<u32>,
    /// Event year (defaults to current local year)
    #[arg(long)]
    year: Option<u32>,
    /// Overwrite existing files if the day folder already exists
    #[arg(long)]
    force: bool,
}

fn next_day(year_dir: &Path) -> u32 {
    fs::read_dir(year_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|s| s.strip_prefix("day")?.parse::<u32>().ok())
        .max()
        .unwrap_or(0)
        + 1
}

fn day_main_template() -> &'static str {
    r#"use utils::structs::stopwatch::{ReportDuration, Stopwatch};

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
    watch.start();
    println!(
        "1. {} ({})",
        part1(&parse_input(&input)),
        watch.lap().report()
    );
    println!(
        "2. {} ({})",
        part2(&parse_input(&input)),
        watch.lap().report()
    );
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
    0
}

fn part2(_input: &Input) -> i64 {
    0
}

#[test]
fn test1() {
    let input = r"
";
    assert_eq!(part1(&parse_input(input)), 0);
}

#[test]
fn test2() {
    let input = r"
";
    assert_eq!(part2(&parse_input(input)), 0);
}
"#
}

fn day_cargo_template(day: u32) -> String {
    format!(
        r#"[package]
name = "day{day}"
version = "0.1.0"
edition = "2024"

[dependencies]
utils = {{ path = "../../utils" }}

[[bin]]
name = "day{day}"
path = "src/main.rs"
"#
    )
}

fn day_md_template(year: u32, day: u32) -> String {
    format!("> cargo run --release --bin day{day}-{year} > {year}/day{day}/day{day}.md\n")
}

/// Inserts a `[[bin]]` entry for `day{day}-{year}` into root Cargo.toml if missing,
/// placing it right before any `scripts/` binaries (or at EOF).
fn register_bin(cargo_toml: &str, year: u32, day: u32) -> (String, bool) {
    let bin_name = format!("day{day}-{year}");
    if cargo_toml.contains(&format!("name = \"{bin_name}\"")) {
        return (cargo_toml.to_string(), false);
    }

    let crlf = cargo_toml.contains("\r\n");
    let normalized = cargo_toml.replace("\r\n", "\n");
    let entry = format!("[[bin]]\nname = \"{bin_name}\"\npath = \"{year}/day{day}/src/main.rs\"");

    // Insert before the first scripts/ [[bin]] block if one exists.
    let insert_at = normalized
        .match_indices("[[bin]]")
        .find(|&(idx, _)| {
            let block = &normalized[idx..];
            let end = block[7..].find("[[bin]]").map_or(block.len(), |r| 7 + r);
            block[..end].contains("path = \"scripts/")
        })
        .map(|(idx, _)| idx);

    let updated = match insert_at {
        Some(idx) => {
            let before = normalized[..idx].trim_end();
            let after = normalized[idx..].trim_start_matches('\n');
            format!("{before}\n\n{entry}\n\n{after}")
        }
        None => format!("{}\n\n{entry}\n", normalized.trim_end()),
    };

    (if crlf { updated.replace('\n', "\r\n") } else { updated }, true)
}

fn write_if_needed(path: &Path, content: &str, force: bool) -> Result<bool, String> {
    if path.exists() && !force {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
    }
    fs::write(path, content).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
    Ok(true)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let year = args.year.unwrap_or_else(|| Local::now().year() as u32);
    let year_dir = root.join(year.to_string());
    let day = args.day.unwrap_or_else(|| next_day(&year_dir));
    if day == 0 {
        return Err("day must be >= 1".into());
    }

    let day_dir = year_dir.join(format!("day{day}"));
    let main_path = day_dir.join("src/main.rs");
    if main_path.exists() && !args.force {
        return Err(format!(
            "{} already exists (pass --force to overwrite)",
            main_path.display()
        )
        .into());
    }

    let files = [
        (main_path, day_main_template().to_string()),
        (day_dir.join("Cargo.toml"), day_cargo_template(day)),
        (day_dir.join("input"), String::new()),
        (day_dir.join(format!("day{day}.md")), day_md_template(year, day)),
    ];

    for (path, content) in files {
        if write_if_needed(&path, &content, args.force)? {
            println!("Created {}", path.strip_prefix(&root).unwrap_or(&path).display());
        }
    }

    let root_cargo = root.join("Cargo.toml");
    let cargo_contents = fs::read_to_string(&root_cargo)?;
    let (updated_cargo, added) = register_bin(&cargo_contents, year, day);
    if added {
        fs::write(&root_cargo, updated_cargo)?;
        println!("Registered [[bin]] day{day}-{year} in Cargo.toml");
    }

    println!("\nReady! Paste your puzzle input into {year}/day{day}/input and run:");
    println!("  cargo run --bin day{day}-{year}");
    println!("  cargo test --bin day{day}-{year}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_bin_before_scripts_and_is_idempotent() {
        let toml = "\
[package]
name = \"advent-of-code\"

[[bin]]
name = \"day1-2026\"
path = \"2026/day1/src/main.rs\"

[[bin]]
name = \"update-readme\"
path = \"scripts/update_readme.rs\"
";
        let (out, added) = register_bin(toml, 2026, 2);
        assert!(added);
        assert!(out.find("day2-2026").unwrap() < out.find("update-readme").unwrap());
        assert!(out.find("day1-2026").unwrap() < out.find("day2-2026").unwrap());

        let (out2, added2) = register_bin(&out, 2026, 2);
        assert!(!added2);
        assert_eq!(out, out2);
    }
}
