/*
We get description of the shovel location in the form like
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

In part 2 we need to find coordinates of X
The problem is that some of the needed coordinates are not in the left part of the definitions.
Also, I noted that some of the locations are specified multiple times, so we cannot just use a hashmap for input.

The right approach here would be this:
known_coordinates = list of all directly specified coordinates
queue = known_coordinates
while queue not empty
    take coordinate from the queue
    go to all equations in which it is mentioned and replace the mention with the value
    if the equation now has only one coordinate name mentioned
        we can find its value so we add to known_coordinates and to the queue
Now we have the list of all coordinates we can find

I've implemented algorithm above but still not found X, in the known updated equations I've found for example this

In the output I see many times things like

WS is at (HPSR+(-137,24))

WS is at (QVD+(-137,24))



After some thinking I think these should not help. Yes we know that HPSR==QVD from it, but we clearly do not know both. If we find one of these the algorithm will find the other instantly by filling WS and then the other. I am not sure still. It can be something more complex.



Also there things like

WSBPJQ is at between (FKRD and CWJ)

WSBPJQ is at between (FKRD and (12638,15045))



From which we can know CWJ.



I think I need to implement symbolic calculations and solve for X. It should help.



In the example above we do not need to know WSBPJQ or FKRD to find CWJ.


We have these equations

WSBPJQ = (FKRD + CWJ) / 2
WSBPJQ = (FKRD + (12638,15045)) / 2

We can rewrite them as

2*WSBPJQ = (FKRD + CWJ)
2*WSBPJQ = (FKRD + (12638,15045))

And then

CWJ = 2*WSBPJQ - FKRD
2*WSBPJQ = (FKRD + (12638,15045))

And then

CWJ = 2*WSBPJQ - FKRD
WSBPJQ = (FKRD + (12638,15045)) /2

Then we substitute WSBPJQ

CWJ = 2*(FKRD + (12638,15045))/2 - FKRD

And removed 0ed members

CWJ = 12638,15045

It seems that I can do it. I will need to write power of two for each part though...

I am not doing it now yet, but it is the possible path.
*/
use std::{
    collections::{HashMap, HashSet},
    fmt::Debug,
    ops::Add,
};

use itertools::Itertools;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Location<'a> {
    Absolute(i32, i32),
    Relative(&'a str, i32, i32),
    Between(&'a str, &'a str),
}

fn parse_input<'a>(input: &'a str) -> impl Iterator<Item = (&'a str, Location<'a>)> {
    fn parse_pos(s: &str) -> (i32, i32) {
        let (x, y) = s.split_once(",").unwrap();
        (
            x.trim_prefix("+").parse().unwrap(),
            y.trim_prefix("+").parse().unwrap(),
        )
    }

    input
        .lines()
        .map(|line| line.trim())
        .filter(|&line| !line.is_empty())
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

                _ => panic!("unexpected input {:?}", line),
            },
        )
}

fn resolve(name: &str, locations: &HashMap<&str, Location>) -> (i32, i32) {
    match locations[name] {
        Location::Absolute(x, y) => (x, y),
        Location::Relative(base, dx, dy) => {
            let (x, y) = resolve(base, locations);
            (x + dx, y + dy)
        }
        Location::Between(a, b) => {
            let (ax, ay) = resolve(a, locations);
            let (bx, by) = resolve(b, locations);
            ((ax + bx) / 2, (ay + by) / 2)
        }
    }
}

fn solve_pt1(name: &str, input: &str) -> (i32, i32) {
    let locations = parse_input(input).collect::<HashMap<_, _>>();
    resolve(name, &locations)
}

#[derive(Clone, PartialEq)]
enum Expr<'a> {
    Const(i32, i32),
    Name(&'a str),
    Equals(Box<Expr<'a>>, Box<Expr<'a>>),
    Add(Box<Expr<'a>>, Box<Expr<'a>>),
    Between(Box<Expr<'a>>, Box<Expr<'a>>),
}

