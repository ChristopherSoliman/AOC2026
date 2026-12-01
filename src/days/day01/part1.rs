use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

pub fn run() -> usize {
    let f = File::open("inputs/day01.txt").expect("File should be there");
    let buf = BufReader::new(f);
    let mut map = HashMap::new();

    for line in buf.lines() {
        let val: usize = line.unwrap().parse().unwrap();
        map.entry(val).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut vec = map.iter().collect::<Vec<_>>();
    vec.sort_by(|a, b| b.1.cmp(a.1));
    vec.iter().take(3).fold(1, |acc, x| acc * x.0)
}
