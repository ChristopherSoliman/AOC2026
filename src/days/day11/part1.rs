use std::{
    fs::File,
    io::{BufRead, BufReader},
};

const TARGET: i64 = 2026;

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

enum Instruction {
    Add((i64, Option<Condition>)),
    Subtract((i64, Option<Condition>)),
}
pub fn run() -> i64 {
    let f = File::open("inputs/day11.txt").expect("File should be there");
    let buf = BufReader::new(f);

    buf.lines()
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
        .fold(TARGET, |acc, inst| match inst {
            Instruction::Add((val, cond)) => match cond {
                Some(cond) => match cond {
                    Condition::LessThan(cond_val) => {
                        if acc < cond_val {
                            acc + val
                        } else {
                            acc
                        }
                    }
                    Condition::GreaterThan(cond_val) => {
                        if acc > cond_val {
                            acc + val
                        } else {
                            acc
                        }
                    }
                },
                None => acc + val,
            },
            Instruction::Subtract((val, cond)) => match cond {
                Some(cond) => match cond {
                    Condition::LessThan(cond_val) => {
                        if acc < cond_val {
                            val - acc
                        } else {
                            acc
                        }
                    }
                    Condition::GreaterThan(cond_val) => {
                        if acc > cond_val {
                            val - acc
                        } else {
                            acc
                        }
                    }
                },
                None => val - acc,
            },
        })
}
