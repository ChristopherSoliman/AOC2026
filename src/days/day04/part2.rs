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
    let target = buf
        .lines()
        .map(|l| parse_line(&l.unwrap()))
        .flatten()
        .collect::<Vec<_>>();
    min_instruction(&target)
}

fn min_instruction(target: &Vec<Instruction>) -> usize {
    let mut chunk_size = 1;
    let mut error = false;
    while chunk_size < target.len() {
        error = false;
        let chunks = target.chunks(chunk_size).collect::<Vec<_>>();
        'chunk_loop: for chunk_i in 0..chunks.len() - 1 {
            for at in 0..chunks[chunk_i].len() {
                let cmp = chunks[chunk_i][at];

                if cmp == Instruction::Wildcard {
                    continue;
                }

                for next_chunk_i in chunk_i..chunks.len() {
                    if chunks[next_chunk_i].len() > at {
                        if cmp != chunks[next_chunk_i][at]
                            && chunks[next_chunk_i][at] != Instruction::Wildcard
                        {
                            error = true;
                            break 'chunk_loop;
                        }
                    }
                }
            }
        }

        if !error {
            return chunk_size;
        };
        chunk_size += 1;
    }
    target.len()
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
