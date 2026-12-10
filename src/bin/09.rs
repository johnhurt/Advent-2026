use std::{collections::HashSet, sync::LazyLock};

use advent_of_code::{Compass, Grid};
use itertools::{repeat_n, Itertools};
use strum::{EnumIter, FromRepr, IntoEnumIterator};
use tinyvec::ArrayVec;

advent_of_code::solution!(9);

const TRACE_MASKS: [u8; 7] = [1, 2, 4, 8, 16, 32, 64];
const TRACE_SCORES: [u128; 7] = [2, 3, 5, 7, 11, 13, 0];
const TRACE_REPRS: [char; 7] = ['|', '-', 'F', '7', 'L', 'J', '#'];
const ALL: u8 = 63;

type V6<T> = ArrayVec<[T; 6]>;

static MASK_TO_TRACE: LazyLock<[Option<T>; 256]> = LazyLock::new(|| {
    let mut result = [None; 256];

    for i in T::iter() {
        result[1 << i as usize] = Some(i);
    }

    result
});

static NEIGHBOR_MASKS: LazyLock<[[u8; 4]; 7]> = LazyLock::new(|| {
    use Compass as C;
    let mut result = [[0u8; 4]; 7];
    T::iter()
        .cartesian_product(Compass::iter())
        .map(|(t, d)| {
            (
                d,
                t,
                match (d, t) {
                    (C::N, T::V | T::BL | T::BR) => {
                        V6::from_iter([T::TL, T::TR, T::V])
                    }
                    (C::N, T::H | T::TR | T::TL | T::X) => {
                        V6::from_iter([T::H, T::BL, T::BR])
                    }
                    (C::E, T::H | T::BL | T::TL) => {
                        V6::from_iter([T::H, T::BR, T::TR])
                    }
                    (C::E, T::V | T::BR | T::TR | T::X) => {
                        V6::from_iter([T::V, T::BL, T::TL])
                    }
                    (C::S, T::V | T::TL | T::TR) => {
                        V6::from_iter([T::BL, T::BR, T::V])
                    }
                    (C::S, T::H | T::BR | T::BL | T::X) => {
                        V6::from_iter([T::H, T::TL, T::TR])
                    }
                    (C::W, T::H | T::BR | T::TR) => {
                        V6::from_iter([T::H, T::BL, T::TL])
                    }
                    (C::W, T::V | T::BL | T::TL | T::X) => {
                        V6::from_iter([T::V, T::BR, T::TR])
                    }
                },
            )
        })
        .flat_map(|(d, t, v)| {
            v.into_iter()
                .map(move |i| (d as usize, t as usize, i as usize))
        })
        .for_each(|(d, t, i)| result[t][d] |= TRACE_MASKS[i]);

    result
});

fn get_step_mask(d: Compass, t_mask: u8) -> u8 {
    static MASK_TRANSITIONS: LazyLock<[u8; 512]> = LazyLock::new(|| {
        (0..=0b111111111_u16)
            .map(|m| {
                let d = (m & 0b11) as usize;
                let t_mask = (m >> 2) as u8;
                let mut result = 0;

                for i in T::iter() {
                    let t = TRACE_MASKS[i as usize];
                    if t & t_mask > 0 {
                        result |= NEIGHBOR_MASKS[i as usize][d];
                    }
                }

                result
            })
            .collect_array()
            .unwrap()
    });

    MASK_TRANSITIONS[(d as usize) + ((t_mask as usize) << 2)]
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRepr, EnumIter, Default)]
enum T {
    V,
    H,
    TL,
    TR,
    BL,
    BR,
    #[default]
    X,
}

impl T {
    fn from_u8(v: u8) -> T {
        match v {
            b'|' => T::V,
            b'-' => T::H,
            b'F' => T::TL,
            b'7' => T::TR,
            b'L' => T::BL,
            b'J' => T::BR,
            b'#' => T::X,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Cell {
    known: Option<T>,
    mask: u8,
}

impl Cell {
    const DAMAGED: Cell = Cell {
        known: None,
        mask: ALL,
    };
}

impl From<u8> for Cell {
    fn from(value: u8) -> Self {
        match value {
            b'.' => Cell::DAMAGED,
            _ => Cell {
                known: Some(T::from_u8(value)),
                mask: 1_u8 << T::from_u8(value) as usize,
            },
        }
    }
}

impl From<Cell> for char {
    fn from(value: Cell) -> Self {
        if let Some(k) = value.known {
            TRACE_REPRS[k as usize]
        } else {
            '.'
        }
    }
}

fn score(grid: &Grid<Cell>) -> u128 {
    grid.data
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            c.known
                .map(|c| (grid.to_col_row(i), TRACE_SCORES[c as usize]))
        })
        .filter_map(|((c, r), v)| {
            (c > 0 && r > 0).then_some((c as u128, r as u128, v))
        })
        .map(|(c, r, v)| ((r - 1) + (c - 1) * 1000 + 1) * v)
        .sum()
}

fn one_pass(grid: &mut Grid<Cell>, unknowns: &mut HashSet<usize>) -> usize {
    let mut removed = 0;
    unknowns.retain(|i| {
        let i = *i;
        for d in Compass::iter() {
            let n = grid.step_from_index(i, d).unwrap();

            let n_cell = grid.data[n];
            let curr = &mut grid.data[i];

            curr.mask &= get_step_mask(d.opposite(), n_cell.mask);
            curr.known = MASK_TO_TRACE[curr.mask as usize];
        }

        if grid.data[i].known.is_some() {
            removed += 1;
            false
        } else {
            true
        }
    });

    removed
}

fn eval_constraints(grid: &mut Grid<Cell>) -> HashSet<usize> {
    let mut unknowns = grid
        .data
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.known.is_none().then_some(i))
        .collect::<HashSet<_>>();

