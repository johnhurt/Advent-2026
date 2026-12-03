use advent_of_code::Grid;
use itertools::Itertools;

advent_of_code::solution!(3);

fn trees(input: &str) -> (Grid<char>, Vec<(usize, usize)>) {
    let grid: Grid<char> = Grid::parse_lines(input);

    let trees = grid
        .data
        .iter()
        .enumerate()
        .filter_map(|(i, c)| (*c == '#').then(|| grid.to_col_row(i)))
        .collect_vec();
    (grid, trees)
}

pub fn part_one(input: &str) -> Option<usize> {
    let (grid, trees) = trees(input);

    Some(
        trees
            .iter()
            .cartesian_product(&trees)
            .filter(|((c_1, r_1), (c_2, r_2))| c_2 > c_1 && r_2 > r_1)
            .filter(|((c_1, r_1), (c_2, r_2))| c_2 - c_1 == r_2 - r_1)
            .map(|((c_1, r_1), (c_2, r_2))| {
                (grid.to_index(*c_1, *r_2), grid.to_index(*c_2, *r_1))
            })
            .filter(|(i_1, i_2)| {
                grid.at_index(*i_1) == Some(&'#')
                    && grid.at_index(*i_2) == Some(&'#')
            })
            .count(),
    )
}

pub fn part_two(input: &str) -> Option<usize> {
    let (grid, trees) = trees(input);

    Some(
        trees
            .iter()
            .cartesian_product(&trees)
            .filter(|((c_1, r_1), (c_2, r_2))| c_2 > c_1 && r_2 >= r_1)
            .map(|((c_1, r_1), (c_2, r_2))| {
                let d = ((c_2 - c_1) as i32, (r_2 - r_1) as i32);
                // Step clockwise from 2
                let p_3 = (*c_2 as i32 - d.1, *r_2 as i32 + d.0);
                // Step counterclickwise from 1
                let p_4 = (*c_1 as i32 - d.1, *r_1 as i32 + d.0);
                (p_3, p_4)
            })
            .filter_map(|((c_3, r_3), (c_4, r_4))| {
                grid.try_to_index(c_3, r_3).and_then(|i_3| {
                    grid.try_to_index(c_4, r_4).map(move |i_4| (i_3, i_4))
                })
            })
            .filter(|(i_1, i_2)| {
                grid.at_index(*i_1) == Some(&'#')
                    && grid.at_index(*i_2) == Some(&'#')
            })
            .count(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_2_1() {
        let input = "\
        .#.\n\
        #.#\n\
        .#.";

        assert_eq!(Some(1), part_two(input))
    }
}
