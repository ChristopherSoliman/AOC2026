use std::{
    fs::File,
    io::{BufRead, BufReader},
};

const TARGET: i64 = 2026;

#[derive(Debug)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    fn from(cond: &str, value: i64) -> Self {
        if cond == ">" {
            Self::GreaterThan(value)
        } else if cond == "<" {
            Self::LessThan(value)
        } else {
            panic!("Invalid condition");
        }
    }
}

#[derive(Debug)]
enum Instruction {
    Add((i64, Option<Condition>)),
    Subtract((i64, Option<Condition>)),
}
pub fn run() -> usize {
    let f = File::open("inputs/day11.txt").expect("File should be there");
    let buf = BufReader::new(f);

    let instructions = buf
        .lines()
        .map(|l| l.unwrap())
        .map(|line| {
            let line = line.strip_prefix("acc = ").unwrap();
            if let Some(rest) = line.strip_prefix("acc +") {
                let rest = rest.split_whitespace().collect::<Vec<_>>();
                let val = rest[0].parse::<i64>().unwrap();
                let condition = if rest.len() > 1 {
                    Some(Condition::from(rest[3], rest[4].parse::<i64>().unwrap()))
                } else {
                    None
                };
                Instruction::Add((val, condition))
            } else {
                let rest = line.split_whitespace().collect::<Vec<_>>();
                let val = rest[0].parse::<i64>().unwrap();
                let condition = if rest.len() > 3 {
                    Some(Condition::from(rest[5], rest[6].parse::<i64>().unwrap()))
                } else {
                    None
                };
                Instruction::Subtract((val, condition))
            }
        })
        .collect::<Vec<_>>();
    let ranges = get_ranges(&instructions);
    // dbg!(&ranges);

    ranges
        .iter()
        .map(|(start, end)| (end - start + 1) as usize)
        .sum::<usize>()
}

fn get_ranges(instructions: &Vec<Instruction>) -> Vec<(i64, i64)> {
    let mut ranges = vec![(TARGET, TARGET)];

    for inst in instructions.iter().rev() {
        let mut new_ranges = Vec::with_capacity(ranges.len() * 2);

        for &(mut start, mut end) in &ranges {
            let (mut min, mut max, condition) = match inst {
                Instruction::Add((val, condition)) => (start - val, end - val, condition),
                Instruction::Subtract((val, condition)) => (val - end, val - start, condition),
            };

            if let Some(condition) = condition {
                match condition {
                    Condition::LessThan(cond_val) => {
                        start = start.max(*cond_val);
                        max = max.min(cond_val - 1);
                    }
                    Condition::GreaterThan(cond_val) => {
                        end = end.min(*cond_val);
                        min = min.max(cond_val + 1);
                    }
                }
                if start <= end {
                    new_ranges.push((start, end));
                }
                if min <= max {
                    new_ranges.push((min, max));
                }
            } else {
                new_ranges.push((min, max));
            }
        }
        ranges = combine_ranges(new_ranges);
    }

    ranges
}

fn combine_ranges(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    let mut new: Vec<(i64, i64)> = Vec::with_capacity(ranges.len());
    ranges.sort();
    for (n_start, n_end) in ranges {
        match new.last_mut() {
            Some(range) if n_start <= range.1 + 1 => range.1 = range.1.max(n_end),
            _ => new.push((n_start, n_end)),
        }
    }
    new
}
