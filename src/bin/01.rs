use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u32> {
    Some(
        input
            .split("\n")
            .filter_map(|i| i.parse::<u32>().ok())
            .fold(HashMap::new(), |mut acc, i| {
                acc.entry(i).and_modify(|c| *c += 1).or_insert(1_u32);
                acc
            })
            .into_iter()
            .sorted_by(|a, b| b.1.cmp(&a.1))
            .take(3)
            .map(|(k, _)| k)
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u32> {
    Some(
        input
            .split("\n")
            .filter_map(|i| i.parse::<u32>().ok())
            .fold(HashMap::new(), |mut acc, i| {
                acc.entry(i).and_modify(|c| *c += 1).or_insert(1_u32);
                acc
            })
            .into_iter()
            .sorted_by(|a, b| a.1.cmp(&b.1))
            .take(3)
            .map(|(k, _)| k)
            .product(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
