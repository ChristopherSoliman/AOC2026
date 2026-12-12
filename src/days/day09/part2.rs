use std::{
    fs::File,
    io::{BufRead, BufReader},
};

const COL_MULT: usize = 1000;

#[derive(Debug, Hash, Clone, Copy, Eq, PartialEq)]
struct Coord {
    row: usize,
    col: usize,
}
impl Coord {
    fn from(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    fn offset(&self, direction: &Direction, max_row: usize, max_col: usize) -> Option<Coord> {
        match direction {
            Direction::North => {
                if self.row > 0 {
                    Some(Coord::from(self.row - 1, self.col))
                } else {
                    None
                }
            }
            Direction::East => {
                if self.col + 1 < max_col {
                    Some(Coord::from(self.row, self.col + 1))
                } else {
                    None
                }
            }
            Direction::South => {
                if self.row + 1 < max_row {
                    Some(Coord::from(self.row + 1, self.col))
                } else {
                    None
                }
            }
            Direction::West => {
                if self.col > 0 {
                    Some(Coord::from(self.row, self.col - 1))
                } else {
                    None
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}
impl Direction {
    fn from(curr: &Coord, prev: &Coord) -> Self {
        if curr.col == prev.col {
            if curr.row > prev.row {
                Self::South
            } else if curr.row < prev.row {
                Self::North
            } else {
                panic!("No offset")
            }
        } else if curr.row == prev.row {
            if curr.col > prev.col {
                Self::East
            } else if curr.col < prev.col {
                Self::West
            } else {
                panic!("No offset")
            }
        } else {
            panic!("No offset")
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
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
    fn from_exits(a: &Direction, b: &Direction) -> Connection {
        if a == b {
            panic!("Same direction");
        }
        match (a, b) {
            (Direction::North, Direction::North) => panic!("Same direction"),
            (Direction::North, Direction::East) | (Direction::East, Direction::North) => {
                Self::BottomLeftCorner
            }
            (Direction::North, Direction::South) | (Direction::South, Direction::North) => {
                Self::Vertical
            }
            (Direction::North, Direction::West) | (Direction::West, Direction::North) => {
                Self::BottomRightCorner
            }
            (Direction::East, Direction::South) | (Direction::South, Direction::East) => {
                Self::TopLeftCorner
            }
            (Direction::East, Direction::West) | (Direction::West, Direction::East) => {
                Self::Horizontal
            }
            (Direction::South, Direction::West) | (Direction::West, Direction::South) => {
                Self::TopRightCorner
            }
            _ => unreachable!("Same direction"),
        }
    }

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
    fn navigate(&self, row: i32, col: i32, direction: &Direction) -> (i32, i32) {
        match self {
            Connection::Obstruction => (-1, -1),
            Connection::Damaged => (row, col),
            Connection::Vertical => {
                if direction == &Direction::North {
                    (row - 1, col)
                } else {
                    (row + 1, col)
                }
            }
            Connection::Horizontal => {
                if direction == &Direction::West {
                    (row, col - 1)
                } else {
                    (row, col + 1)
                }
            }
            Connection::TopLeftCorner => {
                if direction == &Direction::North {
                    (row, col + 1)
                } else {
                    (row + 1, col)
                }
            }
            Connection::TopRightCorner => {
                if direction == &Direction::North {
                    (row, col - 1)
                } else {
                    (row + 1, col)
                }
            }
            Connection::BottomLeftCorner => {
                if direction == &Direction::South {
                    (row, col + 1)
                } else {
                    (row - 1, col)
                }
            }
            Connection::BottomRightCorner => {
                if direction == &Direction::South {
                    (row, col - 1)
                } else {
                    (row - 1, col)
                }
            }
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

    find_traces(&mut pcb);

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

fn find_traces(pcb: &mut Vec<Vec<Connection>>) {
    let nrows = pcb.len();
    let ncols = pcb[0].len();
    pcb[0][0] = Connection::TopLeftCorner;
    pcb[0][ncols - 1] = Connection::TopRightCorner;
    pcb[nrows - 1][0] = Connection::BottomLeftCorner;
    pcb[nrows - 1][ncols - 1] = Connection::BottomRightCorner;

    let mut changed = true;
    while changed {
        changed = false;
        for r in 0..nrows {
            for c in 0..ncols {
                if let Connection::Damaged = pcb[r][c] {
                    let coord = Coord::from(r, c);
                    let options = get_options(&coord, pcb);
                    if options.len() == 1 {
                        pcb[r][c] = options[0];
                        changed = true;
                    } else {
                        let (open_exits, forced_exits) = get_exits(&coord, &pcb);
                        if open_exits.len() == 2 && forced_exits.len() == 1 {
                            let possible_connections = open_exits
                                .iter()
                                .filter_map(|dir| {
                                    let connection = Connection::from_exits(&forced_exits[0], &dir);
                                    let mut new_pcb = pcb.clone();
                                    new_pcb[r][c] = connection;
                                    let current = Coord::from(r, c);
                                    let target = current
                                        .offset(&dir, new_pcb.len(), new_pcb[0].len())
                                        .unwrap();
                                    let target_options = get_options(&target, &new_pcb);
                                    if target_options.len() == 1 {
                                        new_pcb[target.row][target.col] = target_options[0];
                                        let trace_pos = trace(&target, &current, &new_pcb);
                                        if trace_pos == target {
                                            None
                                        } else {
                                            Some(connection)
                                        }
                                    } else if target_options.len() == 0 {
                                        None
                                    } else {
                                        Some(connection)
                                    }
                                })
                                .collect::<Vec<_>>();

                            if possible_connections.len() == 1 {
                                pcb[r][c] = possible_connections[0];
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
    }
}

fn get_exits(coord: &Coord, pcb: &Vec<Vec<Connection>>) -> (Vec<Direction>, Vec<Direction>) {
    let mut open = vec![];
    let mut forced = vec![];

    for dir in [
        Direction::North,
        Direction::South,
        Direction::East,
        Direction::West,
    ] {
        if let Some(new_pos) = coord.offset(&dir, pcb.len(), pcb[0].len()) {
            let connection = pcb[new_pos.row][new_pos.col];
            if connection == Connection::Damaged {
                open.push(dir);
            } else if connection != Connection::Obstruction {
                match dir {
                    Direction::North => {
                        if [
                            Connection::Vertical,
                            Connection::TopLeftCorner,
                            Connection::TopRightCorner,
                        ]
                        .contains(&connection)
                        {
                            forced.push(dir);
                        }
                    }
                    Direction::East => {
                        if [
                            Connection::Horizontal,
                            Connection::BottomRightCorner,
                            Connection::TopRightCorner,
                        ]
                        .contains(&connection)
                        {
                            forced.push(dir);
                        }
                    }
                    Direction::South => {
                        if [
                            Connection::Vertical,
                            Connection::BottomRightCorner,
                            Connection::BottomLeftCorner,
                        ]
                        .contains(&connection)
                        {
                            forced.push(dir);
                        }
                    }
                    Direction::West => {
                        if [
                            Connection::Horizontal,
                            Connection::TopLeftCorner,
                            Connection::BottomLeftCorner,
                        ]
                        .contains(&connection)
                        {
                            forced.push(dir);
                        }
                    }
                }
            }
        } else {
            continue;
        }
    }

    (open, forced)
}

fn get_options(coord: &Coord, pcb: &Vec<Vec<Connection>>) -> Vec<Connection> {
    let (open_exits, forced_exits) = get_exits(&coord, &pcb);

    if forced_exits.len() == 2 {
        vec![Connection::from_exits(&forced_exits[0], &forced_exits[1])]
    } else if forced_exits.len() == 1 {
        return open_exits
            .iter()
            .map(|dir| Connection::from_exits(&forced_exits[0], &dir))
            .collect::<Vec<_>>();
    } else if forced_exits.len() == 0 {
        let mut options = vec![];
        for i in 0..open_exits.len() {
            for j in 0..open_exits.len() {
                if i == j {
                    continue;
                }
                let connection = Connection::from_exits(&open_exits[i], &open_exits[j]);
                if !options.contains(&connection) {
                    options.push(connection);
                }
            }
        }
        options
    } else {
        vec![]
    }
}

fn trace(start: &Coord, prev: &Coord, pcb: &Vec<Vec<Connection>>) -> Coord {
    let mut coord = *start;
    let mut prev = *prev;
    let mut dir = Direction::from(&coord, &prev);
    while pcb[coord.row][coord.col] != Connection::Damaged {
        let (new_row, new_col) =
            pcb[coord.row][coord.col].navigate(coord.row as i32, coord.col as i32, &dir);
        prev = coord;
        coord = Coord::from(new_row as usize, new_col as usize);
        if coord == *start {
            break;
        }
        dir = Direction::from(&coord, &prev);
    }
    return coord;
}
