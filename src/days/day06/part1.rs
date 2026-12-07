use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

pub fn run() -> usize {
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

    loop {
        let leafs = get_leafs(&lights);
        for leaf in leafs {
            remove_leaf(&mut lights, leaf);
        }

        if lights.len() == 1 {
            return *lights.keys().next().unwrap();
        }
    }
}

fn remove_leaf(lights: &mut HashMap<usize, Vec<usize>>, leaf: usize) {
    if let Some((leaf, children)) = lights.remove_entry(&leaf) {
        for child in children {
            if let Some(n) = lights.get_mut(&child) {
                if let Some(pos) = n.iter().position(|n| *n == leaf) {
                    n.remove(pos);
                }
            }
        }
    }
}

fn get_leafs(lights: &HashMap<usize, Vec<usize>>) -> Vec<usize> {
    lights
        .iter()
        .filter_map(|(k, v)| if v.len() < 4 { Some(*k) } else { None })
        .collect::<Vec<_>>()
}
