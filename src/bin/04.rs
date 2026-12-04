use std::collections::{HashMap, HashSet};

use itertools::Itertools;

advent_of_code::solution!(4);

fn check_repeat_at(len: usize, pattern: &[u8]) -> bool {
    let max_mult = (pattern.len() - 1) / len;
    let mut c_opt = None; // None until we find a non-'?'
    (0..=max_mult)
        .map(|i| pattern[i * len])
        .all(|cp| match (c_opt, cp) {
            (Some(_), b'?') => true,
            (Some(c), _) => c == cp,
            (None, b'?') => true,
            (None, _) => {
                c_opt = Some(cp);
                true
            }
        })
}

fn check_repeat_len(
    match_len: usize,
    pattern: &[u8],
    cache: &mut HashMap<usize, Vec<usize>>,
) -> bool {
    let max_check = (pattern.len() - match_len as usize).min(match_len);

    (0..max_check).all(|i| {
        if cache
            .get(&i)
            .iter()
            .flat_map(|v| v.iter())
            .any(|old_len| match_len % old_len == 0)
        {
            return true;
        }

        let result = check_repeat_at(match_len, &pattern[i..]);

        if result {
            cache
                .entry(i)
                .and_modify(|v| v.push(match_len))
                .or_insert(vec![match_len]);
        }

        result
    })
}

fn one_line(pattern: &[u8]) -> u32 {
    let letters = pattern
        .iter()
        .cloned()
        .filter(|c| *c != b'?')
        .collect::<HashSet<_>>();

    if letters.len() < 2 {
        return 1;
    }

    let mut cache = HashMap::new();

    for p in letters.len()..pattern.len() {
        if check_repeat_len(p, pattern, &mut cache) {
            return p as u32;
        }
    }

    return pattern.len() as u32;
}

pub fn part_one(input: &str) -> Option<u32> {
    Some(
        input
            .lines()
            .map(|l| l.trim_matches('?').as_bytes())
            .map(|line| dbg!(one_line(line)))
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u32> {
    Some(one_line(
        input.lines().join("").trim_matches('?').as_bytes(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pr_1() {
        assert_eq!(one_line(b"o??v???y"), 5);
    }

    #[test]
    fn test_pr_2() {
        assert_eq!(one_line(b"?r??v?r"), 4);
    }

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
