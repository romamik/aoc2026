/*
In this problem, we have a undirectional graph that is said to represent a square grid.
We have lights and for each one we know what other lights it is connected to.


In part 1, we have to untangle the grid, and find the central light.

In such a grid, corners have two connections, elements on the edge have three and all other have four.

In part 2, we need to orient the untangled grid in the world and we have exact coordinates of three nodes.
- The light with ID 1 goes at coordinates 47,30.
- The light with ID 2 goes at coordinates 29,59.
- The light with ID 3 goes at coordinates 56,35.

We need to find world coordingates of light with id 2026

We will use there grid coordingates and world coordinates above and use them to transform grid->world.

*/

use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use nalgebra::*;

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

fn untangle_grid(graph: &Graph) -> Vec<Vec<i32>> {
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

    lines
}

fn solve_pt1(graph: &Graph) -> i32 {
    let lines = untangle_grid(graph);

    // find center
    assert_eq!(1, lines.len() % 2);
    let y = lines.len() / 2;
    assert_eq!(1, lines[y].len() % 2);
    let x = lines[y].len() / 2;

    lines[y][x]
}

fn solve_pt2(graph: &Graph, id: i32, known_coordinates: [(i32, i32); 3]) -> (i32, i32) {
    let lines = untangle_grid(graph);

    // world coordinates
    let [(x0_w, y0_w), (x1_w, y1_w), (x2_w, y2_w)] = known_coordinates;

    // grid coordinates
    let (x0, y0, x1, y1, x2, y2, rx, ry) = {
        let (mut x0, mut y0) = (0, 0);
        let (mut x1, mut y1) = (0, 0);
        let (mut x2, mut y2) = (0, 0);
        let (mut rx, mut ry) = (0, 0);
        for (y, line) in lines.iter().enumerate() {
            for (x, &cur) in line.iter().enumerate() {
                let (x, y) = (x as i32, y as i32);
                if cur == 1 {
                    (x0, y0) = (x, y)
                }
                if cur == 2 {
                    (x1, y1) = (x, y)
                }
                if cur == 3 {
                    (x2, y2) = (x, y)
                }
                if cur == id {
                    (rx, ry) = (x, y)
                }
            }
        }
        (x0, y0, x1, y1, x2, y2, rx, ry)
    };

    /*
    here we have points p0, p1, p2 for which we know coordinates in grid and in world
    and point p for we know coordinates in grid and want to find them in the world

    for this we use p0->p1 and p0->p2 as basis vector for intermediate coordinate space

    matrix
    (x1-x0, x2-x0, x0)
    (y1-x0, y2-y0, y0)
    (    0,     0, 1)
    will translate from this intermediate space into respective space we need
    inverse matrix will translate back

    I'll use nalgebra crate as I do not remember how to inverse the matrix :-(
     */

    let into_grid = Matrix3::new(
        (x1 - x0) as f64,
        (x2 - x0) as f64,
        x0 as f64,
        (y1 - y0) as f64,
        (y2 - y0) as f64,
        y0 as f64,
        0.0,
        0.0,
        1.0,
    );
    let from_grid = into_grid.try_inverse().unwrap();

    let into_world = Matrix3::new(
        (x1_w - x0_w) as f64,
        (x2_w - x0_w) as f64,
        x0_w as f64,
        (y1_w - y0_w) as f64,
        (y2_w - y0_w) as f64,
        y0_w as f64,
        0.0,
        0.0,
        1.0,
    );

    let p = Vector3::new(rx as f64, ry as f64, 1.0);
    let p_w = into_world * from_grid * p;

    (p_w.x as i32, p_w.y as i32)
}

fn main() {
    dbg!(solve_pt1(&parse_input(include_str!("input.txt"))));
    dbg!(solve_pt2(
        &parse_input(include_str!("input.txt")),
        2026,
        [(47, 30), (29, 59), (56, 35)]
    ));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_solve_pt2() {
        assert_eq!(
            (12, 22),
            solve_pt2(
                &parse_input(include_str!("test.txt")),
                7,
                [(11, 20), (10, 22), (12, 20)]
            )
        );
    }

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
