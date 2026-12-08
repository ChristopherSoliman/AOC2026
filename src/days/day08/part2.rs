use std::{
    fs::File,
    io::{BufRead, BufReader},
};

const PASSWORD_OFFSET: usize = 100_000_000_000_000;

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
    let start = start + PASSWORD_OFFSET;
    let length = params[2]
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();

    let mut password = String::new();
    let seed_len = seed.len();

    for idx in start..(start + length) {
        let mut i = idx;
        while i > seed.len() {
            let run = get_run(&i, &seed_len);
            i = get_prev_index(&run, &i, &seed_len)
        }
        password.push(seed.chars().nth(i - 1).unwrap());
    }

    password
}

fn get_run(pos: &usize, seed_len: &usize) -> usize {
    // Every run adds 'n' to the length of the string which can be represented as an arithmetic sum
    // with the formula sigma{0->n} = (n(n+1))/2.
    // Therefore: final_len = orig_len + (n(n+1))/2
    // Solving the quadratic equation yields (sqrt(1 + 8 * (final_len - seed_len)) - 1)/2 (we can
    // disregard the other solution as it will always yield negative numbers)
    let sqrt = f32::sqrt(1. + 8. * (*pos as f32 - *seed_len as f32));
    // Take `.ceil()` for since (sqrt-1)/2 for the current 'pos' is a float between [(run - 1)..run]
    ((sqrt - 1.) / 2.).ceil() as usize
}

fn get_prev_index(run: &usize, pos: &usize, seed_len: &usize) -> usize {
    // Get the total length adding by run to the original length of the seed;
    let total_len = seed_len + (run * run + run) / 2;
    // The rule states that we start the nth run by getting the value of string at index 'n'. We get
    // the total length of the string at the current run and subtract (pos - run), since the added
    // string is reversed we must offset the position based on the current run.
    total_len - (pos - run)
}
