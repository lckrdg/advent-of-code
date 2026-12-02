use chrono::{Datelike, Local};
use clap::Parser;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const DEFAULT_DAYS: u32 = 12;
const RECORDS_HEADING: &str = "## Day Records";
const DEFAULT_PREAMBLE: &str = "*Note: Timings do not include file I/O*";

/// Auto-collects Advent of Code results and updates README.md (newest year first).
#[derive(Parser)]
#[command(about)]
struct Args {
    /// Specific day(s) to run in release mode, write to dayN.md, and update in README.md
    days: Vec<u32>,
    /// Specific year(s) to update (defaults to current year, or latest YYYY folder)
    #[arg(long = "year")]
    years: Vec<u32>,
    /// Update tables for all YYYY folders in the repo
    #[arg(long)]
    all: bool,
    /// Run all days for the target year(s) in release mode and update their dayN.md files
    #[arg(long)]
    run: bool,
    /// Print the updated README.md to stdout without writing any files
    #[arg(long)]
    dry_run: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct DayResult {
    p1: Option<String>,
    p2: Option<String>,
    t1: Option<String>,
    t2: Option<String>,
}

impl DayResult {
    fn row(&self, day: u32) -> [String; 4] {
        [
            day.to_string(),
            self.p1.clone().unwrap_or_else(|| "-".into()),
            self.p2.clone().unwrap_or_else(|| "-".into()),
            format!(
                "{}/{}",
                self.t1.as_deref().unwrap_or("-"),
                self.t2.as_deref().unwrap_or("-")
            ),
        ]
    }
}

fn dir_names(dir: &Path) -> impl Iterator<Item = String> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
}

fn discover_years(root: &Path) -> Vec<u32> {
    let mut years: Vec<u32> = dir_names(root)
        .filter(|s| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|s| s.parse().ok())
        .collect();
    years.sort_unstable();
    years
}

fn discover_days(year_dir: &Path) -> BTreeSet<u32> {
    dir_names(year_dir)
        .filter_map(|s| s.strip_prefix("day")?.parse::<u32>().ok())
        .filter(|&d| d > 0)
        .collect()
}

fn parse_day_output(text: &str) -> DayResult {
    let re = Regex::new(r"(?m)^\s*([12])\.\s+(.+?)\s+\(([^)]+)\)\s*$").unwrap();
    let mut res = DayResult::default();
    for caps in re.captures_iter(text) {
        let (ans, time) = (caps[2].trim().to_string(), caps[3].trim().to_string());
        if &caps[1] == "1" {
            (res.p1, res.t1) = (Some(ans), Some(time));
        } else {
            (res.p2, res.t2) = (Some(ans), Some(time));
        }
    }
    res
}

fn read_day_md(year_dir: &Path, day: u32) -> DayResult {
    let path = year_dir.join(format!("day{day}/day{day}.md"));
    fs::read_to_string(path).map(|s| parse_day_output(&s)).unwrap_or_default()
}

fn format_day_md(existing: Option<&str>, year: u32, day: u32, stdout: &str) -> String {
    let re_res = Regex::new(r"^\s*[12]\.\s+.+?\s+\([^)]+\)\s*$").unwrap();
    let notes = existing
        .and_then(|s| {
            let lines: Vec<_> = s.lines().collect();
            let start = lines
                .iter()
                .rposition(|l| re_res.is_match(l))
                .or_else(|| lines.iter().position(|l| l.trim_start().starts_with('>')))?;
            let tail = lines[start + 1..].join("\n").trim().to_string();
            (!tail.is_empty()).then_some(tail)
        })
        .unwrap_or_default();

    let mut out = format!(
        "> cargo run --release --bin day{day}-{year} > {year}/day{day}/day{day}.md\n\n{}",
        stdout.trim_end()
    );
    if !notes.is_empty() {
        out.push_str(&format!("\n\n{notes}"));
    }
    out.push('\n');
    out
}

fn run_day(root: &Path, year_dir: &Path, year: u32, day: u32, dry_run: bool) -> Result<DayResult, String> {
    let bin = format!("day{day}-{year}");
    eprintln!("Running {bin} (--release)...");
    let out = Command::new("cargo")
        .args(["run", "--release", "--quiet", "--bin", &bin])
        .current_dir(root)
        .output()
        .map_err(|e| format!("failed to run `{bin}`: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "`{bin}` failed ({}): {}",
            out.status,
            err.lines().next().unwrap_or("unknown error")
        ));
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    if !dry_run {
        let md_path = year_dir.join(format!("day{day}/day{day}.md"));
        let existing = fs::read_to_string(&md_path).ok();
        let md = format_day_md(existing.as_deref(), year, day, &stdout);
        fs::write(&md_path, md).map_err(|e| format!("failed to write {}: {e}", md_path.display()))?;
        eprintln!("Updated {year}/day{day}/day{day}.md");
    }
    Ok(parse_day_output(&stdout))
}

