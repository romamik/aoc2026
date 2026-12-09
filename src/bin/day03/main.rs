/*
Given a map of trees we need to count how many times 4 trees are in corners of the square (of any size)

The bruteforce approach would be to iterate over all points, and for every point to consider it a top-left
corner of all possible squares and check if there are trees in three other corners.
It would be n^3, my map is less than 150x150, so it should be doable.

For part 2 squares can be rotated!
*/

use std::fmt::{Debug, Write};

struct Input {
    data: Vec<bool>,
    width: usize,
    height: usize,
}

impl Debug for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                f.write_char(if self.at(x, y) { '#' } else { '.' })?;
            }
            f.write_char('\n')?;
        }
        Ok(())
    }
}

impl Input {
    fn at(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height && self.data[x + y * self.width]
    }
}

#[derive(Debug)]
struct Test {
    expected: usize,
    input: Input,
}

fn parse_input<'a>(lines: impl Iterator<Item = &'a str>) -> Input {
    let mut height = 0usize;
    let mut width = 0usize;
    let mut data = Vec::new();
    for line in lines {
        if height == 0 {
            width = line.len()
        } else {
            assert_eq!(width, line.len())
        };
        height += 1;
        for char in line.chars() {
            data.push(char == '#');
        }
    }
    Input {
        data,
        width,
        height,
    }
}

fn parse_tests(input: &'static str) -> Vec<Test> {
    input
        .split("\n\n")
        .map(|test_input| {
            let mut lines = test_input.split("\n");
            let first_line = lines.next().unwrap();
            let expected = first_line.parse::<usize>().unwrap();
            let input = parse_input(lines);
            Test { expected, input }
        })
        .collect()
}

fn solve_pt1(input: &Input) -> usize {
    let mut count = 0usize;
    for x in 0..input.width {
        for y in 0..input.height {
            if !input.at(x, y) {
                continue;
            }
            for size in 1..(input.width - x).min(input.height - y) {
                let xx = x + size;
                let yy = y + size;
                if input.at(xx, y) && input.at(x, yy) && input.at(xx, yy) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn main() {
    let tests = parse_tests(include_str!("test.txt"));
    for test in tests {
        assert_eq!(test.expected, solve_pt1(&test.input));
    }

    let input = parse_input(include_str!("input.txt").split("\n"));
    dbg!(solve_pt1(&input));
}