impl<'a> Debug for Expr<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Const(x, y) => write!(f, "({x},{y})"),
            Self::Name(name) => write!(f, "{name}"),
            Self::Equals(lhs, rhs) => write!(f, "{lhs:?} is at {rhs:?}"),
            Self::Add(lhs, rhs) => write!(f, "({lhs:?}+{rhs:?})"),
            Self::Between(lhs, rhs) => write!(f, "between ({lhs:?} and {rhs:?})"),
        }
    }
}

impl<'a> From<&'a str> for Expr<'a> {
    fn from(value: &'a str) -> Self {
        Self::Name(value)
    }
}

impl From<(i32, i32)> for Expr<'_> {
    fn from((x, y): (i32, i32)) -> Self {
        Self::Const(x, y)
    }
}

impl Add for Expr<'_> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::Add(self.into(), rhs.into())
    }
}

impl<'a> From<Location<'a>> for Expr<'a> {
    fn from(loc: Location<'a>) -> Self {
        match loc {
            Location::Absolute(x, y) => (x, y).into(),
            Location::Relative(name, x, y) => Self::from(name) + Self::from((x, y)),
            Location::Between(a, b) => Self::between(a.into(), b.into()),
        }
    }
}

impl<'a> Expr<'a> {
    fn from_input_pair(name: &'a str, loc: Location<'a>) -> Self {
        Self::Equals(Box::new(name.into()), Box::new(loc.into()))
    }

    fn between(self, rhs: Self) -> Self {
        Self::Between(self.into(), rhs.into())
    }

    fn list_names(&self, out: &mut Vec<&'a str>) {
        match self {
            Self::Const(_, _) => {}
            Self::Name(name) => {
                out.push(name);
            }
            Self::Equals(lhs, rhs) | Self::Add(lhs, rhs) | Self::Between(lhs, rhs) => {
                lhs.list_names(out);
                rhs.list_names(out);
            }
        }
    }

    fn get_names(&self) -> Vec<&'a str> {
        let mut out = vec![];
        self.list_names(&mut out);
        out
    }

    fn replace_name_with_value(&mut self, name: &'a str, x: i32, y: i32) {
        match self {
            Self::Name(n) if name == *n => *self = Self::Const(x, y),
            Self::Equals(lhs, rhs) | Self::Add(lhs, rhs) | Self::Between(lhs, rhs) => {
                lhs.replace_name_with_value(name, x, y);
                rhs.replace_name_with_value(name, x, y);
            }
            Self::Const(_, _) | Self::Name(_) => {}
        }
    }

    fn get_name(&self) -> Option<&'a str> {
        if let &Self::Name(name) = self {
            name.into()
        } else {
            None
        }
    }

    fn get_value(&self) -> Option<(i32, i32)> {
        match self {
            &Self::Const(x, y) => (x, y).into(),
            Self::Name(_) => None,
            Self::Add(a, b) => {
                if let (Some((ax, ay)), Some((bx, by))) = (a.get_value(), b.get_value()) {
                    (ax + bx, ay + by).into()
                } else {
                    None
                }
            }
            Self::Between(a, b) => {
                if let (Some((ax, ay)), Some((bx, by))) = (a.get_value(), b.get_value()) {
                    ((ax + bx) / 2, (ay + by) / 2).into()
                } else {
                    None
                }
            }
            Self::Equals(_, _) => None,
        }
    }

    fn find_known(&self) -> Option<(&'a str, i32, i32)> {
        // we only support simple cases that are possible in the input
        let Self::Equals(lhs, rhs) = self else {
            return None;
        };

        match (lhs, rhs) {
            (lhs, rhs)
                if let Some(name) = lhs.get_name()
                    && let Some((x, y)) = rhs.get_value() =>
            {
                (name, x, y).into()
            }
            (lhs, rhs) if let Some((lhs_x, lhs_y)) = lhs.get_value() => match (**rhs).clone() {
                Self::Add(a, b)
                    if let Some(name) = a.get_name()
                        && let Some((x, y)) = b.get_value() =>
                {
                    // lhs = name + (x,y)
                    (name, lhs_x - x, lhs_y - y).into()
                }
                Self::Add(a, b)
                    if let Some((x, y)) = a.get_value()
                        && let Some(name) = b.get_name() =>
                {
                    // lhs = (x,y) + name
                    (name, lhs_x - x, lhs_y - y).into()
                }
                Self::Between(a, b)
                    if let Some(name) = a.get_name()
                        && let Some((x, y)) = b.get_value() =>
                {
                    // lhs = (name + (x,y)) / 2
                    (name, 2 * lhs_x - x, 2 * lhs_y - y).into()
                }
                Self::Between(a, b)
                    if let Some((x, y)) = a.get_value()
                        && let Some(name) = b.get_name() =>
                {
                    // lhs = (name + (x,y)) / 2
                    (name, 2 * lhs_x - x, 2 * lhs_y - y).into()
                }
                _ => None,
            },
            _ => None,
        }
    }
}