fn collect_year(
    root: &Path,
    year: u32,
    run_all: bool,
    run_days: &BTreeSet<u32>,
    dry_run: bool,
) -> Result<BTreeMap<u32, DayResult>, String> {
    let year_dir = root.join(year.to_string());
    if !year_dir.is_dir() {
        return Err(format!("year directory not found: {}", year_dir.display()));
    }
    let days = discover_days(&year_dir);
    for &d in run_days {
        if !days.contains(&d) {
            return Err(format!("day folder not found: {year}/day{d}"));
        }
    }

    let max_day = days.iter().copied().max().unwrap_or(0).max(DEFAULT_DAYS);
    let mut results = BTreeMap::new();
    for day in 1..=max_day {
        let res = if !days.contains(&day) {
            DayResult::default()
        } else if run_all || run_days.contains(&day) {
            match run_day(root, &year_dir, year, day, dry_run) {
                Ok(r) => r,
                Err(e) if run_days.contains(&day) => return Err(e),
                Err(e) => {
                    eprintln!("Warning: {e}. Falling back to day{day}.md.");
                    read_day_md(&year_dir, day)
                }
            }
        } else {
            read_day_md(&year_dir, day)
        };
        results.insert(day, res);
    }
    Ok(results)
}

fn render_table(results: &BTreeMap<u32, DayResult>) -> String {
    let headers = ["Day", "Part 1", "Part 2", "Time"];
    let rows: Vec<_> = results.iter().map(|(&d, r)| r.row(d)).collect();
    let mut w = headers.map(|h| h.chars().count());
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            w[i] = w[i].max(cell.chars().count());
        }
    }

    let fmt_row = |cells: [&str; 4]| -> String {
        let cols: Vec<_> = cells
            .iter()
            .zip(w)
            .map(|(s, width)| format!("{s}{}", " ".repeat(width - s.chars().count())))
            .collect();
        format!("| {} |", cols.join(" | "))
    };

    let sep = format!("|{}|", w.map(|n| "-".repeat(n + 2)).join("|"));
    std::iter::once(fmt_row(headers))
        .chain(std::iter::once(sep))
        .chain(rows.iter().map(|r| fmt_row([&r[0], &r[1], &r[2], &r[3]])))
        .collect::<Vec<_>>()
        .join("\n")
}

fn update_readme(existing: &str, updated: &BTreeMap<u32, String>, legacy_year: u32) -> String {
    let crlf = existing.contains("\r\n");
    let text = existing.replace("\r\n", "\n");
    let lines: Vec<_> = text.lines().collect();

    let (prefix, section, suffix) = match lines.iter().position(|l| l.trim() == RECORDS_HEADING) {
        Some(start) => {
            let end = lines[start + 1..]
                .iter()
                .position(|l| l.starts_with("## "))
                .map_or(lines.len(), |rel| start + 1 + rel);
            (
                lines[..start].join("\n"),
                &lines[start + 1..end],
                (end < lines.len()).then(|| lines[end..].join("\n")),
            )
        }
        None => (text.trim_end().to_string(), &[][..], None),
    };

    let (mut preamble, mut legacy, mut years) = (Vec::new(), Vec::new(), BTreeMap::<u32, Vec<&str>>::new());
    let (mut cur_year, mut in_legacy) = (None, false);
    for &line in section {
        if let Some(y) = line
            .trim()
            .strip_prefix("### ")
            .map(str::trim)
            .filter(|s| s.len() == 4)
            .and_then(|s| s.parse::<u32>().ok())
        {
            (cur_year, in_legacy) = (Some(y), false);
            years.entry(y).or_default();
        } else if let Some(y) = cur_year {
            years.entry(y).or_default().push(line);
        } else if in_legacy || line.trim_start().starts_with('|') {
            in_legacy = true;
            legacy.push(line);
        } else {
            preamble.push(line);
        }
    }

    let mut tables: BTreeMap<u32, String> = years
        .into_iter()
        .filter_map(|(y, ls)| {
            let body = ls.join("\n").trim().to_string();
            (!body.is_empty()).then_some((y, body))
        })
        .collect();
    let legacy_body = legacy.join("\n").trim().to_string();
    if !legacy_body.is_empty() {
        tables.entry(legacy_year).or_insert(legacy_body);
    }
    tables.extend(updated.iter().map(|(&y, t)| (y, t.clone())));

    let mut out = String::new();
    if !prefix.trim_end().is_empty() {
        out.push_str(&format!("{}\n\n", prefix.trim_end()));
    }
    out.push_str(&format!("{RECORDS_HEADING}\n"));

    let pre = preamble.join("\n");
    let pre = pre.trim();
    if !pre.is_empty() {
        out.push_str(&format!("\n{pre}\n"));
    } else if !text.contains(RECORDS_HEADING) {
        out.push_str(&format!("\n{DEFAULT_PREAMBLE}\n"));
    }

    for (year, body) in tables.iter().rev() {
        out.push_str(&format!("\n### {year}\n\n{}\n", body.trim()));
    }
    if let Some(suf) = suffix.filter(|s| !s.trim().is_empty()) {
        out.push_str(&format!("\n{}\n", suf.trim()));
    }
    if crlf { out.replace('\n', "\r\n") } else { out }
}

