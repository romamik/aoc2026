/*
Our input is a set of buttons that modify a number, they can be of form:
[A] -> append A to a string representation
[*A] -> multiply by A
[/A] -> divide by A
[A->B] -> replace A with B in string representation
[oct] -> replace number with digits of its octal representation
[bksp] -> delete one character from string representation

A and B are digits
*/

use std::{collections::HashSet, str::FromStr};

#[derive(Debug, PartialEq, Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace { from: u8, to: u8 },
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.as_bytes();
        if s.is_empty() || s[0] != b'[' || s[s.len() - 1] != b']' {
            return Err(());
        }
        match &s[1..s.len() - 1] {
            &[digit] if digit.is_ascii_digit() => Ok(Self::Append(digit - b'0')),
            &[b'*', digit] if digit.is_ascii_digit() => Ok(Self::Multiply(digit - b'0')),
            &[b'/', digit] if digit.is_ascii_digit() => Ok(Self::Divide(digit - b'0')),
            &[a, b'-', b'>', b] if a.is_ascii_digit() && b.is_ascii_digit() => Ok(Self::Replace {
                from: a - b'0',
                to: b - b'0',
            }),
            b"oct" => Ok(Self::Oct),
            b"bksp" => Ok(Self::Bksp),
            _ => Err(()),
        }
    }
}

fn parse_input(input: &str) -> Result<Vec<Button>, ()> {
    input
        .split_ascii_whitespace()
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect()
}

fn replace(num: i32, from: u8, to: u8) -> i32 {
    let mut num = num;

    // rewrite num to result, in reversed order with replaced digits
    let mut rev_result = 0;
    let mut digits = 0;
    while num > 0 || digits == 0 {
        let mut digit = num % 10;
        num /= 10;
        if digit == from as i32 {
            digit = to as i32;
        }
        rev_result = rev_result * 10 + digit;
        digits += 1;
    }

    // reverse result
    let mut result = 0;
    for _ in 0..digits {
        result = result * 10 + rev_result % 10;
        rev_result /= 10;
    }

    result
}

fn oct(num: i32) -> i32 {
    let mut num = num;
    let mut rev_result = 0;
    let mut digits = 0;
    while num > 0 {
        rev_result = rev_result * 10 + num % 8;
        num /= 8;
        digits += 1;
    }

    let mut result = 0;
    for _ in 0..digits {
        result = result * 10 + rev_result % 10;
        rev_result /= 10;
    }

    result
}

fn press_button(num: i32, button: Button) -> i32 {
    match button {
        Button::Append(a) => num * 10 + (a as i32),
        Button::Multiply(a) => num * (a as i32),
        Button::Divide(a) => num / (a as i32),
        Button::Replace { from, to } => replace(num, from, to),
        Button::Oct => oct(num),
        Button::Bksp => num / 10,
    }
}

/*
In part 1 we need to find all the numbers reachable from 0 with at most 3 button presses
Just DFS.
 */
fn solve_pt1(input: &[Button]) -> i32 {
    let max_presses = 3;
    let mut visited = HashSet::from([(0, 0)]);
    let mut nums = HashSet::new();
    // (number, presses left)
    let mut queue = vec![(0, 0)];
    while let Some((num, presses)) = queue.pop() {
        let next_presses = presses + 1;
        for button in input {
            let next_num = press_button(num, *button);
            nums.insert(next_num);
            if visited.insert((next_num, next_presses)) && next_presses < max_presses {
                queue.push((next_num, next_presses));
            }
        }
    }
    nums.into_iter().sum()
}

/*
Part 2 is very similar to part 1 but there is not limit for button presses,
and the number cannot be longer than 4 digits
*/
fn solve_pt2(input: &[Button]) -> i32 {
    let mut visited = HashSet::from([0]);
    let mut queue = vec![0];
    while let Some(num) = queue.pop() {
        for button in input {
            let next_num = press_button(num, *button);
            if next_num > 9999 {
                continue;
            }
            if visited.insert(next_num) {
                queue.push(next_num);
            }
        }
    }
    visited.into_iter().sum()
}

fn main() {
    dbg!(solve_pt1(&parse_input(include_str!("input.txt")).unwrap()));
    dbg!(solve_pt2(&parse_input(include_str!("input.txt")).unwrap()));
}

#[cfg(test)]
mod test {
    use super::*;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_solve_pt2() {
        assert_eq!(35332647, solve_pt2(&parse_input(TEST_INPUT).unwrap()));
    }

    #[test]
    fn test_solve_pt1() {
        assert_eq!(4268, solve_pt1(&parse_input(TEST_INPUT).unwrap()));
    }

    #[test]
    fn test_parse_input() {
        assert_eq!(
            Ok(vec![
                Button::Append(9,),
                Button::Multiply(9,),
                Button::Divide(2,),
                Button::Replace { from: 1, to: 9 },
                Button::Oct,
                Button::Bksp,
            ]),
            parse_input(TEST_INPUT)
        );
    }

    #[test]
    fn test_press_button() {
        assert_eq!(5, press_button(0, Button::Append(5)));
        assert_eq!(53, press_button(5, Button::Append(3)));
        assert_eq!(530, press_button(53, Button::Append(0)));
        assert_eq!(0, press_button(53, Button::Multiply(0)));
        assert_eq!(106, press_button(53, Button::Multiply(2)));
        assert_eq!(5, press_button(11, Button::Divide(2)));
        assert_eq!(8082, press_button(1012, Button::Replace { from: 1, to: 8 }));
        assert_eq!(8, press_button(0, Button::Replace { from: 0, to: 8 }));
        assert_eq!(
            808200,
            press_button(101200, Button::Replace { from: 1, to: 8 })
        );
        assert_eq!(200, press_button(211, Button::Replace { from: 1, to: 0 }));
        assert_eq!(173, press_button(123, Button::Oct));
        assert_eq!(255, press_button(173, Button::Oct));
        assert_eq!(17, press_button(173, Button::Bksp));
        assert_eq!(1, press_button(17, Button::Bksp));
        assert_eq!(0, press_button(1, Button::Bksp));
        assert_eq!(0, press_button(0, Button::Bksp));
    }
}
