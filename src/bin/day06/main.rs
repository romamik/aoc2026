/*
In this problem, we have a undirectional graph that is said to represent a square grid.
We have lights and for each one we know what other lights it is connected to.


In part 1, we have to untangle the grid, and find the central light.

In such a grid, corners have two connections, elements on the edge have three and all other have four.

*/

use std::collections::{HashMap, HashSet};

use itertools::Itertools;

#[derive(Default, PartialEq, Debug)]
struct Graph {
    empty: HashSet<i32>,
    connections: HashMap<i32, HashSet<i32>>,
}

impl Graph {
    fn add(&mut self, a: i32, b: i32) {
        self.connections.entry(a).or_default().insert(b);
        self.connections.entry(b).or_default().insert(a);
    }

    fn iter(&self) -> impl Iterator<Item = i32> {
        self.connections.keys().copied()
    }

    fn get(&self, a: i32) -> &HashSet<i32> {
        self.connections.get(&a).unwrap_or(&self.empty)
    }

    fn count(&self, a: i32) -> usize {
        self.connections
            .get(&a)
            .map(|conn| conn.len())
            .unwrap_or_default()
    }
}

fn parse_input(input: &str) -> Graph {
    let mut graph = Graph::default();

    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        let (a, conn) = line.split_once("-").unwrap();
        for b in conn.split(",") {
            graph.add(a.parse().unwrap(), b.parse().unwrap());
        }
    }

    graph
}

fn solve_pt1(graph: &Graph) -> i32 {
    /*
       4--9--2
       |  |  |
       1--6--5
       |  |  |
       3--8--7

       corner has two connections
       edge has three
       internal has four
    */

    // find corner - node with three connections
    let corner = graph.iter().find(|&a| graph.count(a) == 2).unwrap();

    // find first connection that has 3 connection and assume it is horizontal
    let horizontal = graph
        .get(corner)
        .iter()
        .copied()
        .find(|&a| graph.count(a) < 4)
        .unwrap();

    let mut visited = HashSet::from([corner, horizontal]);

    // fill in first horizontal line
    let first_line = {
        let mut line = vec![corner, horizontal];
        let mut last = horizontal;
        // while not added another corner
        while graph.count(last) != 2 {
            // find connected to last and on edge or in corner that is not one before last
            let next = graph
                .get(last)
                .iter()
                .copied()
                .find(|&a| !visited.contains(&a) && graph.count(a) < 4)
                .unwrap();
            line.push(next);
            visited.insert(next);
            last = next;
        }
        line
    };

    // fill in other lines
    let mut lines = vec![first_line];
    while visited.len() < graph.connections.len() {
        // go throw prev_line left to right and find non-visited connection it should be the only one
        lines.push(
            lines
                .last()
                .unwrap()
                .iter()
                .copied()
                .map(|prev| {
                    let next = graph
                        .get(prev)
                        .iter()
                        .copied()
                        .filter(|a| !visited.contains(a))
                        .exactly_one()
                        .unwrap();
                    visited.insert(next);
                    next
                })
                .collect_vec(),
        );
    }

    // find center
    assert_eq!(1, lines.len() % 2);
    let y = lines.len() / 2;
    assert_eq!(1, lines[y].len() % 2);
    let x = lines[y].len() / 2;

    lines[y][x]
}

fn main() {
    dbg!(solve_pt1(&parse_input(include_str!("input.txt"))));
}

#[cfg(test)]
mod test {
    use crate::{Graph, parse_input, solve_pt1};

    #[test]
    fn test_solve_pt1() {
        assert_eq!(6, solve_pt1(&parse_input(include_str!("test.txt"))));
    }

    #[test]
    fn test_parse_input() {
        /*
           4--9--2
           |  |  |
           1--6--5
           |  |  |
           3--8--7
        */
        assert_eq!(
            parse_input(include_str!("test.txt")),
            Graph {
                empty: Default::default(),
                connections: [
                    (4, [9, 1].into()),
                    (9, [4, 2, 6].into()),
                    (2, [9, 5].into()),
                    (1, [4, 6, 3].into()),
                    (6, [9, 5, 8, 1].into()),
                    (5, [2, 6, 7].into()),
                    (3, [1, 8].into()),
                    (8, [3, 6, 7].into()),
                    (7, [8, 5].into())
                ]
                .into()
            }
        )
    }
}
