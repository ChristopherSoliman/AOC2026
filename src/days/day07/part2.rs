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
    let f = File::open("inputs/day07.txt").expect("File should be there");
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
    let n = size;
    let locations = locations
        .iter()
        .enumerate()
        .map(|(i, l)| (l, i))
        .collect::<HashMap<_, _>>();

    let mut matrix = instructions
        .iter()
        .map(|(loc, inst)| {
            let mut row = vec![0_f64; n + 2];
            let loc_i = locations[&loc];
            match inst {
                Instruction::Between(a, b) => {
                    let a_i = locations[&a];
                    let b_i = locations[&b];

                    row[loc_i] = -2.;
                    row[a_i] = 1.;
                    row[b_i] = 1.;
                }
                Instruction::At(coord) => {
                    row[loc_i] = 1.;

                    row[n] = coord.0 as f64;
                    row[n + 1] = coord.1 as f64;
                }
                Instruction::From(a, offset) => {
                    let a_i = locations[&a];

                    row[loc_i] = 1.;
                    row[a_i] = -1.;

                    row[n] = offset.0 as f64;
                    row[n + 1] = offset.1 as f64;
                }
            }
            row
        })
        .collect::<Vec<_>>();

    let x_i = locations[&"X".to_string()];
    let sol = gauss_jordan(&mut matrix, n);
    let x_row = sol[x_i].unwrap();
    let location = (&matrix[x_row][n], &matrix[x_row][n + 1]);
    format!("{},{}", location.0.round(), location.1.round())
}

fn gauss_jordan(matrix: &mut Vec<Vec<f64>>, n: usize) -> Vec<Option<usize>> {
    let mut pivot_map = vec![None; n];
    let mut rank = 0;
    for col in 0..n {
        let Some(pivot_row) = (rank..matrix.len())
            .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
        else {
            break;
        };

        if matrix[pivot_row][col].abs() < 1e-6 {
            // Singular matrix is allowed since we aren't solving for all locations.
            continue;
        }

        let pivot = matrix[pivot_row].clone();
        let pivot_val = pivot[col];
        matrix.swap(rank, pivot_row);

        for j in 0..pivot.len() {
            matrix[rank][j] /= pivot[col]
        }

        for (r_i, row) in matrix.iter_mut().enumerate() {
            if r_i != rank && row[col] != 0. {
                let factor = row[col] / pivot_val;
                for j in 0..row.len() {
                    row[j] -= pivot[j] * factor;
                }
            }
        }
        pivot_map[col] = Some(rank);
        rank += 1;
    }
    pivot_map
}
