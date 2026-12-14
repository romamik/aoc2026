/*
We get description of the shovel location in form like
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B

In part 1 we need to find a shovel coordinates.

We can just resolve it recursively starting from shovel.

*/
use std::collections::HashMap;

use itertools::Itertools;

#[derive(Debug, PartialEq)]
enum Location<'a> {
    Absolute(i32, i32),
    Relative(&'a str, i32, i32),
    Between(&'a str, &'a str),
}

type Input<'a> = HashMap<&'a str, Location<'a>>;

fn parse_input<'a>(input: &'a str) -> Input<'a> {
    fn parse_pos(s: &str) -> (i32, i32) {
        let (x, y) = s.split_once(",").unwrap();
        (
            x.trim_prefix("+").parse().unwrap(),
            y.trim_prefix("+").parse().unwrap(),
        )
    }

    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(
            |line| match *line.split_ascii_whitespace().collect_vec().as_slice() {
                [name, "is", "at", pos] => {
                    let (x, y) = parse_pos(pos);
                    (name, Location::Absolute(x, y))
                }

                [name, "is", pos, "from", base] => {
                    let (x, y) = parse_pos(pos);
                    (name, Location::Relative(base, x, y))
                }

                [name, "is", "between", a, "and", b] => (name, Location::Between(a, b)),

                _ => panic!("unexpected input {}", line),
            },
        )
        .collect()
}

fn resolve(name: &str, input: &Input<'_>) -> (i32, i32) {
    match input[name] {
        Location::Absolute(x, y) => (x, y),
        Location::Relative(base, dx, dy) => {
            let (x, y) = resolve(base, input);
            (x + dx, y + dy)
        }
        Location::Between(a, b) => {
            let (ax, ay) = resolve(a, input);
            let (bx, by) = resolve(b, input);
            ((ax + bx) / 2, (ay + by) / 2)
        }
    }
}

fn solve_pt1<'a>(input: &Input<'a>) -> (i32, i32) {
    resolve("SHOVEL", input)
}

fn main() {
    dbg!(solve_pt1(&parse_input(include_str!("input.txt"))));
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_solve_pt1() {
        assert_eq!(
            (10185, 13797),
            solve_pt1(&parse_input(include_str!("test.txt")))
        );
    }

    #[test]
    fn test_parse_input() {
        assert_eq!(
            HashMap::from([
                ("A", Location::Absolute(10606, 13707)),
                ("B", Location::Relative("A", 17, -161)),
                ("C", Location::Relative("D", -91, 60)),
                ("E", Location::Absolute(10379, 13888)),
                ("G", Location::Relative("H", 0, 0)),
                ("SHOVEL", Location::Between("F", "C")),
                ("F", Location::Absolute(9960, 13817)),
                ("D", Location::Between("E", "B")),
            ]),
            parse_input(include_str!("test.txt"))
        );
    }
}
