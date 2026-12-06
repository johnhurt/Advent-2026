advent_of_code::solution!(6);

use advent_of_code::{ws, Compass, Grid};
use itertools::Itertools;
use nom::{
    bytes::complete::tag, character::complete::usize, combinator::iterator,
    multi::separated_list1, sequence::preceded, IResult, Parser,
};
use std::collections::{HashMap, VecDeque};

fn parse_line(line: &str) -> IResult<&str, (usize, Vec<usize>)> {
    ws((usize, preceded(tag("-"), separated_list1(tag(","), usize))))
        .parse(line)
}

fn graph(input: &str) -> HashMap<usize, Vec<usize>> {
    iterator(input, parse_line)
        .flat_map(|(a, bs)| bs.into_iter().flat_map(move |b| [(a, b), (b, a)]))
        .into_group_map()
}

fn dist_to(v: usize, g: &HashMap<usize, Vec<usize>>) -> HashMap<usize, i64> {
    let mut result = HashMap::from_iter([(v, 0)]);
    let mut queue = VecDeque::from_iter([(v, 0)]);

    while let Some((curr, mut curr_d)) = queue.pop_front() {
        curr_d += 1;
        queue.extend(g.get(&curr).into_iter().flatten().filter_map(|v| {
            (!result.contains_key(v)).then(|| {
                result.insert(*v, curr_d);
                (*v, curr_d)
            })
        }));
    }

    result
}

fn corners_and_dists(
    g: &HashMap<usize, Vec<usize>>,
) -> HashMap<usize, HashMap<usize, i64>> {
    let corners = g.iter().filter_map(|(v, es)| (es.len() == 2).then_some(v));
    corners.into_iter().map(|c| (*c, dist_to(*c, &g))).collect()
}

struct GridGraph {
    origin: usize,
    x: usize,
    graph: HashMap<usize, Vec<usize>>,
    corner_dists: HashMap<usize, HashMap<usize, i64>>,
}

impl GridGraph {
    fn new(input: &str) -> Self {
        let graph = graph(input);
        let corner_dists = corners_and_dists(&graph);
        GridGraph {
            graph,
            corner_dists,
            origin: 0,
            x: 0,
        }
    }

    fn dist_to_corner(&self, n: usize, c: usize) -> i64 {
        self.corner_dists.get(&c).unwrap().get(&n).copied().unwrap()
    }

    /// Pick two valid corners to be x and y based on the chosen origin
    fn find_basis(&mut self) {
        let corners = self.corner_dists.iter().map(|v| *v.0).collect_vec();
        self.origin = corners[0];

        let origin_neighbors = self.graph.get(&self.origin).unwrap().clone();

        self.x = corners
            .into_iter()
            .skip(1)
            .map(|c| {
                (
                    c,
                    origin_neighbors
                        .iter()
                        .map(|n| {
                            self.dist_to_corner(self.origin, c)
                                - self.dist_to_corner(*n, c)
                        })
                        .collect_vec(),
                )
            })
            .find_map(|(c, ds)| ds.into_iter().any(|d| d < 0).then_some(c))
            .unwrap();
    }

    fn step_dir(&self, from_x: i64, to: usize) -> (Compass, i64) {
        let x_dist = self.dist_to_corner(to, self.x);
        let d_x = x_dist - from_x;
        let to_x = x_dist;

        if d_x < 0 {
            (Compass::E, to_x)
        } else {
            (Compass::S, to_x)
        }
    }

    fn build_grid(&self) -> (Grid<usize>, HashMap<usize, usize>) {
        let origin_dist_x = self.dist_to_corner(self.origin, self.x);
        let width = origin_dist_x as usize + 1;
        let mut rev_result = HashMap::new();

        let mut result = Grid::new(vec![0; width * width], width);

        result.data[0] = self.origin;
        rev_result.insert(self.origin, 0);

        let mut queue = VecDeque::from_iter([(self.origin, 0, origin_dist_x)]);

        while let Some((curr, grid_index, dist_x)) = queue.pop_front() {
            queue.extend(
                self.graph
                    .get(&curr)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter_map(|n| {
                        (!rev_result.contains_key(&n)).then(|| {
                            let (dir, n_dist_x) = self.step_dir(dist_x, n);
                            let n_index = result
                                .step_from_index(grid_index, dir)
                                .unwrap();
                            result.data[n_index] = n;
                            rev_result.insert(n, n_index);
                            (n, n_index, n_dist_x)
                        })
                    }),
            );
        }

        (result, rev_result)
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let g = GridGraph::new(input);
    g.graph.keys().find_map(|v| {
        g.corner_dists
            .iter()
            .map(|(_, ds)| ds.get(v))
            .all_equal()
            .then_some(*v)
    })
}

struct Transform {
    flip: bool,
    rotate: u8,
}

impl From<u8> for Transform {
    fn from(value: u8) -> Self {
        Transform {
            flip: value > 3,
            rotate: value % 4,
        }
    }
}

impl Transform {
    fn apply(&self, before: (usize, usize)) -> (i64, i64) {
        let mut result = (before.0 as i64, before.1 as i64);
        if self.flip {
            result.0 = -result.0;
        }

        match self.rotate {
            0 => result,
            1 => (-result.1, result.0),
            2 => (-result.0, -result.1),
            3 => (result.1, -result.0),
            _ => unreachable!(),
        }
    }
}

pub fn part_two(input: &str) -> Option<String> {
    let mut g = GridGraph::new(input);
    g.find_basis();
    let (grid, lookup) = g.build_grid();

    let ps = (1..=3)
        .map(|n| grid.to_col_row(*lookup.get(&n).unwrap()))
        .collect_vec();

    let check = |t: Transform| {
        let mut pt = ps.iter().copied().map(|p| t.apply(p)).collect_vec();

        const TRUTH_123: [(i64, i64); 3] = if cfg!(test) {
            [(11, 20), (10, 22), (12, 20)]
        } else {
            [(47, 30), (29, 59), (56, 35)]
        };

        const TARGET: usize = if cfg!(test) { 7 } else { 2026 };

        // find the translate part of the tranform that puts point 1 in the
        // right place
        let x_shift = TRUTH_123[0].0 - pt[0].0;
        let y_shift = TRUTH_123[0].1 - pt[0].1;

        pt.iter_mut().for_each(|(x, y)| {
            *x += x_shift;
            *y += y_shift
        });

        if pt == TRUTH_123 {
            let res = grid.to_col_row(*lookup.get(&TARGET).unwrap());
            let res = t.apply(res);
            return Some(format!("{},{}", res.0 + x_shift, res.1 + y_shift));
        } else {
            None
        }
    };

    // iterate through all transforms
    (0..8).map(Transform::from).find_map(check)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("12,22".into()));
    }
}
