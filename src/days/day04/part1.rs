use std::{
    collections::{HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug, Hash, Copy, Clone, PartialEq, Eq)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard,
}

const INST_OPTIONS: [Instruction; 6] = [
    Instruction::Red,
    Instruction::Orange,
    Instruction::Yellow,
    Instruction::Green,
    Instruction::Blue,
    Instruction::Violet,
];

pub fn run() -> usize {
    let f = File::open("inputs/day04.txt").expect("File should be there");
    let buf = BufReader::new(f);
    let mut instruction_count = 0;

    for line in buf.lines().map(|l| l.unwrap()) {
        instruction_count += min_instruction(&line);
    }
    instruction_count
}

fn min_instruction(line: &String) -> usize {
    let target = parse_line(line);
    let mut seen: HashSet<Vec<Instruction>> = HashSet::new();
    let mut q: VecDeque<Vec<Instruction>> = VecDeque::new();
    if target[0] == Instruction::Wildcard {
        for opt in INST_OPTIONS {
            q.push_back(vec![opt]);
        }
    } else {
        q.push_back(vec![target[0]]);
    }

    while let Some(curr) = q.pop_front() {
        if seen.contains(&curr) {
            continue;
        } else {
            seen.insert(curr.clone());
        }
        if test_valid(&curr, &target) {
            return curr.len();
        }
        if curr.len() == target.len() {
            continue;
        }

        match target[curr.len()] {
            Instruction::Wildcard => {
                for opt in INST_OPTIONS {
                    let mut new_inst = curr.clone();
                    new_inst.push(opt);
                    q.push_back(new_inst.clone());
                }
            }
            inst => {
                let mut new_inst = curr.clone();
                new_inst.push(inst);
                q.push_back(new_inst.clone());
            }
        }
    }
    panic!("No valid instructions pattern found");
}

fn test_valid(val: &Vec<Instruction>, target: &Vec<Instruction>) -> bool {
    if val.len() == 0 {
        return false;
    }
    for (i, inst) in target.iter().enumerate() {
        if *inst == Instruction::Wildcard {
            continue;
        }
        if val[i.rem_euclid(val.len())] != *inst {
            return false;
        }
    }

    true
}

fn parse_line(line: &String) -> Vec<Instruction> {
    line.chars()
        .map(|c| match c {
            'r' => Instruction::Red,
            'o' => Instruction::Orange,
            'y' => Instruction::Yellow,
            'g' => Instruction::Green,
            'b' => Instruction::Blue,
            'v' => Instruction::Violet,
            '?' => Instruction::Wildcard,
            _ => unreachable!("Invalid character in input"),
        })
        .collect()
}
