use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
};

use sparse21::Matrix;

type Coord = (i32, i32);

#[derive(Debug)]
enum Instruction {
    Between(String, String),
    At(Coord),
    From(String, Coord),
}

pub fn run() -> String {
    return String::new();
    let f = File::open("inputs/day07.txt").expect("File should be there");
    //     let test = "A is at 10606,13707
    // B is +17,-161 from A
    // C is -91,+60 from D
    // E is at 10379,13888
    // G is +0,-0 from H
    // SHOVEL is between F and C
    // F is at 9960,13817
    // D is between E and B";

    //     let test = "A is at 0,0
    // A is between SHOVEL and X
    // SHOVEL is 10,10 from X";

    let buf = BufReader::new(f);
    let mut locations = HashSet::new();
    let instructions = buf
        .lines()
        .map(|l| l.unwrap())
        .map(|line| {
            let (location, rest) = line.split_once(' ').unwrap();
            locations.insert(location.to_string());
            if rest.starts_with("is between") {
                let (a, b) = rest.trim_prefix("is between ").split_once(" and ").unwrap();
                locations.insert(a.to_string());
                locations.insert(b.to_string());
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
                locations.insert(reference.to_string());
                let coords = (x.parse().unwrap(), y.parse().unwrap());
                return (
                    String::from(location),
                    Instruction::From(String::from(reference), coords),
                );
            }
        })
        .collect::<Vec<_>>();

    let size = locations.len();
    let matrix_size = size * 2;
    let locations = locations
        .iter()
        .enumerate()
        .map(|(i, l)| (l, i))
        .collect::<HashMap<_, _>>();

    let mut lhs1 = vec![vec![0_f64; matrix_size]; matrix_size];
    let mut rhs = vec![0_f64; matrix_size];
    let mut lhs = Matrix::new();

    for (row, (loc, inst)) in instructions.iter().enumerate() {
        let i = locations[&loc];
        match inst {
            Instruction::Between(a, b) => {
                let a_i = locations[&a];
                let b_i = locations[&b];

                lhs.add_element(row, i, -2.);
                lhs.add_element(row, a_i, 1.);
                lhs.add_element(row, b_i, 1.);

                lhs.add_element(row + size, i + size, -2.);
                lhs.add_element(row + size, a_i + size, 1.);
                lhs.add_element(row + size, b_i + size, 1.);

                lhs1[row][i] = -2.;
                lhs1[row][a_i] = 1.;
                lhs1[row][b_i] = 1.;

                lhs1[row + size][i + size] = -2.;
                lhs1[row + size][a_i + size] = 1.;
                lhs1[row + size][b_i + size] = 1.;
            }
            Instruction::At(coord) => {
                lhs.add_element(row, i, 1.);
                lhs.add_element(row + size, i + size, 1.);

                lhs1[row][i] = 1.;
                lhs1[row + size][i + size] = 1.;

                rhs[row] = coord.0 as f64;
                rhs[row + size] = coord.1 as f64;
            }
            Instruction::From(a, offset) => {
                let a_i = locations[&a];
                lhs.add_element(row, i, 1.);
                lhs.add_element(row, a_i, -1.);

                lhs.add_element(row + size, i + size, 1.);
                lhs.add_element(row + size, a_i + size, -1.);

                lhs1[row][i] = 1.;
                lhs1[row][a_i] = -1.;

                lhs1[row + size][i + size] = 1.;

                lhs1[row + size][a_i + size] = -1.;
                rhs[row] = offset.0 as f64;
                rhs[row + size] = offset.1 as f64;
            }
        }
    }

    // dbg!(&locations);
    // for row in lhs1 {
    //     for col in row {
    //         print!("{col}\t");
    //     }
    //     println!("");
    // }
    // println!("");
    // for row in &rhs {
    //     print!("{row} \t");
    // }

    let sol = lhs.solve(rhs).unwrap();
    let x_i = locations[&"X".to_string()];
    // dbg!(&sol);

    // instructions.sort_by(|a, b| a.1.cmp(&b.1));

    format!("{},{}", sol[x_i], sol[x_i + size])
}
