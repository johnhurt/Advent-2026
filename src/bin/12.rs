use std::collections::{HashMap, HashSet, VecDeque};

use advent_of_code::{Compass, Grid};
use itertools::Itertools;
use priority_queue::PriorityQueue;
use strum::IntoEnumIterator;

advent_of_code::solution!(12);

#[derive(Debug)]
struct Room {
    recursive: Grid,
    mundane: Grid,
}

impl Room {}

fn parse_one(top: &str, g1: &str, g2: &str) -> (u8, Room) {
    let id = top.as_bytes()[top.find('"').unwrap() + 1];
    let recursive = Grid::parse_lines(g1);
    let mundane = Grid::parse_lines(g2);

    (id, Room { recursive, mundane })
}

fn parse(input: &str) -> HashMap<u8, Room> {
    input
        .split("\n\n")
        .tuples::<(_, _, _)>()
        .map(|(id, g1, g2)| parse_one(id, g1, g2))
        .collect()
}

fn grid_shortest_path(grid: &Grid, s: usize, e: usize) -> Option<usize> {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from_iter([(s, 0)]);
    seen.insert(s);

    while let Some((curr, d)) = queue.pop_front() {
        if curr == e {
            return Some(d);
        }

        queue.extend(
            Compass::iter()
                .filter_map(|d| grid.step_from_index(curr, d))
                .filter(|n| seen.insert(*n))
                .filter(|n| grid.data[*n] == b'.')
                .map(|n| (n, d + 1)),
        );
    }

    None
}

fn grid_to_graph(grid: &Grid) -> HashMap<(Compass, Compass), usize> {
    let center = grid.width / 2;
    let width = grid.width;
    let last = width - 1;

    let compass_points = vec![
        grid.to_index(center, 0),
        grid.to_index(last, center),
        grid.to_index(center, last),
        grid.to_index(0, center),
    ];

    Compass::iter()
        .cartesian_product(Compass::iter())
        .filter(|(a, b)| *a as usize > *b as usize)
        .filter_map(|(a, b)| {
            let a_i = compass_points[a as usize];
            let b_i = compass_points[b as usize];

            grid_shortest_path(grid, a_i, b_i).map(|d| ((a, b), d))
        })
        .flat_map(|((a, b), d)| [((a, b), d), ((b, a), d)])
        .collect()
}

type Node = (usize, Compass);

fn to_room_graph(
    root: &Grid,
    state: &HashMap<u8, HashMap<(Compass, Compass), usize>>,
) -> HashMap<Node, HashMap<Node, usize>> {
    let nodes = (0..root.data.len())
        .cartesian_product(Compass::iter())
        .collect_vec();

    let mut dists = HashMap::new();

    nodes.iter().copied().for_each(|i| {
        dists.insert((i, i), 0);
    });

    (0..root.data.len())
        .cartesian_product(Compass::iter())
        .filter_map(|(i, d)| root.step_from_index(i, d).map(|n| (i, d, n)))
        .for_each(|(i, d, n)| {
            let r = d.opposite();
            let ik = ((i, d), (n, r));
            let ki = ((n, r), (i, d));
            dists.insert(ik, 1);
            dists.insert(ki, 1);
        });

    root.data.iter().enumerate().for_each(|(i, c)| {
        let cd = &state.get(c).unwrap();

        cd.iter().for_each(|((f, t), d)| {
            dists.insert(((i, *f), (i, *t)), *d);
        });
    });

    let mut result = HashMap::new();

    dists.into_iter().for_each(|((f, t), d)| {
        result
            .entry(f)
            .and_modify(|b: &mut HashMap<Node, usize>| {
                if d < usize::MAX {
                    b.insert(t, d);
                }
            })
            .or_insert(HashMap::from_iter([(t, d)]));
    });

    result
}

fn shortest_path_rg(
    grid: &HashMap<Node, HashMap<Node, usize>>,
    s: Node,
    e: Node,
) -> Option<usize> {
    let mut queue = PriorityQueue::new();
    let mut seen = HashMap::new();

    queue.push((s, 0), 0);
    seen.insert(s, 0);

    while let Some(((curr, dist), _)) = queue.pop() {
        if curr == e {
            return Some(dist);
        }

        queue.extend(
            grid.get(&curr)
                .into_iter()
                .flatten()
                .map(|(n, d)| (n, dist + d))
                .filter(|(n, d)| {
                    if let Some(prev) = seen.get(n).copied() {
                        if prev > *d {
                            seen.insert(**n, *d);
                            true
                        } else {
                            false
                        }
                    } else {
                        seen.insert(**n, *d);
                        true
                    }
                })
                .map(|(n, d)| ((*n, d), -(d as i64))),
        );
    }

    None
}

fn reduce(
    grid: &Grid,
    state: &HashMap<u8, HashMap<(Compass, Compass), usize>>,
) -> HashMap<(Compass, Compass), usize> {
    let center = grid.width / 2;
    let width = grid.width;
    let last = width - 1;

    let room_graph = to_room_graph(grid, state);

    let compass_points = vec![
        grid.to_index(center, 0),
        grid.to_index(last, center),
        grid.to_index(center, last),
        grid.to_index(0, center),
    ];
    Compass::iter()
        .cartesian_product(Compass::iter())
        .filter(|(a, b)| *a as usize > *b as usize)
        .filter_map(|(a, b)| {
            let a_i = compass_points[a as usize];
            let b_i = compass_points[b as usize];

            let a_k = (a_i, a);
            let b_k = (b_i, b);

            shortest_path_rg(&room_graph, a_k, b_k).map(|d| ((a, b), d))

            // room_graph
            //     .get(&a_k)
            //     .and_then(|r| r.get(&b_k))
            //     .map(|v| ((a, b), *v))
        })
        .flat_map(|((a, b), d)| [((a, b), d), ((b, a), d)])
        .collect()
}

// modified
pub fn part_one(input: &str) -> Option<usize> {
    let rooms = parse(input);

    let mut state = rooms
        .iter()
        .map(|(k, v)| (*k, grid_to_graph(&v.mundane)))
        .collect::<HashMap<_, _>>();

    for _ in 0..9 {
        let new_state = rooms
            .iter()
            .map(|(k, v)| (*k, reduce(&v.recursive, &state)))
            .collect();
        state = new_state;
    }

    let t = state.get(&b'T').unwrap();

    t.get(&(Compass::W, Compass::E)).copied()
}

pub fn part_two(_: &str) -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
