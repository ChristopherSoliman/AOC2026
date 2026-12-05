use std::{
    collections::VecDeque,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug)]
struct Microwave {
    current: usize,
    buttons: Vec<Button>,
}

impl Microwave {
    fn new(buttons: Vec<Button>) -> Self {
        Self {
            current: 0,
            buttons: buttons,
        }
    }

    fn run(&mut self) -> usize {
        for button in &self.buttons {
            self.current = match button {
                Button::Append(v) => self.current * 10 + v,
                Button::Multiply(v) => self.current * v,
                Button::Divide(v) => self.current / v,
                Button::Replace(a, b) => {
                    let a = a.to_string();
                    let b = b.to_string();
                    self.current.to_string().replace(&a, &b).parse().unwrap()
                }
                Button::Octal => format!("{:o}", self.current).parse().unwrap(),
                Button::Backspace => self.current / 10,
            };
        }
        self.current
    }
}

#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn parse(str: &str) -> Button {
        // Removing the brackets around the command
        let command = &str[1..str.len() - 1];

        if command.contains('*') {
            // multiply
            Button::Multiply(command[1..].parse().unwrap())
        } else if command.contains('/') {
            // divide
            Button::Divide(command[1..].parse().unwrap())
        } else if command.contains("->") {
            // replace
            let dash_pos = command.find('-').unwrap();
            let a = command[0..dash_pos].parse().unwrap();
            let b = command[dash_pos + 2..].parse().unwrap();
            Button::Replace(a, b)
        } else if command.contains("oct") {
            // octal
            Button::Octal
        } else if command.contains("bksp") {
            // backspace
            Button::Backspace
        } else {
            // append
            Button::Append(command.parse().unwrap())
        }
    }
}

pub fn run() -> usize {
    let f = File::open("inputs/day05.txt").expect("File should be there");
    let buf = BufReader::new(f);

    let buttons = buf
        .lines()
        .take(1)
        .map(|l| {
            l.unwrap()
                .split_whitespace()
                .map(|c| Button::parse(c))
                .collect::<Vec<_>>()
        })
        .flatten()
        .collect::<Vec<_>>();

    search(buttons)
}

fn search(buttons: Vec<Button>) -> usize {
    // highest possibe value is 3 append commands (999)
    let mut seen_vals = [false; 1000];
    let mut queue = VecDeque::new();
    for button in &buttons {
        queue.push_back(vec![button.clone()]);
    }

    while let Some(commands) = queue.pop_front() {
        if commands.len() == 3 {
            continue;
        }
        for button in &buttons {
            let mut new_commands = commands.clone();
            new_commands.push(*button);
            let val = Microwave::new(new_commands.clone()).run();
            if seen_vals[val] {
                continue;
            }
            seen_vals[val] = true;
            queue.push_back(new_commands);
        }
    }

    seen_vals
        .iter()
        .enumerate()
        .filter_map(|(i, v)| if *v { Some(i) } else { None })
        .sum()
}