fn solve_pt2(name: &str, input: &str) -> (i32, i32) {
    let mut known = HashMap::<&str, (i32, i32)>::new();
    let mut equations = Vec::<Expr>::new();
    // name => [index of equation it is mentioned in]
    let mut mentions = HashMap::<&str, HashSet<usize>>::new();
    // not actually a queue, a stack, but it does not matter
    let mut queue = Vec::<&str>::new();

    for (name, loc) in parse_input(input) {
        if let Location::Absolute(x, y) = loc {
            let prev = known.insert(name, (x, y));
            assert!(prev.is_none(), "duplicate {name} {prev:?}");
            queue.push(name);
        } else {
            let index = equations.len();
            equations.push(Expr::from_input_pair(name, loc));
            for name in equations[index].get_names() {
                mentions.entry(name).or_default().insert(index);
            }
        }
    }

    while let Some(name) = queue.pop() {
        let (x, y) = known[name];
        for index in mentions.get(name).iter().flat_map(|s| s.iter().copied()) {
            let expr = &mut equations[index];
            expr.replace_name_with_value(name, x, y);
            if let Some((name, x, y)) = expr.find_known() {
                println!("found {name}={x},{y}");
                let prev = known.insert(name, (x, y));
                assert!(
                    prev.is_none() || prev == Some((x, y)),
                    "{name} - prev: {prev:?}, new ({x}, {y}"
                );
                queue.push(name);
            }
        }
    }

    for eq in &equations {
        println!("{eq:?}");
    }

    *known.get(name).unwrap()
}

fn main() {
    dbg!(solve_pt1("SHOVEL", include_str!("input.txt")));
    dbg!(solve_pt2("X", include_str!("input.txt")));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_solve_pt2_same_input() {
        assert_eq!(
            (10185, 13797),
            solve_pt2("SHOVEL", include_str!("test.txt"))
        );
    }

    #[test]
    fn test_solve_pt2_between() {
        let input = "
            A is at 0,0
            C is at 1,1
            C is between A and B
        ";
        assert_eq!((2, 2), solve_pt2("B", input));
    }

    #[test]
    fn test_solve_pt2_add() {
        let input = "
            A is at 3,1
            A is -1,+2 from B
        ";
        assert_eq!((4, -1), solve_pt2("B", input));
    }

    #[test]
    fn test_solve_pt1() {
        assert_eq!(
            (10185, 13797),
            solve_pt1("SHOVEL", include_str!("test.txt"))
        );
    }

    #[test]
    fn test_parse_input() {
        assert_eq!(
            vec![
                ("A", Location::Absolute(10606, 13707)),
                ("B", Location::Relative("A", 17, -161)),
                ("C", Location::Relative("D", -91, 60)),
                ("E", Location::Absolute(10379, 13888)),
                ("G", Location::Relative("H", 0, 0)),
                ("SHOVEL", Location::Between("F", "C")),
                ("F", Location::Absolute(9960, 13817)),
                ("D", Location::Between("E", "B")),
            ],
            parse_input(include_str!("test.txt")).collect_vec()
        );
    }
}
