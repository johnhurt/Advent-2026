advent_of_code::solution!(7);

use advent_of_code::{ws, Grid};
use itertools::Itertools;
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, i64},
    combinator::{iterator, map, opt},
    sequence::preceded,
    IResult, Parser,
};
use std::collections::{HashMap, HashSet, VecDeque};
use tinyvec::ArrayVec;

type P = (i64, i64);

type V3<T> = ArrayVec<[T; 3]>;

struct Equation {
    rhs: (i64, i64),
    lhs: V3<(i64, usize)>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum C<T> {
    At(T, P),
    Between {
        target: T,
        a: T,
        b: T,
    },
    Offset {
        target: T,
        del: P,
        from: T,
    },
    Opposite {
        target: T,
        center: T,
        opposite: T,
    },
    #[default]
    _Unused,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Reqs {
    Single(usize),
    Double(usize, usize),
}

impl Reqs {
    fn double(i: usize, j: usize) -> Self {
        Reqs::Double(i.min(j), i.max(j))
    }
}

impl<T> C<T> {
    fn map<R, F: FnMut(T) -> R>(self, f: &mut F) -> C<R> {
        match self {
            C::At(t, p) => C::At(f(t), p),
            C::Between { target, a, b } => C::Between {
                target: f(target),
                a: f(a),
                b: f(b),
            },
            C::Offset { target, del, from } => C::Offset {
                target: f(target),
                del,
                from: f(from),
            },
            _ => unreachable!(),
        }
    }
}

impl C<usize> {
    fn eval(&self, cache: &[Option<P>]) -> Result<P, V3<usize>> {
        match self {
            C::At(_, p) => Ok(*p),
            C::Between { a, b, target } => match (cache[*a], cache[*b]) {
                (Some(ap), Some(bp)) => {
                    Ok(((ap.0 + bp.0) / 2, (ap.1 + bp.1) / 2))
                }
                (None, Some(_)) => Err(V3::from_iter([*target, *a])),
                (Some(_), None) => Err(V3::from_iter([*target, *b])),
                _ => Err(V3::from_iter([*target, *a, *b])),
            },
            C::Offset { target, del, from } => match cache[*from] {
                Some(p) => Ok((p.0 + del.0, p.1 + del.1)),
                None => Err(V3::from_iter([*target, *from])),
            },
            C::Opposite {
                target,
                center,
                opposite,
            } => match (cache[*center], cache[*opposite]) {
                (Some(c), Some(p)) => {
                    Ok((p.0 + 2 * (c.0 - p.0), p.1 + 2 * (c.1 - p.1)))
                }
                (None, Some(_)) => Err(V3::from_iter([*target, *opposite])),
                (Some(_), None) => Err(V3::from_iter([*target, *center])),
                _ => Err(V3::from_iter([*target, *center, *opposite])),
            },
            _ => unreachable!(),
        }
    }

    fn reverse(self) -> V3<Self> {
        match self {
            C::Between { target, a, b } => V3::from_iter([
                C::Opposite {
                    target: a,
                    center: target,
                    opposite: b,
                },
                C::Opposite {
                    target: b,
                    center: target,
                    opposite: a,
                },
            ]),
            C::Offset { target, del, from } => V3::from_iter([C::Offset {
                target: from,
                del: (-del.0, -del.1),
                from: target,
            }]),
            C::Opposite {
                target,
                center,
                opposite,
            } => V3::from_iter([
                C::Between {
                    target: center,
                    a: target,
                    b: opposite,
                },
                C::Opposite {
                    target: opposite,
                    center,
                    opposite: target,
                },
            ]),
            _ => V3::default(),
        }
    }

    fn to_equations(self) -> Equation {
        match self {
            C::At(v, rhs) => Equation {
                rhs,
                lhs: V3::from_iter([(1, v)]),
            },
            C::Between { target, a, b } => Equation {
                rhs: (0, 0),
                lhs: V3::from_iter([(2, target), (-1, a), (-1, b)]),
            },
            C::Offset { target, del, from } => Equation {
                rhs: del,
                lhs: V3::from_iter([(1, target), (-1, from)]),
            },
            _ => unreachable!(),
        }
    }

    fn target(&self) -> usize {
        match self {
            C::At(t, _) => *t,
            C::Between { target, .. }
            | C::Opposite { target, .. }
            | C::Offset { target, .. } => *target,
            _ => unreachable!(),
        }
    }

    fn reqs(&self) -> V3<usize> {
        match *self {
            C::Between { a, b, .. } => V3::from_iter([a, b]),
            C::Offset { from, .. } => V3::from_iter([from]),
            _ => Default::default(),
        }
    }
}

fn parse_line(input: &str) -> IResult<&str, C<String>> {
    ws(alt((
        map(
            (
                alpha1,
                preceded(ws(tag("is at")), (i64, preceded(tag(","), i64))),
            ),
            |(t, (x, y))| C::At(t.to_string(), (x, y)),
        ),
        map(
            (
                alpha1,
                preceded(
                    ws(tag("is between")),
                    (alpha1, preceded(ws(tag("and")), alpha1)),
                ),
            ),
            |(t, (a, b))| C::Between {
                target: t.to_string(),
                a: a.to_string(),
                b: b.to_string(),
            },
        ),
        map(
            (
                alpha1,
                preceded(
                    ws(tag("is")),
                    (
                        preceded(opt(tag("+")), i64),
                        preceded((tag(","), opt(tag("+"))), i64),
                    ),
                ),
                preceded(ws(tag("from")), alpha1),
            ),
            |(t, (x, y), f)| C::Offset {
                target: t.to_string(),
                del: (x, y),
                from: f.to_string(),
            },
        ),
    )))
    .parse(input)
}

fn find(
    constraints: &[Option<C<usize>>],
    target: usize,
    known: &mut [Option<P>],
) -> Option<P> {
    let mut stack = Vec::from_iter([target]);

    while let Some(curr) = stack.pop() {
        if known[curr].is_some() {
            continue;
        }
        if let Some(c) = constraints[curr] {
            match c.eval(&known) {
                Ok(p) => {
                    known[curr] = Some(p);
                }
                Err(unknowns) => {
                    stack.extend(
                        unknowns
                            .into_iter()
                            .filter(|x| !stack.contains(x))
                            .collect_vec(),
                    );
                }
            }
        }
    }

    // known
    //     .iter()
    //     .flatten()
    //     .for_each(|p| println!("{},{}", p.0, p.1));
    known[target]
}

// fn fill_reqs(
//     root: usize,
//     constraints: &mut [Option<C<usize>>],
//     reverse: &[V3<C<usize>>],
// ) {
//     loop {
//         let mut seen = HashSet::new();
//         let mut queue = VecDeque::from_iter([root]);
//         let mut added = 0;

//         while let Some(curr) = queue.pop_front() {
//             if let Some(c) = constraints[curr] {
//                 queue.extend(c.reqs().into_iter().filter(|r| seen.insert(*r)));
//             } else if let Some(r) = dbg!(reverse[curr]).iter().find(|c| {
//                 c.reqs().into_iter().all(|r| constraints[r].is_some())
//             }) {
//                 constraints[curr] = Some(*r);
//                 queue.extend(r.reqs().into_iter().filter(|r| seen.insert(*r)));
//                 added += 1;
//             } else {
//                 println!("miss");
//             }

//             dbg!(&queue);
//         }

//         if dbg!(added) == 0 {
//             break;
//         }
//     }
// }

fn constraints(
    input: &str,
) -> (
    HashMap<String, usize>,
    Vec<Option<C<usize>>>,
    Vec<(usize, C<usize>)>,
) {
    let mut ids = HashMap::new();
    let mut to_id = |c| {
        let len = ids.len();
        *ids.entry(c).or_insert(len)
    };

    let constraints_raw = iterator(input, parse_line)
        .map(|c| c.map(&mut to_id))
        .map(|c| (c.target(), c))
        .collect_vec();

    dbg!(constraints_raw.len());

    let mut constraints = vec![None; ids.len()];

    constraints_raw.iter().copied().for_each(|(i, c)| {
        constraints[i] = Some(c);
    });

    (ids, constraints, constraints_raw)
}

pub fn part_one(input: &str) -> Option<String> {
    let (ids, constraints, _) = constraints(input);

    let p = find(
        &constraints,
        *ids.get("SHOVEL").unwrap(),
        &mut vec![None; ids.len()],
    )
    .unwrap();

    Some(format!("{},{}", p.0, p.1))
}

const fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}
const fn lcm(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd(a, b)) * b
    }
}

