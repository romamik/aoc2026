use std::collections::HashMap;

fn solve(input: &str) -> (i32, i32) {
    let mut freq: HashMap<_, usize> = HashMap::new();
    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        let val = line.parse::<i32>().unwrap();
        *freq.entry(val).or_default() += 1;
    }

    let mut pairs = freq.into_iter().collect::<Vec<_>>();
    pairs.sort_by_key(|&(val, count)| (count, val));

    (
        pairs.iter().rev().take(3).map(|(val, _)| val).product(),
        pairs.iter().take(3).map(|(val, _)| val).product(),
    )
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