fn target_years(args: &Args, available: &[u32]) -> Result<Vec<u32>, String> {
    if args.all {
        return (!available.is_empty())
            .then(|| available.to_vec())
            .ok_or_else(|| "no YYYY folders found in repository root".into());
    }
    if !args.years.is_empty() {
        let mut ys = args.years.clone();
        ys.sort_unstable();
        ys.dedup();
        return Ok(ys);
    }
    let now = Local::now().year() as u32;
    if available.contains(&now) {
        Ok(vec![now])
    } else if let Some(&latest) = available.last() {
        eprintln!("Note: `{now}/` not found; defaulting to latest year folder `{latest}/`.");
        Ok(vec![latest])
    } else {
        Err(format!("no folder found for current year ({now}) or any other year"))
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let available = discover_years(&root);
    let targets = target_years(&args, &available)?;
    let run_days: BTreeSet<u32> = args.days.iter().copied().collect();

    let mut updated = BTreeMap::new();
    for &year in &targets {
        let res = collect_year(&root, year, args.run, &run_days, args.dry_run)?;
        updated.insert(year, render_table(&res));
    }

    let readme_path = root.join("README.md");
    let existing = fs::read_to_string(&readme_path).unwrap_or_default();
    let result = update_readme(&existing, &updated, available.first().copied().unwrap_or(2025));

    if args.dry_run {
        print!("{result}");
    } else {
        fs::write(&readme_path, result)?;
        let list: Vec<_> = targets.iter().map(ToString::to_string).collect();
        println!("Updated {} for year(s): {}", readme_path.display(), list.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_complete_and_partial_output() {
        let md = "> cmd\n\n1. 17158 (533μs)\n2. 170449335646486 (539μs)\n\nnotes\n";
        assert_eq!(parse_day_output(md).row(3), ["3", "17158", "170449335646486", "533μs/539μs"]);
        assert_eq!(parse_day_output("1. 42 (12μs)\n").row(1), ["1", "42", "-", "12μs/-"]);
    }

    #[test]
    fn formats_day_md_and_preserves_notes() {
        let stub = "> cargo run --release --bin day2-2026 > 2026/day2/day2.md\n";
        let md = format_day_md(Some(stub), 2026, 2, "1. 3585 (5μs)\n2. 9999 (10μs)\n");
        assert_eq!(
            md,
            "> cargo run --release --bin day2-2026 > 2026/day2/day2.md\n\n1. 3585 (5μs)\n2. 9999 (10μs)\n"
        );

        let with_notes = format!("{md}\nFinished in 20m\n");
        let refreshed = format_day_md(Some(&with_notes), 2026, 2, "1. 3585 (4μs)\n2. 9999 (8μs)\n");
        assert!(refreshed.ends_with("1. 3585 (4μs)\n2. 9999 (8μs)\n\nFinished in 20m\n"));
    }

    #[test]
    fn migrates_legacy_table_newest_first_and_preserves_suffix() {
        let existing = "Intro\n\n## Day Records\n\n*Note*\n\n| Day | Part 1 | Part 2 | Time |\n|-----|--------|--------|------|\n| 1   | 1036   | 6228   | 0ns/0ns |\n\n## Footer\n\nKeep\n";
        let updated = BTreeMap::from([(2026, "| Day | Part 1 | Part 2 | Time |\n|-----|--------|--------|------|\n| 1   | 43117448 | 9623400 | 0ns/0ns |".into())]);
        let out = update_readme(existing, &updated, 2025);
        assert!(out.find("### 2026").unwrap() < out.find("### 2025").unwrap());
        assert!(out.contains("1036") && out.contains("43117448") && out.contains("## Footer\n\nKeep"));
    }

    #[test]
    fn aligns_unicode_columns() {
        let res = BTreeMap::from([(1, parse_day_output("1. 10 (533μs)\n2. 20 (539μs)\n"))]);
        let lines: Vec<_> = render_table(&res).lines().map(str::to_string).collect();
        assert_eq!(lines[0].chars().count(), lines[1].chars().count());
        assert_eq!(lines[1].chars().count(), lines[2].chars().count());
    }
}
