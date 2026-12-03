use std::{
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug)]
enum GridType {
    Tree,
    Ground,
}

pub fn run() -> usize {
    let f = File::open("inputs/day03.txt").expect("File should be there");
    let buf = BufReader::new(f);

    let grid: Vec<Vec<GridType>> = buf
        .lines()
        .map(|line| {
            line.unwrap()
                .chars()
                .map(|char| match char {
                    '.' => GridType::Ground,
                    '#' => GridType::Tree,
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let ny = grid.len();
    let nx = grid[0].len();

    let mut squares = 0;

    for r in 0..ny - 1 {
        for c in 0..nx - 1 {
            if let GridType::Ground = grid[r][c] {
                continue;
            }
            for nc in c + 1..nx {
                squares += if match_square(&grid, r, c, nc) { 1 } else { 0 };
            }
        }
    }
    squares
}

fn match_square(grid: &Vec<Vec<GridType>>, row: usize, start_col: usize, end_col: usize) -> bool {
    if let GridType::Ground = grid[row][end_col] {
        return false;
    }

    let offset = end_col - start_col;
    if row + offset >= grid.len() {
        return false;
    }

    if let GridType::Ground = grid[row + offset][start_col] {
        return false;
    }
    if let GridType::Ground = grid[row + offset][end_col] {
        return false;
    }

    true
}
