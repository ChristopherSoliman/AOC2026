use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

type Coord = (i32, i32);

enum Instruction {
    Between(String, String),
    At(Coord),
    From(String, Coord),
}

pub fn run() -> String {
    let f = File::open("inputs/day07.txt").expect("File should be there");
    let buf = BufReader::new(f);
    let instructions = buf
        .lines()
        .map(|l| l.unwrap())
        .map(|line| {
            let (location, rest) = line.split_once(' ').unwrap();
            if rest.starts_with("is between") {
                let (a, b) = rest.trim_prefix("is between ").split_once(" and ").unwrap();
                return (
                    String::from(location),
                    Instruction::Between(String::from(a), String::from(b)),
                );
            } else if rest.starts_with("is at") {
                let (x, y) = rest.trim_prefix("is at ").split_once(',').unwrap();
                let coords = (x.parse().unwrap(), y.parse().unwrap());
                return (String::from(location), Instruction::At(coords));
            } else {
                let (x, rest) = rest.trim_prefix("is ").split_once(',').unwrap();
                let (y, rest) = rest.split_once(' ').unwrap();
                let reference = rest.trim_prefix("from ");
                let coords = (x.parse().unwrap(), y.parse().unwrap());
                return (
                    String::from(location),
                    Instruction::From(String::from(reference), coords),
                );
            }
        })
        .collect::<HashMap<_, _>>();

    let shovel = find(&String::from("SHOVEL"), &instructions);

    format!("{},{}", shovel.0, shovel.1)
}

fn find(target: &String, instructions: &HashMap<String, Instruction>) -> Coord {
    match instructions.get(target).unwrap() {
        Instruction::Between(a, b) => {
            let a = find(a, instructions);
            let b = find(b, instructions);
            (
                ((a.0 as f32 + b.0 as f32) / 2.) as i32,
                ((a.1 as f32 + b.1 as f32) / 2.) as i32,
            )
        }
        Instruction::At(coords) => *coords,
        Instruction::From(src, coords) => {
            let src = find(src, instructions);
            (coords.0 + src.0, coords.1 + src.1)
        }
    }
}
