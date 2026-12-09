/*
Given a map of trees we need to count how many times 4 trees are in corners of the square (of any size)

The bruteforce approach would be to iterate over all points, and for every point to consider it a top-left
corner of all possible squares and check if there are trees in three other corners.
It would be n^3, my map is less than 150x150, so it should be doable.

For part 2 squares can be rotated!
We actually can try to reuse previous strategy: just also iterate over rotation angles, this will multiply
our complexity by constant, so it is same O(n^3), but this will be hard to implement.

Instead we can go over tree pairs and consider them top-left and top-right corners of the square, and
check if there are bottom left and right ones. Geometrically it is much easier.

Also, it will be O(N^2) from the tree count, and tree count will be max Size^2, so it is max Size^4, that's
a lot, but actually N is much lower.

*/

use std::fmt::{Debug, Write};

struct Input {
    data: Vec<bool>,
    trees: Vec<(i32, i32)>,
    width: i32,
    height: i32,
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
    fn at(&self, x: i32, y: i32) -> bool {
        x >= 0
            && y >= 0
            && x < self.width
            && y < self.height
            && self.data[(x + y * self.width) as usize]
    }
}

#[derive(Debug)]
struct Test {
    expected: usize,
    input: Input,
}

fn parse_input<'a>(lines: impl Iterator<Item = &'a str>) -> Input {
    let mut height = 0;
    let mut width = 0;
    let mut data = Vec::new();
    let mut trees = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if height == 0 {
            width = line.len() as i32
        } else {
            assert_eq!(width, line.len() as i32)
        };
        for (x, char) in line.chars().enumerate() {
            data.push(char == '#');
            if char == '#' {
                trees.push((x as i32, height));
            }
        }
        height += 1;
    }
    Input {
        data,
        trees,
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

fn solve_pt2(input: &Input) -> usize {
    let mut count = 0;
    for i in 0..input.trees.len() {
        // top-left tree
        let (x0, y0) = input.trees[i];
        for j in i + 1..input.trees.len() {
            // top-right tree, it should be to right and to bottom of the top-left tree
            // trees array is already sorted by y,x
            let (x1, y1) = input.trees[j];
            if x1 <= x0 {
                continue;
            }

            let dx = x1 - x0;
            let dy = y1 - y0;

            // bottom-left tree
            let (x2, y2) = (x0 - dy, y0 + dx);
            if !input.at(x2, y2) {
                continue;
            }

            // bottom-right tree
            let (x3, y3) = (x1 - dy, y1 + dx);
            if !input.at(x3, y3) {
                continue;
            }

            count += 1;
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

    let tests_pt2 = parse_tests(include_str!("test_pt2.txt"));
    for test in tests_pt2 {
        assert_eq!(test.expected, solve_pt2(&test.input));
    }
    dbg!(solve_pt2(&input));
}
