use std::collections::{BTreeMap, HashMap};

use advent_of_code::ws;
use itertools::Itertools;
use nom::combinator::opt;
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::i128,
    combinator::{iterator, map},
    sequence::{preceded, terminated},
    IResult, Parser,
};
use tinyvec::ArrayVec;

advent_of_code::solution!(11);

type V3<T> = ArrayVec<[T; 3]>;

#[derive(Debug, Clone, Copy)]
struct Transform {
    shift: i128,
    scale: i128,
}

impl Transform {
    fn eval(&self, v: i128) -> i128 {
        v.saturating_mul(self.scale).saturating_add(self.shift)
    }

    fn reverse(self, output: i128) -> i128 {
        (output - self.shift) * self.scale
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Range(i128, i128, usize);

impl Range {
    fn new(a: i128, b: i128) -> Self {
        Self(a.min(b), a.max(b), 1)
    }

    fn intersect(self, other: Range) -> V3<Range> {
        if self.0 > other.1 || self.1 < other.0 {
            return V3::from_iter([self, other]);
        }

        let (a, b) = if self.0 < self.1 {
            (self, other)
        } else {
            (other, self)
        };

        // if a.0 == b.0 {
        //     if a.1 == b.1 {
        //         V3::from_iter([Range(a.0, a.1, a.2 + b.2)])
        //     }
        //     // let (min, max) = (a.1.min(b.1), a.1.max(b.1));
        //     // V3::from_iter([
        //     //     Range::
        //     // ])
        // }

        todo!()
    }
}

#[derive(Debug, Default)]
struct RangeSet(BTreeMap<Range, usize>);

impl RangeSet {
    fn acc(&mut self, range: Range, count: usize) {
        //self.0.range(..range.0).next_back()
    }
}

#[derive(Debug, Clone, Copy)]
enum Step {
    Shift(Transform),
    Split {
        pivot: i128,
        left: Transform,
        right: Transform,
    },
}

impl Step {
    fn from_parse(transform: Transform, cond: Option<(bool, i128)>) -> Self {
        if let Some((greater, pivot)) = cond {
            if greater {
                Self::Split {
                    pivot,
                    left: Transform { shift: 0, scale: 1 },
                    right: transform,
                }
            } else {
                Self::Split {
                    pivot: pivot - 1,
                    left: transform,
                    right: Transform { shift: 0, scale: 1 },
                }
            }
        } else {
            Step::Shift(transform)
        }
    }

    fn eval(&self, v: i128) -> i128 {
        match self {
            Self::Shift(t) => t.eval(v),
            Self::Split { pivot, left, right } => {
                if v > *pivot {
                    right.eval(v)
                } else {
                    left.eval(v)
                }
            }
        }
    }

    fn reverse(self, output: i128) -> V3<i128> {
        match self {
            Self::Shift(t) => V3::from_iter([t.reverse(output)]),
            Self::Split { pivot, left, right } => {
                let mut r = V3::new();

                let l_rev = left.reverse(output);
                let r_rev = right.reverse(output);

                if l_rev <= pivot {
                    r.push(l_rev);
                }
                if r_rev > pivot {
                    r.push(r_rev);
                }

                r
            }
        }
    }

    fn eval_range(&self, i: Range) -> V3<Range> {
        match self {
            Self::Shift(s) => {
                V3::from_iter([Range::new(s.eval(i.0), s.eval(i.1))])
            }
            Self::Split { pivot, left, right } => {
                if i.0 >= *pivot {
                    V3::from_iter([Range::new(
                        right.eval(i.0),
                        right.eval(i.1),
                    )])
                } else if i.1 < *pivot {
                    V3::from_iter([Range::new(left.eval(i.0), left.eval(i.1))])
                } else {
                    V3::from_iter([
                        self.eval_range(Range::new(i.0, pivot - 1))[0],
                        self.eval_range(Range::new(*pivot, i.1))[0],
                    ])
                }
            }
        }
    }
}

fn parse_cond(input: &str) -> IResult<&str, Option<(bool, i128)>> {
    opt(preceded(
        ws(tag("if acc")),
        map((ws(alt((tag(">"), tag("<")))), i128), |(gl, v)| {
            (gl == ">", v)
        }),
    ))
    .parse(input)
}

fn parse_transform(input: &str) -> IResult<&str, Transform> {
    alt((
        map(
            preceded(tag("acc "), (ws(alt((tag("+"), tag("-")))), i128)),
            |(sign, v)| {
                let sign = if sign == "+" { 1 } else { -1 };
                Transform {
                    shift: sign * v,
                    scale: 1,
                }
            },
        ),
        map(terminated(i128, tag(" - acc")), |v| Transform {
            shift: v,
            scale: -1,
        }),
    ))
    .parse(input)
}

fn parse_line(line: &str) -> IResult<&str, Step> {
    ws(preceded(
        tag("acc = "),
        map((parse_transform, parse_cond), |(t, c)| {
            Step::from_parse(t, c)
        }),
    ))
    .parse(line)
}

fn parse(input: &str) -> Vec<Step> {
    iterator(input, parse_line).collect_vec()
}

pub fn part_one(input: &str) -> Option<i128> {
    Some(parse(input).into_iter().fold(2026, |acc, s| s.eval(acc)))
}

pub fn part_two(input: &str) -> Option<usize> {
    let steps = parse(input);

    let mut target_outputs = HashMap::from_iter([(2026, 1)]);

    for (i, step) in steps.into_iter().enumerate().rev() {
        dbg!(i);
        let mut next = HashMap::new();

        target_outputs
            .into_iter()
            .flat_map(|(output, count)| {
                step.reverse(output).into_iter().map(move |i| (i, count))
            })
            .for_each(|(i, count)| {
                next.entry(i).and_modify(|c| *c += count).or_insert(count);
            });

        target_outputs = next;
    }

    dbg!(&target_outputs);

    Some(target_outputs.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
