use std::{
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
    'size_loop: for chunk_size in 1..target.len() {
        // Divide input in chunks starting from 1 up to the length of the line - 1
        let chunks = target.chunks(chunk_size).collect::<Vec<_>>();
        // Iterate over each chunk (except the last since it will already be tested against all
        // other chunks) and test each element in the chunk with each element in every consecutive
        // chunk
        for chunk_i in 0..chunks.len() - 1 {
            for at in 0..chunks[chunk_i].len() {
                let inst = chunks[chunk_i][at];

                // If the instruction is a wildcard, we can continue since it will match with
                // whatever instruction is in the consecutive chunks
                if inst == Instruction::Wildcard {
                    continue;
                }

                for next_chunk_i in chunk_i..chunks.len() {
                    let next_chunk = chunks[next_chunk_i];
                    // Since the last chunk might be a different size, we have to check that the
                    // current position is less than then length of the chunk we are comparing to
                    if at < next_chunk.len() {
                        let cmp = next_chunk[at];
                        // If the [`cmp`] value is not the same as the [`inst`] value and it is not a
                        // wildcard, we continue on the [`size_loop`] to increase the chunk_size by 1
                        if cmp != inst && cmp != Instruction::Wildcard {
                            continue 'size_loop;
                        }
                    }
                }
            }
        }
        // The loop has completed without calling 'continue' meaning that the chunk size is valid
        return chunk_size;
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
