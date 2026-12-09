use std::collections::HashMap;

fn find_3_most_and_least_common(list: &[i32]) -> [Vec<i32>; 2] {
    let mut freq: HashMap<_, usize> = HashMap::new();
    for &val in list {
        *freq.entry(val).or_default() += 1;
    }
    let mut pairs = freq.iter().collect::<Vec<_>>();
    pairs.sort_by_key(|&(_, &count)| count);

    [
        pairs.iter().rev().take(3).map(|&(&val, _)| val).collect(),
        pairs.iter().take(3).map(|&(&val, _)| val).collect(),
    ]
}

fn solve(input: &str) -> (i32, i32) {
    let list = input
        .split("\n")
        .filter(|s| !s.is_empty())
        .map(|line| line.trim().parse::<i32>().expect("parse failed"))
        .collect::<Vec<_>>();
    let [most, least] = find_3_most_and_least_common(&list);
    (most.into_iter().product(), least.into_iter().product())
}

fn main() {
    println!("{:?}", solve(include_str!("input.txt")));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test() {
        assert_eq!((186276, 193050), solve(include_str!("test.txt")));
    }
}
