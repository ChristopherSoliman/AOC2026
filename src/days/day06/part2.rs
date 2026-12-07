use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
};

type Coords = (i32, i32);

const TARGET: usize = 2026;
const COORDS_1: Coords = (47, 30);
const COORDS_2: Coords = (29, 59);
const COORDS_3: Coords = (56, 35);

pub fn run() -> String {
    let f = File::open("inputs/day06.txt").expect("File should be there");
    let buf = BufReader::new(f);

    let mut lights: HashMap<usize, Vec<usize>> = HashMap::new();
    buf.lines().map(|l| l.unwrap()).for_each(|l| {
        let (src, dest) = l.split_once('-').unwrap();
        let src: usize = src.parse().unwrap();
        for d in dest.split(",") {
            let dest: usize = d.parse().unwrap();
            lights
                .entry(src)
                .and_modify(|s| s.push(dest))
                .or_insert(vec![dest]);
            lights
                .entry(dest)
                .and_modify(|s| s.push(src))
                .or_insert(vec![src]);
        }
    });

    let corners = get_corners(&lights);

    for corner in corners {
        let corner_adj = lights.get(&corner).unwrap().clone();
        for start in [0, 1] {
            let grid = build_grid(&lights, &corner, &corner_adj, &start);
            let mut coords = [grid[&1], grid[&2], grid[&3], grid[&TARGET]];

            if check_coords(&coords) {
                translate(&mut coords);
                return format!("{},{}", coords[3].0, coords[3].1);
            }
        }
    }

    String::new()
}

fn translate(coords: &mut [Coords; 4]) {
    let translation = (
        (COORDS_1.0 - coords[0].0 as i32),
        (COORDS_1.1 - coords[0].1 as i32),
    );
    for coord in coords {
        *coord = (coord.0 + translation.0, coord.1 + translation.1);
    }
}

fn check_coords([coord1, coord2, coord3, _]: &[Coords; 4]) -> bool {
    coord1.0 - coord2.0 == COORDS_1.0 - COORDS_2.0
        && coord2.0 - coord3.0 == COORDS_2.0 - COORDS_3.0
        && coord1.1 - coord2.1 == COORDS_1.1 - COORDS_2.1
        && coord2.1 - coord3.1 == COORDS_2.1 - COORDS_3.1
}

fn build_grid(
    lights: &HashMap<usize, Vec<usize>>,
    corner: &usize,
    adj: &Vec<usize>,
    flag: &usize,
) -> HashMap<usize, (i32, i32)> {
    let mut grid = HashMap::new();
    grid.insert(*corner, (0, 0));

    if *flag == 1 {
        grid.insert(adj[0], (0, 1));
        grid.insert(adj[1], (1, 0));
    } else {
        grid.insert(adj[1], (0, 1));
        grid.insert(adj[0], (1, 0));
    }
    let mut q = VecDeque::from(vec![adj[0], adj[1]]);
    let mut seen = HashSet::from([*corner]);

    while let Some(node) = q.pop_front() {
        if !seen.insert(node) {
            continue;
        }

        if !grid.contains_key(&node) {
            let placed_children = lights
                .get(&node)
                .unwrap()
                .iter()
                .filter_map(|child| grid.get(child))
                .collect::<Vec<_>>();

            let (new_row, new_col) = match placed_children.len() {
                1 => {
                    if placed_children[0].0 == 0 {
                        (0, placed_children[0].1 + 1)
                    } else {
                        (placed_children[0].0 + 1, 0)
                    }
                }
                2 => {
                    let coords_a = placed_children[0];
                    let coords_b = placed_children[1];
                    (coords_a.0.max(coords_b.0), coords_a.1.max(coords_b.1))
                }
                _ => panic!("More than two neighbours placed"),
            };

            grid.insert(node, (new_row, new_col));
        }
        let unplaced = lights
            .get(&node)
            .unwrap()
            .iter()
            .filter(|c| !seen.contains(c));

        q.extend(unplaced);
    }
    grid
}

fn get_corners(lights: &HashMap<usize, Vec<usize>>) -> Vec<usize> {
    lights
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .collect::<Vec<_>>()
}
