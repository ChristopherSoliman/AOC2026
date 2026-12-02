use std::{
    fs::File,
    io::{BufRead, BufReader},
};

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run() -> usize {
    let f = File::open("inputs/day02.txt").expect("File should be there");
    let buf = BufReader::new(f);
    let mut dist = 0;
    let mut counts: [usize; 6] = [0; 6];

    buf.lines()
        .map(|line| line.unwrap().chars().collect::<Vec<_>>())
        .for_each(|chars| {
            for char in chars {
                let dest_wp_i = WAYPOINTS.iter().position(|wp| wp == &char).unwrap();
                counts[dest_wp_i] += 1;
            }
        });

    dist += (counts[0] - 1) * 6;
    if counts[0] > 0 {
        dist += 6;
    }
    let mut curr_wp_i = 0;
    for (i, count) in counts[1..].iter().enumerate().rev() {
        let curr_i = i + 1;
        if *count > 0 {
            dist += (count - 1) * 6;
            if curr_i <= curr_wp_i {
                dist += 6 - (curr_wp_i - curr_i)
            } else {
                dist += curr_i - curr_wp_i;
            }
            curr_wp_i = curr_i;
        }
    }

    dist
}
