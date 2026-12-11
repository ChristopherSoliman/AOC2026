use std::{
    fs::File,
    io::{BufRead, BufReader},
};

const COL_MULT: usize = 1000;

#[derive(Debug, Eq, PartialEq)]
enum Connection {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeftCorner,
    TopRightCorner,
    BottomLeftCorner,
    BottomRightCorner,
}

impl Connection {
    fn print_time(&self) -> usize {
        match self {
            Connection::Obstruction => 0,
            Connection::Damaged => 0,
            Connection::Vertical => 2,
            Connection::Horizontal => 3,
            Connection::TopLeftCorner => 5,
            Connection::TopRightCorner => 7,
            Connection::BottomLeftCorner => 11,
            Connection::BottomRightCorner => 13,
        }
    }
}

impl From<char> for Connection {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::TopLeftCorner,
            '7' => Self::TopRightCorner,
            'L' => Self::BottomLeftCorner,
            'J' => Self::BottomRightCorner,
            _ => panic!("invalid character"),
        }
    }
}

impl From<&Connection> for char {
    fn from(value: &Connection) -> Self {
        match value {
            Connection::Obstruction => '#',
            Connection::Damaged => '.',
            Connection::Vertical => '|',
            Connection::Horizontal => '-',
            Connection::TopLeftCorner => 'F',
            Connection::TopRightCorner => '7',
            Connection::BottomLeftCorner => 'L',
            Connection::BottomRightCorner => 'J',
        }
    }
}