    let starting_unknowns = unknowns.clone();

    while one_pass(grid, &mut unknowns) > 0 {}

    starting_unknowns.difference(&unknowns).copied().collect()
}

pub fn part_one(input: &str) -> Option<u128> {
    let width = input.find('\n').unwrap();
    let h = repeat_n('#', width + 2).join("");
    let new_input = Some(h.clone())
        .into_iter()
        .chain(input.lines().map(|line| format!("#{line}#")))
        .chain(Some(h))
        .join("\n");
    let mut grid: Grid<Cell> = Grid::parse_lines(&new_input);

    eval_constraints(&mut grid);

    Some(score(&grid))
}

fn is_valid(
    grid: &Grid<Cell>,
    target_count: usize,
    changes: &HashSet<usize>,
) -> bool {
    if grid.data.iter().any(|c| c.known.is_none() && c.mask == 0) {
        return false;
    }

    let mut in_loops = HashSet::new();
    let mut loop_found = false;

    for change in changes {
        if in_loops.contains(change) {
            continue;
        }
        if let Some(ring) = has_loop(grid, *change) {
            if loop_found {
                return false;
            } else {
                in_loops.extend(ring);
                loop_found = true;
            }
        }
    }

    if loop_found {
        in_loops.len() == target_count
    } else {
        true
    }
}

fn has_loop(grid: &Grid<Cell>, start: usize) -> Option<HashSet<usize>> {
    use Compass as C;

    let mut seen = HashSet::new();

    let mut p = start;
    let mut d = match grid.data[p].known.unwrap() {
        T::BL | T::TL | T::H => C::E,
        T::BR | T::TR => C::W,
        T::V => C::N,
        _ => unreachable!(),
    };

    while seen.insert(p) {
        p = grid.step_from_index(p, d).unwrap();
        let Some(t) = grid.data[p].known else {
            return None;
        };

        d = match (d, t) {
            (_, T::V | T::H) => d,
            (C::N, T::TL) => C::E,
            (C::N, T::TR) => C::W,
            (C::S, T::BL) => C::E,
            (C::S, T::BR) => C::W,
            (C::E, T::TR) => C::S,
            (C::E, T::BR) => C::N,
            (C::W, T::TL) => C::S,
            (C::W, T::BL) => C::N,
            _ => unreachable!(),
        };
    }

    Some(seen)
}

fn next_move(grid: &Grid<Cell>) -> Option<(usize, V6<u8>)> {
    grid.data
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.known.is_none().then_some((i, c.mask)))
        .map(|(i, mask)| {
            (
                i,
                V6::from_iter(
                    TRACE_MASKS.iter().cloned().filter(move |t| t & mask > 0),
                ),
            )
        })
        .next()
}

fn search_helper(
    grid: Grid<Cell>,
    target_count: usize,
    nest: String,
) -> Option<Grid<Cell>> {
    let Some((i, values)) = next_move(&grid) else {
        return Some(grid);
    };

    for m in values {
        let mut c_grid = grid.clone();
        let mut changed = HashSet::from_iter([i]);

        let curr = &mut c_grid.data[i];
        curr.known = Some(MASK_TO_TRACE[m as usize].unwrap());
        curr.mask = m;

        changed.extend(eval_constraints(&mut c_grid));

        if is_valid(&c_grid, target_count, &changed) {
            if let Some(g) =
                search_helper(c_grid, target_count, format!(" {nest}"))
            {
                return Some(g);
            }
        }
    }

    None
}

fn search_fill(mut grid: Grid<Cell>) -> Grid<Cell> {
    //let undo = Vec::new();
    let t_count = grid.data.iter().filter(|c| c.known != Some(T::X)).count();

    eval_constraints(&mut grid);

    search_helper(grid, t_count, String::new()).unwrap()
}

pub fn part_two(input: &str) -> Option<u128> {
    let width = input.find('\n').unwrap();
    let h = repeat_n('#', width + 2).join("");
    let new_input = Some(h.clone())
        .into_iter()
        .chain(input.lines().map(|line| format!("#{line}#")))
        .chain(Some(h))
        .join("\n");

    let mut grid: Grid<Cell> = Grid::parse_lines(&new_input);

    grid = search_fill(grid);

    // loop {
    //     let mut g = grid.clone();
    //     let mut u = unknowns.clone();

    //     if search_fill(grid, &unknowns);
    // }

    Some(score(&grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sm() {
        assert_eq!(
            get_step_mask(Compass::E, TRACE_MASKS[T::H as usize]),
            (TRACE_MASKS[T::H as usize]
                + TRACE_MASKS[T::TR as usize]
                + TRACE_MASKS[T::BR as usize])
        )
    }

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
    }
}
