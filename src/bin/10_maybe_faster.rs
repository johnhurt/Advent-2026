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

fn compute_shortest_paths(grid: &Grid, ends: &[usize]) -> Grid<usize> {
    let mut result = grid.map(|_| 0);

    for end in ends.iter().copied() {
        let mut queue = VecDeque::from_iter([(end, 0)]);
        let mut seen = HashSet::new();

        while let Some((curr, dist)) = queue.pop_front() {
            result.data[curr] = dist;

            queue.extend(
                Compass::iter()
                    .filter_map(|d| grid.step_from_index(curr, d))
                    .filter(|n| grid.data[*n] != b'#')
                    .filter_map(|n| seen.insert(n).then_some((n, dist + 1))),
            );
        }
    }

    result
}

fn heur_dist(min_dist_grid: &Grid<usize>, curr: usize, from: &[usize]) -> i64 {
    -((curr
        + min_distances(&min_dist_grid, &from).iter().sum::<usize>()
            / from.len()) as i64)
}

fn min_distances(grid: &Grid<usize>, p: &[usize]) -> Vec<usize> {
    p.iter().copied().map(|p_i| grid.data[p_i]).collect_vec()
}

fn eval_multi(
    grid: &Grid,
    min_dist_grid: &Grid<usize>,
    start: Vec<usize>,
    end: Vec<usize>,
) -> usize {
    let mut seen = HashSet::new();
    let h = heur_dist(min_dist_grid, 0, &start);
    let mut queue = PriorityQueue::new();
    //let mut queue = VecDeque::new();
    queue.push(
        (
            start.clone(),
            min_distances(&min_dist_grid, &start),
            0_usize,
        ),
        h,
    );

    while let Some(((curr, min_dist, mut dist), _)) = queue.pop() {
        if curr == end {
            return dist;
        }

        dist += 1;

        queue.extend(
            Compass::iter()
                .map(|dir| {
                    let new_p = curr
                        .iter()
                        .copied()
                        .map(|c_i| {
                            grid.step_from_index(c_i, dir)
                                .filter(|n| grid.data[*n] != b'#')
                                .unwrap_or(c_i)
                        })
                        .collect_vec();
                    let new_min_dist = min_distances(&min_dist_grid, &new_p);
                    (new_p, new_min_dist)
                })
                .filter(|(_, d)| {
                    d.iter()
                        .copied()
                        .zip(min_dist.iter().copied())
                        .any(|(new, old)| old >= new)
                })
                .filter_map(|(n, min_d)| {
                    let heur = heur_dist(&min_dist_grid, dist, &end);
                    seen.insert(n.clone()).then_some(((n, min_d, dist), heur))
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
            .map(|(g, (s, f))| {
                let min_dist_grid = compute_shortest_paths(&g, &f);
                eval_multi(&g, &min_dist_grid, s, f)
            })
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
