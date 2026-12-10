/*
in part 1 we need to find shortest repeating pattern in the string like this "??bg?v??"
where ? can be any symbol we want.
it means the string consists of repetitions of the same substring, possibly truncated at the end

In this example shortest pattern can be "xvbg" and repeated it can read as "xvbgxvbg"
Other examples:
rgbrgbrgbr - rgb - 3
?rv - vr - 2
o??v???y - oxyvx - 5
??bg?v?? - xvbg - 4
??b????? - b - 1
??? - x - 1

Bruteforce approach would be to just take all possible pattern lengths and check if we can represent the string as such repeating pattern

To make such check we just go over all characters in the string that have the same position in pattern and verify that all characters are the same or ?
One check is O(N) and max length of pattern is also N, so it is N^2. All the inputs are short, so it is fine.

For part 2 the task is the same, but input is longer, still short enough for N^2 to be good enough though.

*/

fn min_pat_len(s: &[u8]) -> usize {
    fn is_pat(pat_len: usize, s: &[u8]) -> bool {
        for pos_in_pat in 0..pat_len {
            let mut sym = b'?';
            for pos_in_s in (pos_in_pat..s.len()).step_by(pat_len) {
                let c = s[pos_in_s];
                if c == b'?' || sym == c {
                    //do nothing
                } else if sym == b'?' {
                    sym = c
                } else {
                    return false;
                }
            }
        }
        true
    }

    for pat_len in 1..s.len() {
        if is_pat(pat_len, s) {
            return pat_len;
        }
    }
    s.len()
}

fn solve_pt1(input: &str) -> usize {
    input
        .lines()
        .map(|s| s.trim().as_bytes())
        .filter(|s| !s.is_empty())
        .map(min_pat_len)
        .sum()
}

fn solve_pt2(input: &str) -> usize {
    min_pat_len(input.lines().collect::<String>().as_bytes())
}

fn main() {
    assert_eq!(3, min_pat_len(b"rgbrgbrgbr"));
    assert_eq!(2, min_pat_len(b"?rv"));
    assert_eq!(5, min_pat_len(b"o??v???y"));
    assert_eq!(4, min_pat_len(b"??bg?v??"));
    assert_eq!(1, min_pat_len(b"??b?????"));
    assert_eq!(1, min_pat_len(b"???"));
    assert_eq!(16, solve_pt1(include_str!("test.txt")));
    dbg!(solve_pt1(include_str!("input.txt")));

    assert_eq!(16, solve_pt2(include_str!("test_pt2.txt")));
    dbg!(solve_pt2(include_str!("input.txt")));
}
