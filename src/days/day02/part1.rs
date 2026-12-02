use std::{
    fs::File,
    io::{BufRead, BufReader},
};

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run() -> usize {
    let f = File::open("inputs/day02.txt").expect("File should be there");
    let buf = BufReader::new(f);
    let mut dist = 0;
    let mut curr_wp_i = 0;

    buf.lines()
        .map(|line| line.unwrap().chars().collect::<Vec<_>>())
        .for_each(|chars| {
            for char in chars {
                let dest_wp_i = WAYPOINTS.iter().position(|wp| wp == &char).unwrap();
                if dest_wp_i <= curr_wp_i {
                    dist += 6 - (curr_wp_i - dest_wp_i)
                } else {
                    dist += dest_wp_i - curr_wp_i;
                }
                curr_wp_i = dest_wp_i;
            }
        });

    dist
}
