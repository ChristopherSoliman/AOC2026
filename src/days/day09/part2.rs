use std::{
    collections::{HashMap, VecDeque},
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
    let test = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";
    //     let test = "F7F7
    // ..||
    // ...|
    // L..J";
    //     let test = "F-7#F7
    // L7|FJ|
    // FJLJFJ
    // L7F7L7
    // FJ|L7|
    // L-J#LJ";
    let pcb = buf
        .lines()
        .map(|l| l.unwrap())
        .map(|l| l.chars().map(|c| Connection::from(c)).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let pcb = search(pcb);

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

fn print(pcb: &Vec<Vec<Connection>>) {
    println!("==================================");
    for row in pcb {
        for col in row {
            print!("{}", Into::<char>::into(col));
        }
        println!();
    }
    println!("==================================");
}

fn find_traces(pcb: &mut Vec<Vec<Connection>>) {
    let nrows = pcb.len();
    let ncols = pcb[0].len();

    let mut changed = true;
    while changed {
        changed = false;
        for r in 0..nrows {
            for c in 0..ncols {
                if let Connection::Damaged = pcb[r][c] {
                    let coord = Coord::from(r, c);
                    if let Some(forced) = forced_connection(&coord, pcb, nrows, ncols) {
                        pcb[r][c] = forced;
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
                                    if let None = loop_end(&new_pcb) {
                                        // the neighbour has a forced connection that causes a loop
                                        None
                                    } else {
                                        // the neighbour has a forced connection that doesn't cause a loop
                                        Some(connection)
                                    }
                                })
                                .collect::<Vec<_>>();

                            if possible_connections.len() == 1 {
                                // println!("Found Connection");
                                pcb[r][c] = possible_connections[0];
                                // dbg!(r, c);
                                changed = true;
                                //print(&pcb);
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

fn forced_connection(
    coord: &Coord,
    pcb: &Vec<Vec<Connection>>,
    nrows: usize,
    ncols: usize,
) -> Option<Connection> {
    if let Some(corner) = corner(coord, &pcb, nrows, ncols) {
        Some(corner)
    } else if vertical(coord, &pcb, ncols, nrows) {
        Some(Connection::Vertical)
    } else if horizontal(coord, &pcb, ncols, nrows) {
        Some(Connection::Horizontal)
    } else {
        None
    }
}

fn test_connection(coord: &Coord, pcb: &Vec<Vec<Connection>>, direction: &Direction) -> bool {
    let (new_row, new_col) =
        pcb[coord.row][coord.col].navigate(coord.row as i32, coord.col as i32, direction);
    if new_row < 0 || new_col < 0 || new_row > pcb.len() as i32 || new_col > pcb[0].len() as i32 {
        return false;
    }
    let neighbour = Coord::from(new_row as usize, new_col as usize);
    assert_ne!(&neighbour, coord);
    if let Some(forced) = forced_connection(&neighbour, pcb, pcb.len(), pcb[0].len()) {
        let mut new_pcb = pcb.clone();
        new_pcb[neighbour.row][neighbour.col] = forced;
        if let None = loop_end(&new_pcb) {
            // the neighbour has a forced connection that causes a loop
            false
        } else {
            // the neighbour has a forced connection that doesn't cause a loop
            true
        }
    } else {
        // The neighbour doesn't have a forced connection the new connection is valid
        true
    }
}

fn get_options(coord: &Coord, pcb: &Vec<Vec<Connection>>) -> Vec<Connection> {
    let mut options = vec![];
    let connect_above = connect_above(coord, pcb);
    let connect_below = connect_below(coord, pcb, pcb.len());
    let connect_left = connect_left(coord, pcb);
    let connect_right = connect_right(coord, pcb, pcb[0].len());

    if connect_above && connect_below {
        options.push(Connection::Vertical);
    }
    if connect_above && connect_left {
        options.push(Connection::BottomRightCorner);
    }
    if connect_above && connect_right {
        options.push(Connection::BottomLeftCorner);
    }
    if connect_below && connect_left {
        options.push(Connection::TopRightCorner);
    }
    if connect_below && connect_right {
        options.push(Connection::TopLeftCorner);
    }
    if connect_left && connect_right {
        options.push(Connection::Horizontal);
    }

    options
}

fn search(mut pcb: Vec<Vec<Connection>>) -> Vec<Vec<Connection>> {
    let mut q = VecDeque::new();
    let nrows = pcb.len();
    let ncols = pcb[0].len();
    // let mut unallowed: HashMap<usize, HashMap<Coord, Connection>> = HashMap::new();
    find_traces(&mut pcb);
    //print(&pcb);
    let end = loop_end(&pcb);
    q.push_back((0, pcb, end));
    // unallowed.insert(0, HashMap::new());
    while let Some((run, pcb, prev_end)) = q.pop_back() {
        dbg!(
            pcb.iter()
                .flatten()
                .filter(|c| **c == Connection::Damaged)
                .count()
        );
        match prev_end {
            Some((coord, _)) if coord.row == 0 && coord.col == 0 => return pcb.clone(),
            Some((coord, direction)) => {
                let options = get_options(&coord, &pcb);
                // let options = match direction {
                //     Direction::North => {
                //         let mut options = vec![];
                //         if connect_above(&coord, &pcb) {
                //             options.push(Connection::Vertical);
                //         }
                //         if connect_left(&coord, &pcb) {
                //             options.push(Connection::TopRightCorner);
                //         }
                //         if connect_right(&coord, &pcb, ncols) {
                //             options.push(Connection::TopLeftCorner);
                //         }
                //         options
                //     }
                //     Direction::East => {
                //         let mut options = vec![];
                //         if connect_right(&coord, &pcb, ncols) {
                //             options.push(Connection::Horizontal);
                //         }
                //         if connect_above(&coord, &pcb) {
                //             options.push(Connection::BottomRightCorner);
                //         }
                //         if connect_below(&coord, &pcb, nrows) {
                //             options.push(Connection::TopRightCorner);
                //         }
                //         options
                //     }
                //     Direction::South => {
                //         let mut options = vec![];
                //         if connect_below(&coord, &pcb, nrows) {
                //             options.push(Connection::Vertical);
                //         }
                //         if connect_left(&coord, &pcb) {
                //             options.push(Connection::BottomRightCorner);
                //         }
                //         if connect_right(&coord, &pcb, ncols) {
                //             options.push(Connection::BottomLeftCorner);
                //         }
                //         options
                //     }
                //     Direction::West => {
                //         let mut options = vec![];
                //         if connect_left(&coord, &pcb) {
                //             options.push(Connection::Horizontal);
                //         }
                //         if connect_above(&coord, &pcb) {
                //             options.push(Connection::BottomLeftCorner);
                //         }
                //         if connect_below(&coord, &pcb, nrows) {
                //             options.push(Connection::TopLeftCorner);
                //         }
                //         options
                //     }
                // };

                for (branch, option) in options.iter().enumerate() {
                    let mut new_pcb = pcb.clone();
                    new_pcb[coord.row][coord.col] = *option;
                    // dbg!(&coord);
                    // if let Some(invalid) = unallowed[&run].get(&coord)
                    //     && invalid == option
                    // {
                    //     continue;
                    // }
                    if test_connection(&coord, &new_pcb, &direction) {
                        // if coord.row == 2 && coord.col == 1 {
                        // dbg!(&option);
                        //print(&new_pcb);
                        // }
                        // for i in 0..nrows {
                        //     for j in 0..ncols {
                        //         if let Some(conn) = unallowed.get(&Coord::from(i, j)) {
                        //             if &option == conn {
                        //                 continue 'outer;
                        //             }
                        //         }
                        //     }
                        // }
                        let mut new_pcb = pcb.clone();
                        new_pcb[coord.row][coord.col] = *option;
                        find_traces(&mut new_pcb);
                        if let Some(end) = loop_end(&new_pcb) {
                            // unallowed.insert(run + branch, unallowed[&run].clone());
                            q.push_back((run + branch, new_pcb, Some(end)));
                        }
                        // } else {
                        //     unallowed.entry(run).and_modify(|u| {
                        //         u.insert(coord, *option);
                        //     });
                        // }
                        // } else {
                        //     unallowed.entry(run).and_modify(|u| {
                        //         u.insert(coord, *option);
                        // });
                    }
                }
            }

            None => continue,
        }
    }
    panic!("No solution found");
}

fn loop_end(pcb: &Vec<Vec<Connection>>) -> Option<(Coord, Direction)> {
    let mut coord = Coord::from(0, 1);
    let mut prev = Coord::from(0, 0);
    let mut loop_length = 1;
    while !(coord.row == 0 && coord.col == 0) {
        let trace = &pcb[coord.row][coord.col];
        let direction = Direction::from(&coord, &prev);
        let (new_row, new_col) = trace.navigate(coord.row as i32, coord.col as i32, &direction);
        if new_row < 0 || new_col < 0 || new_row > pcb.len() as i32 || new_col > pcb[0].len() as i32
        {
            return None;
        }
        let new_coord = Coord::from(new_row as usize, new_col as usize);
        if new_coord == coord {
            let direction = Direction::from(&coord, &prev);
            return Some((new_coord, direction));
        }
        if new_coord.row > coord.row && !connect_below(&coord, pcb, pcb.len())
            || new_coord.row < coord.row && !connect_above(&coord, pcb)
            || new_coord.col > coord.col && !connect_right(&coord, pcb, pcb.len())
            || new_coord.col < coord.col && !connect_left(&coord, pcb)
        {
            return None;
        }
        prev = coord;
        coord = new_coord;
        loop_length += 1;
    }
    if loop_length
        == pcb
            .iter()
            .flatten()
            .filter(|c| c != &&Connection::Obstruction)
            .count()
    {
        let direction = Direction::from(&coord, &prev);
        Some((coord, direction))
    } else {
        None
    }
}

fn vertical(coord: &Coord, pcb: &Vec<Vec<Connection>>, ncols: usize, nrows: usize) -> bool {
    connect_above(coord, pcb)
        && connect_below(coord, pcb, nrows)
        && pcb[coord.row - 1][coord.col] != Connection::Damaged
        && pcb[coord.row + 1][coord.col] != Connection::Damaged
        || (!connect_right(coord, pcb, ncols) && !connect_left(coord, pcb))
}

fn horizontal(coord: &Coord, pcb: &Vec<Vec<Connection>>, ncols: usize, nrows: usize) -> bool {
    connect_right(coord, pcb, ncols)
        && connect_left(coord, pcb)
        && pcb[coord.row][coord.col - 1] != Connection::Damaged
        && pcb[coord.row][coord.col + 1] != Connection::Damaged
        || (!connect_above(coord, pcb) && !connect_below(coord, pcb, nrows))
}

fn corner(
    coord: &Coord,
    pcb: &Vec<Vec<Connection>>,
    nrows: usize,
    ncols: usize,
) -> Option<Connection> {
    if coord.row == 0 && coord.col == 0 {
        Some(Connection::TopLeftCorner)
    } else if coord.row == 0 && coord.col == ncols - 1 {
        Some(Connection::TopRightCorner)
    } else if coord.row == nrows - 1 && coord.col == 0 {
        Some(Connection::BottomLeftCorner)
    } else if coord.row == nrows - 1 && coord.col == ncols - 1 {
        Some(Connection::BottomRightCorner)
    } else {
        let connect_above = connect_above(coord, &pcb);
        let connect_below = connect_below(coord, &pcb, nrows);
        let connect_left = connect_left(coord, &pcb);
        let connect_right = connect_right(coord, &pcb, ncols);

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
            let above = &pcb[coord.row - 1][coord.col];
            let left = &pcb[coord.row][coord.col - 1];
            if above != &Connection::Damaged && left != &Connection::Damaged {
                return Some(Connection::BottomRightCorner);
            }
        }

        // Bottom Left Corner
        if connect_above && connect_right {
            let above = &pcb[coord.row - 1][coord.col];
            let right = &pcb[coord.row][coord.col + 1];
            if above != &Connection::Damaged && right != &Connection::Damaged {
                return Some(Connection::BottomLeftCorner);
            }
        }

        // Top Right Corner
        if connect_below && connect_left {
            let below = &pcb[coord.row + 1][coord.col];
            let left = &pcb[coord.row][coord.col - 1];
            if below != &Connection::Damaged && left != &Connection::Damaged {
                return Some(Connection::TopRightCorner);
            }
        }

        // Top Left Corner
        if connect_below && connect_right {
            let below = &pcb[coord.row + 1][coord.col];
            let right = &pcb[coord.row][coord.col + 1];
            if below != &Connection::Damaged && right != &Connection::Damaged {
                return Some(Connection::TopLeftCorner);
            }
        }
        None
    }
}

fn connect_above(coord: &Coord, pcb: &Vec<Vec<Connection>>) -> bool {
    if coord.row > 0 {
        let above = &pcb[coord.row - 1][coord.col];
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

fn connect_below(coord: &Coord, pcb: &Vec<Vec<Connection>>, nrows: usize) -> bool {
    if coord.row < nrows - 1 {
        let below = &pcb[coord.row + 1][coord.col];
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

fn connect_left(coord: &Coord, pcb: &Vec<Vec<Connection>>) -> bool {
    if coord.col > 0 {
        let left = &pcb[coord.row][coord.col - 1];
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

fn connect_right(coord: &Coord, pcb: &Vec<Vec<Connection>>, ncols: usize) -> bool {
    if coord.col < ncols - 1 {
        let right = &pcb[coord.row][coord.col + 1];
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
