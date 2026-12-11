use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
};

const DIRS: [(i32, i32); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

pub fn run() -> usize {
    let f = File::open("inputs/day10.txt").expect("File should be there");
    let buf = BufReader::new(f);

    let mut regions = Vec::new();

    let mut tmp_region: Vec<Vec<char>> = Vec::new();
    for line in buf.lines().map(|l| l.unwrap()) {
        tmp_region.push(line.chars().collect());
        if line.is_empty() {
            regions.push(tmp_region);
            tmp_region = Vec::new();
        }
    }
    regions.push(tmp_region);

    regions
        .iter()
        .map(|region| steps_to_shelters(&region))
        .product()
}

fn steps_to_target(row: usize, col: usize, region: &Vec<Vec<char>>) -> usize {
    let mut q = VecDeque::new();
    q.push_back(((row, col), 0));
    let mut seen = HashSet::new();
    while let Some((pos, steps)) = q.pop_front() {
        if region[pos.0][pos.1] == 'S' {
            return steps;
        }

        if !seen.insert(pos) {
            continue;
        }

        for dir in DIRS {
            let (new_r, new_c) = ((pos.0 as i32 + dir.0), (pos.1 as i32 + dir.1));
            if new_r < 0
                || new_c < 0
                || new_r > region.len() as i32
                || new_c > region[0].len() as i32
            {
                continue;
            }
            let new_pos = (new_r as usize, new_c as usize);
            if region[new_pos.0][new_pos.1] == '#' {
                continue;
            }
            q.push_back((new_pos, steps + 1));
        }
    }
    panic!("No target found");
}

fn heuristic(
    robots: &Vec<(usize, usize)>,
    region: &Vec<Vec<char>>,
    shortest: &mut HashMap<(usize, usize), usize>,
) -> usize {
    robots
        .iter()
        .map(|robot| {
            if let Some(steps) = shortest.get(&robot) {
                return *steps;
            }
            let steps = steps_to_target(robot.0, robot.1, region);
            shortest.insert(*robot, steps);
            steps
        })
        .max()
        .unwrap()
}

fn steps_to_shelters(region: &Vec<Vec<char>>) -> usize {
    let mut robots = Vec::new();
    for (i, row) in region.iter().enumerate() {
        for (j, pos) in row.iter().enumerate() {
            if *pos == '@' {
                robots.push((i, j));
            }
        }
    }

    let mut q = BinaryHeap::new();
    let mut g_score = HashMap::new();
    let mut f_score = HashMap::new();

    let mut shortest_distances = HashMap::new();
    g_score.insert(robots.clone(), 0);
    f_score.insert(
        robots.clone(),
        heuristic(&robots, region, &mut shortest_distances),
    );
    q.push((Reverse(f_score[&robots]), robots.clone()));
    let mut seen = HashSet::new();

    while let Some((Reverse(_), positions)) = q.pop() {
        if positions.iter().all(|pos| region[pos.0][pos.1] == 'S') {
            let mut set = HashSet::new();
            if positions.iter().all(move |p| set.insert(p)) {
                return g_score[&positions];
            }
        }

        if seen.contains(&positions) {
            continue;
        }
        seen.insert(positions.clone());

        for dir in DIRS {
            let mut new_positions = positions.clone();
            for (id, pos) in positions.iter().enumerate() {
                let (new_r, new_c) = ((pos.0 as i32 + dir.0), (pos.1 as i32 + dir.1));
                if new_r < 0
                    || new_c < 0
                    || new_r > region.len() as i32
                    || new_c > region[0].len() as i32
                {
                    continue;
                }
                let new_pos = (new_r as usize, new_c as usize);
                if region[new_pos.0][new_pos.1] == '#' {
                    continue;
                }
                new_positions[id] = new_pos;
            }
            if let Some(g) = g_score.get(&new_positions)
                && g_score[&positions] + 1 > *g
            {
                continue;
            }
            g_score.insert(new_positions.clone(), g_score[&positions] + 1);
            f_score.insert(
                new_positions.clone(),
                g_score[&new_positions]
                    + heuristic(&new_positions, region, &mut shortest_distances),
            );
            q.push((Reverse(f_score[&new_positions]), new_positions.clone()));
        }
    }
    panic!("No solution found");
}
