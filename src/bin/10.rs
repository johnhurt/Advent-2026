use std::collections::{HashSet, VecDeque};

use advent_of_code::{Compass, Grid};
use itertools::Itertools;
use priority_queue::PriorityQueue;
use strum::IntoEnumIterator;

advent_of_code::solution!(10);

fn parse(input: &str) -> Vec<Grid> {
    input
        .split("\n\n")
        .map(|s| Grid::parse_lines(s))
        .collect_vec()
}

fn eval_single(grid: &Grid, start: usize) -> (usize, usize) {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from_iter([(start, 0)]);

    while let Some((curr, dist)) = queue.pop_front() {
        if grid.data[curr] == b'S' {
            return (dist, curr);
        }

        queue.extend(
            Compass::iter()
                .filter_map(|d| grid.step_from_index(curr, d))
                .filter(|n| grid.data[*n] != b'#')
                .filter_map(|n| seen.insert(n).then_some((n, dist + 1))),
        );
    }

    unreachable!()
}

fn eval_all_single(
    grid: &Grid,
) -> impl Iterator<Item = (usize, (usize, usize))> + '_ {
    grid.data
        .iter()
        .enumerate()
        .filter_map(|(i, c)| (*c == b'@').then_some(i))
        .map(move |i| (i, eval_single(&grid, i)))
}

pub fn part_one(input: &str) -> Option<usize> {
    Some(
        parse(input)
            .into_iter()
            .map(|g| eval_all_single(&g).map(|(_, (d, _))| d).sum::<usize>())
            .product(),
    )
}

fn heur_dist(grid: &Grid, curr: usize, from: &[usize], to: &[usize]) -> i64 {
    -((curr * from.len()
        + from
            .into_iter()
            .zip(to)
            .map(|(f, t)| (grid.to_col_row(*f), grid.to_col_row(*t)))
            .map(|((c1, r1), (c2, r2))| c1.abs_diff(c2) + r1.abs_diff(r2))
            .sum::<usize>()) as i64)
}

fn eval_multi(grid: &Grid, start: Vec<usize>, end: Vec<usize>) -> usize {
    let mut seen = HashSet::new();
    let h = heur_dist(&grid, 0, &start, &end);
    let mut queue = PriorityQueue::new();
    queue.push((start, 0_usize), h);

    while let Some(((curr, mut dist), _)) = queue.pop() {
        if curr == end {
            return dist;
        }

        dist += 1;

        queue.extend(
            Compass::iter()
                .map(|d| {
                    curr.iter()
                        .copied()
                        .map(|c_i| {
                            grid.step_from_index(c_i, d)
                                .filter(|n| grid.data[*n] != b'#')
                                .unwrap_or(c_i)
                        })
                        .collect_vec()
                })
                .filter_map(|n| {
                    let heur = heur_dist(&grid, dist, &n, &end);
                    seen.insert(n.clone()).then_some(((n, dist), heur))
                }),
        );
    }

    unreachable!()
}

pub fn part_two(input: &str) -> Option<usize> {
    let grids = parse(input);

    let start_finishes: Vec<(Vec<usize>, Vec<usize>)> = grids
        .iter()
        .map(|g| eval_all_single(&g).map(|(s, (_, e))| (s, e)).unzip())
        .collect_vec();

    Some(
        grids
            .into_iter()
            .zip(start_finishes)
            .map(|(g, (s, f))| eval_multi(&g, s, f))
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
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21 * 16 * 34));
    }
}