fn eliminate_row_by_lcm(matrix: &mut [Vec<i64>], v: usize, row: usize) {
    let scale = matrix[v][v];

    let lcm = lcm(scale, matrix[row][v]);
    let a = lcm / scale;
    let b = lcm / matrix[row][v];

    for i in 0..matrix[0].len() {
        if matrix[v][i] == 0 && matrix[row][i] == 0 {
            continue;
        }

        matrix[row][i] = matrix[row][i] * b - matrix[v][i] * a;
    }

    debug_assert_eq!(matrix[row][v], 0);
}

fn print_compact_grid(m: &[Vec<i64>]) {
    if m.is_empty() || m[0].is_empty() {
        return;
    }

    let cols = m[0].len();

    // 1. Find the minimum required character width for each column independently
    let col_widths: Vec<usize> = (0..cols)
        .map(|c| {
            m.iter()
                .map(|row| row[c].to_string().len())
                .max()
                .unwrap_or(1)
        })
        .collect();

    // 2. Print each row using its column's exact width and a single space separator
    for row in m {
        let line: Vec<String> = row
            .iter()
            .enumerate()
            .map(|(c, &val)| format!("{:>width$}", val, width = col_widths[c]))
            .collect();
        println!("{}", line.join(" "));
    }
}

fn swap_cols(matrix: &mut [Vec<i64>], from: usize, to: usize) {
    for r in 0..matrix.len() {
        let s = matrix[r][from];
        matrix[r][from] = matrix[r][to];
        matrix[r][to] = s;
    }
}

