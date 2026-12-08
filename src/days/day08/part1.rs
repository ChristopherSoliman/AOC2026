use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn run() -> String {
    let f = File::open("inputs/day08.txt").expect("File should be there");
    let buf = BufReader::new(f);
    let params = buf.lines().map(|l| l.unwrap()).collect::<Vec<_>>();

    let seed = params[0].split_once(": ").unwrap().1;

    let start = params[1]
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();

    let length = params[2]
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();

    let mut password = seed.to_string();

    let mut n = 1;
    while password.len() < start + length {
        extend(&mut password, n);
        n += 1;
    }

    password[start - 1..(start - 1 + length)].to_string()
}

fn extend(password: &mut String, n: usize) {
    let start = n - 1;
    let end = 2 * n - 1;
    let substr = &password[start..end]
        .chars()
        .into_iter()
        .rev()
        .collect::<String>();
    password.push_str(&substr);
}
