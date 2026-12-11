use std::{
    collections::{HashMap, HashSet, VecDeque},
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

fn steps_to_shelters(region: &Vec<Vec<char>>) -> usize {
    let mut robots = Vec::new();
    for (i, row) in region.iter().enumerate() {
        for (j, pos) in row.iter().enumerate() {
            if *pos == '@' {
                robots.push(vec![(i, j)]);
            }
        }
    }

    let mut steps = 0;
    let mut invalid: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    let mut occuped_shelters = HashSet::new();
    for robot in robots {
        let mut q = VecDeque::new();
        q.push_back(robot.clone());
        let mut seen = HashSet::new();

        while let Some(path) = q.pop_front() {
            let pos = path.iter().last().unwrap();
            if region[pos.0][pos.1] == 'S' && !occuped_shelters.contains(&(pos.0, pos.1)) {
                occuped_shelters.insert((pos.0, pos.1));
                path.clone()
                    .into_iter()
                    .enumerate()
                    .for_each(|(step, pos)| {
                        invalid
                            .entry(step)
                            .and_modify(|inv| inv.push(pos))
                            .or_insert(vec![pos]);
                    });
                steps += path.len() - 1;
                break;
            }

            if !seen.insert(*pos) {
                continue;
            }

            if let Some(invalids) = invalid.get(&(path.len() - 1)) {
                if invalids.contains(&pos) {
                    continue;
                }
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
                let mut new_path = path.clone();
                new_path.push(new_pos);
                q.push_back(new_path);
            }
        }
    }
    steps
}
