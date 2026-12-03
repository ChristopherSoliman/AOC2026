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
                squares += match_square(&grid, r, c, nc);
            }
        }
    }
    squares
}

fn match_square(grid: &Vec<Vec<GridType>>, row: usize, start_col: usize, end_col: usize) -> usize {
    let dx = end_col - start_col;

    let mut squares = 0;
    for new_row in row..grid.len() {
        if let GridType::Ground = grid[new_row][end_col] {
            continue;
        }
        let dy = new_row - row;

        if new_row + dx >= grid.len()
            || row + dx >= grid.len()
            || (start_col as i64 - dy as i64) < 0
            || (end_col as i64 - dy as i64) < 0
        {
            break;
        }

        if let GridType::Ground = grid[new_row + dx][end_col - dy] {
            continue;
        }
        if let GridType::Ground = grid[row + dx][start_col - dy] {
            continue;
        }
        squares += 1;
    }
    squares
}