fn offending_columns(matrix: &[Vec<i64>]) -> Vec<usize> {
    let last_col = matrix[0].len() - 1;
    matrix
        .iter()
        .take(2)
        .flat_map(|row| {
            row[..last_col]
                .iter()
                .enumerate()
                .skip(2)
                .filter_map(|(c, v)| (*v != 0).then_some(c))
        })
        .collect_vec()
}

pub fn part_two(input: &str) -> Option<String> {
    let (ids, constraints, raw) = constraints(input);
    let eqs = raw
        .into_iter()
        .map(|(_, c)| c)
        .map(C::to_equations)
        .collect_vec();

    let mut full_constraints = vec![vec![]; constraints.len()];
    constraints
        .iter()
        .flatten()
        .flat_map(|c| c.reverse().into_iter().chain(Some(*c)))
        .for_each(|c| full_constraints[c.target()].push(c));

    let e_count = eqs.len() * 2;
    let v_count = ids.len() * 2;

    let mut matrix = vec![vec![0; v_count + 1]; e_count];

    for (e, Equation { rhs: (x, y), lhs }) in eqs.into_iter().enumerate() {
        let ex = e * 2;
        let ey = ex + 1;

        matrix[ex][v_count] = x;
        matrix[ey][v_count] = y;

        for (coef, var) in lhs {
            let vx = var * 2;
            let vy = vx + 1;

            matrix[ex][vx] = coef;
            matrix[ey][vy] = coef;
        }
    }

    // let mut reqs = HashSet::new();
    let mut queue = VecDeque::from_iter([0]);

    // x is the first row, but we want the next rows to be x's reqs
    let mut next_col = 2;

    // while let Some(curr) = queue.pop_front() {
    //     if curr > 0 {
    //         let x = curr * 2;
    //         let y = x + 1;
    //         swap_cols(&mut matrix, x, next_col);
    //         next_col += 1;
    //         swap_cols(&mut matrix, y, next_col);
    //         next_col += 1;
    //     }

    //     queue.extend(
    //         dbg!(&full_constraints[curr])
    //             .iter()
    //             .copied()
    //             .flat_map(|c| c.reqs())
    //             .filter_map(|r| reqs.insert(r).then_some(r)),
    //     );
    // }

    // for req_col in reqs.into_iter().flat_map(|i| [i * 2, i * 2 + 1]) {
    //     swap_cols(&mut matrix, req_col, next_col);
    //     next_col += 1;
    //     dbg!(next_col);
    // }
    // print_compact_grid(&matrix);

    // let degenerate_columns = (0..matrix[0].len())
    //     .map(|c| (c, matrix.iter().filter(|r| r[c] != 0).count()))
    //     .filter_map(|(c, count)| (count < 2).then_some(c))
    //     .collect_vec();

    // // Move degenerate columns to the back
    // let mut next_col = v_count - 2;

    // for dc in degenerate_columns {
    //     swap_cols(&mut matrix, dc, next_col);
    //     next_col -= 1;
    // }

    // print_compact_grid(&matrix);

    loop {
        for v in 0..e_count {
            // until a valid row/column is found
            let (best_row_opt, v_rows) = loop {
                // find rows_with contributions from v
                let v_rows = matrix
                    .iter()
                    .enumerate()
                    .map(|(i, r)| (i, r[v]))
                    .filter(|(_, r)| *r != 0)
                    .collect_vec();

                // best row is the smallest abs
                let (_, best_row_opt) = v_rows
                    .iter()
                    .filter(|(i, _)| *i >= v)
                    .fold((i64::MAX, None), |(curr, best), (i, c)| {
                        let c = c.abs();
                        if curr < c {
                            (curr, best)
                        } else {
                            (c, Some(*i))
                        }
                    });

                if best_row_opt.is_some() {
                    break (best_row_opt, v_rows);
                };

                if let Some(better_v) =
                    (v..v_count).find_map(|c| (matrix[v][c] != 0).then_some(c))
                {
                    swap_cols(&mut matrix, better_v, v);
                } else {
                    break (None, v_rows);
                }
            };

            let Some(best_row) = best_row_opt else {
                continue;
            };

            // Move the best row to the top
            matrix.swap(v, best_row);

            // get rid of v's contribution in all other rows
            for (r, _) in v_rows.iter().copied().filter(|(r, _)| *r != v) {
                if matrix[r][v] == 0 || matrix[v][v] == 0 {
                    continue;
                }
                eliminate_row_by_lcm(&mut matrix, v, r);
            }
        }

        let offenders = dbg!(offending_columns(&matrix));

        if offenders.is_empty() {
            return Some(format!(
                "{},{}",
                matrix[0][v_count] / matrix[0][0],
                matrix[1][v_count] / matrix[1][1]
            ));
        } else {
            // for off in offenders {
            //     swap_cols(&mut matrix, off, off / 2);
            // }
        }

        break;
    }

    print_compact_grid(&matrix);

    None
}