pub fn run() -> usize {
    let f = File::open("inputs/day09.txt").expect("File should be there");
    let buf = BufReader::new(f);
    let mut pcb = buf
        .lines()
        .map(|l| l.unwrap())
        .map(|l| l.chars().map(|c| Connection::from(c)).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let nrows = pcb.len();
    let ncols = pcb[0].len();

    let mut changed = true;
    while changed {
        changed = false;
        for r in 0..nrows {
            for c in 0..ncols {
                if let Connection::Damaged = pcb[r][c] {
                    if let Some(corner) = corner(r, c, &pcb, nrows, ncols) {
                        pcb[r][c] = corner;
                        changed = true;
                    } else if vertical(r, c, &pcb, ncols, nrows) {
                        pcb[r][c] = Connection::Vertical;
                        changed = true;
                    } else if horizontal(r, c, &pcb, ncols, nrows) {
                        pcb[r][c] = Connection::Horizontal;
                        changed = true;
                    }
                }
            }
        }
    }

    pcb.iter()
        .enumerate()
        .map(|(r_i, row)| {
            row.iter()
                .enumerate()
                .map(|(c_i, col)| {
                    let factor = r_i + 1 + c_i * COL_MULT;
                    col.print_time() * factor
                })
                .sum::<usize>()
        })
        .sum()
}

fn vertical(
    row: usize,
    col: usize,
    pcb: &Vec<Vec<Connection>>,
    ncols: usize,
    nrows: usize,
) -> bool {
    connect_above(row, col, pcb)
        && connect_below(row, col, pcb, nrows)
        && pcb[row - 1][col] != Connection::Damaged
        && pcb[row + 1][col] != Connection::Damaged
        || (!connect_right(row, col, pcb, ncols) && !connect_left(row, col, pcb))
}

fn horizontal(
    row: usize,
    col: usize,
    pcb: &Vec<Vec<Connection>>,
    ncols: usize,
    nrows: usize,
) -> bool {
    connect_right(row, col, pcb, ncols)
        && connect_left(row, col, pcb)
        && pcb[row][col - 1] != Connection::Damaged
        && pcb[row][col + 1] != Connection::Damaged
        || (!connect_above(row, col, pcb) && !connect_below(row, col, pcb, nrows))
}

fn corner(
    row: usize,
    col: usize,
    pcb: &Vec<Vec<Connection>>,
    nrows: usize,
    ncols: usize,
) -> Option<Connection> {
    if row == 0 && col == 0 {
        Some(Connection::TopLeftCorner)
    } else if row == 0 && col == ncols - 1 {
        Some(Connection::TopRightCorner)
    } else if row == nrows - 1 && col == 0 {
        Some(Connection::BottomLeftCorner)
    } else if row == nrows - 1 && col == ncols - 1 {
        Some(Connection::BottomRightCorner)
    } else {
        let connect_above = connect_above(row, col, &pcb);
        let connect_below = connect_below(row, col, &pcb, nrows);
        let connect_left = connect_left(row, col, &pcb);
        let connect_right = connect_right(row, col, &pcb, ncols);

        if !connect_below && !connect_right && connect_above && connect_left {
            return Some(Connection::BottomRightCorner);
        }
        if !connect_below && !connect_left && connect_above && connect_right {
            return Some(Connection::BottomLeftCorner);
        }
        if !connect_above && !connect_left && connect_below && connect_right {
            return Some(Connection::TopLeftCorner);
        }
        if !connect_above && !connect_right && connect_below && connect_left {
            return Some(Connection::TopRightCorner);
        }

        // Bottom Right Corner
        if connect_above && connect_left {
            let above = &pcb[row - 1][col];
            let left = &pcb[row][col - 1];
            if above != &Connection::Damaged && left != &Connection::Damaged {
                return Some(Connection::BottomRightCorner);
            }
        }

        // Bottom Left Corner
        if connect_above && connect_right {
            let above = &pcb[row - 1][col];
            let right = &pcb[row][col + 1];
            if above != &Connection::Damaged && right != &Connection::Damaged {
                return Some(Connection::BottomLeftCorner);
            }
        }

        // Top Right Corner
        if connect_below && connect_left {
            let below = &pcb[row + 1][col];
            let left = &pcb[row][col - 1];
            if below != &Connection::Damaged && left != &Connection::Damaged {
                return Some(Connection::TopRightCorner);
            }
        }

        // Top Left Corner
        if connect_below && connect_right {
            let below = &pcb[row + 1][col];
            let right = &pcb[row][col + 1];
            if below != &Connection::Damaged && right != &Connection::Damaged {
                return Some(Connection::TopLeftCorner);
            }
        }
        None
    }
}

fn connect_above(row: usize, col: usize, pcb: &Vec<Vec<Connection>>) -> bool {
    if row > 0 {
        let above = &pcb[row - 1][col];
        return match above {
            Connection::TopLeftCorner
            | Connection::TopRightCorner
            | Connection::Vertical
            | Connection::Damaged => true,
            Connection::Obstruction
            | Connection::Horizontal
            | Connection::BottomLeftCorner
            | Connection::BottomRightCorner => false,
        };
    }
    false
}

fn connect_below(row: usize, col: usize, pcb: &Vec<Vec<Connection>>, nrows: usize) -> bool {
    if row < nrows - 1 {
        let below = &pcb[row + 1][col];
        return match below {
            Connection::BottomLeftCorner
            | Connection::BottomRightCorner
            | Connection::Vertical
            | Connection::Damaged => true,
            Connection::Obstruction
            | Connection::Horizontal
            | Connection::TopLeftCorner
            | Connection::TopRightCorner => false,
        };
    }
    false
}

fn connect_left(row: usize, col: usize, pcb: &Vec<Vec<Connection>>) -> bool {
    if col > 0 {
        let left = &pcb[row][col - 1];
        return match left {
            Connection::Damaged
            | Connection::TopLeftCorner
            | Connection::BottomLeftCorner
            | Connection::Horizontal => true,
            Connection::Obstruction
            | Connection::Vertical
            | Connection::TopRightCorner
            | Connection::BottomRightCorner => false,
        };
    }
    false
}

fn connect_right(row: usize, col: usize, pcb: &Vec<Vec<Connection>>, ncols: usize) -> bool {
    if col < ncols - 1 {
        let right = &pcb[row][col + 1];
        return match right {
            Connection::Damaged
            | Connection::TopRightCorner
            | Connection::BottomRightCorner
            | Connection::Horizontal => true,
            Connection::Obstruction
            | Connection::Vertical
            | Connection::TopLeftCorner
            | Connection::BottomLeftCorner => false,
        };
    }
    false
}
