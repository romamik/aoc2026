/*
Waypoints go indefinitely like this: roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
Robot has a program like "roygbv", for each symbol it goes to the next matching waypoint
We need to calculate the distance traveled.
Robot starts at 'r'.

We can precalculate distance from each waypoint type to each waypoint type and use it to calculate total distance.

For part two we need to rearrange existing program so that the robot travels the longest distance possible.

For this, we need make the robot travel the longest distance possible each turn.
This means if we can specify the same waypoint do it, otherwise the previous one, etc.
We can count each waypint count in the program and then arrage them in this order:
all r's, all v'v, all b's etc.

This actually just means sorting them by waypoint index in "roygbv"
This is not the most effective way, but should do.

*/

use std::{cmp::Reverse, collections::HashMap};

fn build_distance_map(waypoints: &[u8]) -> HashMap<(u8, u8), usize> {
    let mut map = HashMap::new();
    for a in 0..waypoints.len() {
        let waypoint_a = waypoints[a];
        for distance in 1..=waypoints.len() {
            let b = (a + distance) % waypoints.len();
            let waypoint_b = waypoints[b];
            map.insert((waypoint_a, waypoint_b), distance);
        }
    }
    map
}

fn solve_pt1(distance_map: &HashMap<(u8, u8), usize>, program: &[u8]) -> usize {
    let mut distance = 0usize;
    let mut cur = b'r';
    for &next in program {
        distance += distance_map[&(cur, next)];
        cur = next;
    }
    distance
}

fn solve_pt2(distance_map: &HashMap<(u8, u8), usize>, waypoints: &[u8], program: &[u8]) -> usize {
    // roygbv
    // we want r to be most prioritized, then v, then b, etc.
    let indices = {
        let mut waypoints_rotated = waypoints.to_vec();
        waypoints_rotated.rotate_left(1);
        waypoints_rotated
            .iter()
            .copied()
            .enumerate()
            .map(|(index, waypoint)| (waypoint, index))
            .collect::<HashMap<_, _>>()
    };

    let mut program = program.to_vec();
    program.sort_by_key(|waypoint| Reverse(indices[waypoint]));
    solve_pt1(distance_map, &program)
}

fn main() {
    let waypoints = b"roygbv";
    let distance_map = build_distance_map(waypoints);

    assert_eq!(16, solve_pt1(&distance_map, b"obbvb"));
    assert_eq!(11, solve_pt1(&distance_map, b"roygbv"));
    assert_eq!(30, solve_pt1(&distance_map, b"vbgyor"));
    assert_eq!(35, solve_pt1(&distance_map, b"vvvvvv"));
    println!("{}", solve_pt1(&distance_map, include_bytes!("input.txt")));

    assert_eq!(33, solve_pt2(&distance_map, waypoints, b"vrvbvg"));
    assert_eq!(55, solve_pt2(&distance_map, waypoints, b"groovyyoyo"));
    assert_eq!(
        103,
        solve_pt2(&distance_map, waypoints, b"roygbvroygbvroygbv")
    );
    println!(
        "{}",
        solve_pt2(&distance_map, waypoints, include_bytes!("input.txt"))
    );
}