// pub fn part_two_less_old(input: &str) -> Option<String> {
//     let (ids, constraints) = constraints(input);
//     let eqs = constraints
//         .into_iter()
//         .flatten()
//         .map(C::to_equations)
//         .collect_vec();

//     let mut a = Grid::new(
//         vec![0f64; (eqs.len() * 2) * (ids.len() * 2 + 1)],
//         ids.len() * 2 + 1,
//     );

//     let b = a.clone();

//     for (e, Equation { rhs: (x, y), lhs }) in eqs.into_iter().enumerate() {
//         let ex = e * 2;
//         let ey = ex + 1;

//         a.data[b.to_index(ids.len() * 2, ex)] = x as f64;
//         a.data[b.to_index(ids.len() * 2, ey)] = y as f64;

//         for (coef, var) in lhs {
//             let vx = var * 2;
//             let vy = vx + 1;

//             a.data[b.to_index(vx, ex)] = coef as f64;
//             a.data[b.to_index(vy, ey)] = coef as f64;
//         }
//     }

//     let a = Matrix::new(a.data, a.height, a.width, Shape::Row);

//     let m = Grid::new(a.rref().into_vec(), ids.len() * 2 + 1);

//     dbg!(m
//         .rows()
//         .map(|row| row
//             .into_iter()
//             .take(ids.len() * 2)
//             .filter(|i| **i > 0. || **i < 0.)
//             .count())
//         .filter(|c| *c > 1)
//         .count());

//     let s = ids.get("SHOVEL").unwrap();

//     // m.column(m.width - 1)
//     //     .tuples::<(_, _)>()
//     //     .for_each(|((_, x), (_, y))| println!("{x},{y}"));

//     dbg!(m
//         .rows()
//         .filter(|row| row[s * 2] == 1.0 || row[s * 2 + 1] == 1.0)
//         .filter_map(|row| row.last())
//         .collect_vec());
//     Some(format!(
//         "{},{}",
//         m.data[ids.len() * 2],
//         m.data[m.width + ids.len() * 2]
//     ))
// }

// pub fn part_two_old(input: &str) -> Option<String> {
//     let (ids, mut constraints) = constraints(input);
//     //let mut reverse = vec![V3::default(); constraints.len()];
//     let mut knowns = vec![None; ids.len()];
//     let mut known_keys = HashSet::new();

//     // let known_pairs = Ha
//     let mut unused = HashMap::<Reqs, Vec<C<usize>>>::new();

//     for c in constraints.iter().flatten() {
//         if let C::At(v, p) = c {
//             knowns[*v] = Some(*p);
//             known_keys.insert(Reqs::Single(*v));

//             known_keys.extend(knowns.iter().enumerate().filter_map(
//                 |(i, p)| p.is_some().then_some(Reqs::double(*v, i)),
//             ));
//         }
//         for r in c.reverse().into_iter().chain(Some(*c)) {
//             let Some(reqs) = r.reqs() else {
//                 continue;
//             };
//             unused
//                 .entry(reqs)
//                 .and_modify(|rs| rs.push(r))
//                 .or_insert_with(|| vec![r]);
//         }
//     }

//     let root = *ids.get("X").unwrap();

//     while knowns[root].is_none() {
//         let mut changed = 0;

//         for c in unused
//             .extract_if(|r, c| known_keys.contains(r))
//             .map(|(_, c)| c)
//             .flatten()
//             .collect_vec()
//         {
//             dbg!(unused.len());

//             let p = c.eval(&knowns).unwrap();
//             let v = c.target();
//             knowns[v] = Some(p);
//             known_keys.insert(Reqs::Single(v));

//             known_keys.extend(knowns.iter().enumerate().filter_map(
//                 |(i, p)| p.is_some().then_some(Reqs::double(v, i)),
//             ));

//             changed += 1;
//         }

//         if changed == 0 {
//             panic!();
//         }
//     }

//     let p = knowns[root].unwrap();
//     Some(format!("{},{}", p.0, p.1))
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".into()));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
