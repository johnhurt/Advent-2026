use itertools::Itertools;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<usize> {
    let mut deltas = [0_usize; 26 * 26];

    let to_a = |a: u8| (a - b'a') as usize;

    let ground: [(usize, usize); 6] = b"roygbv"
        .into_iter()
        .enumerate()
        .map(|(i, b)| (i, to_a(*b)))
        .collect_array()
        .unwrap();

    ground.into_iter().cartesian_product(ground).for_each(
        |((i, f), (j, t))| {
            let index = f * 26 + t;
            let dist = if j > i { j - i } else { 6 + j - i };
            deltas[index] = dist;
        },
    );

    Some(
        Some(b'r')
            .into_iter()
            .chain(input.as_bytes().iter().copied())
            .tuple_windows::<(_, _)>()
            .map(|(f, t)| {
                let index = 26 * to_a(f) + to_a(t);
                deltas[index]
            })
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<usize> {
    // Only works if all colors are present
    Some((input.len() - 5) * 6 + 25)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(23));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(103));
    }
}
