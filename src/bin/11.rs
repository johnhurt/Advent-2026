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
use std::collections::BTreeMap;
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
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Range(i128, i128, usize);

impl Range {
    fn new(a: i128, b: i128, count: usize) -> Self {
        Self(a.min(b), a.max(b), count)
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

        let mut result = V3::new();

        let (min_s, max_s) = (a.0.min(b.0), a.0.max(b.0));
        let (min_e, max_e) = (a.1.min(b.1), a.1.max(b.1));
        let lead_count = if a.0 == min_s { a.2 } else { b.2 };
        let intersect_count = a.2 + b.2;
        let tail_count = if a.1 == max_e { a.2 } else { b.2 };

        if a.0 != b.0 {
            result.push(Range::new(min_s, max_s - 1, lead_count));
        }

        result.push(Range::new(max_s, min_e, intersect_count));

        if a.1 != b.1 {
            result.push(Range::new(min_e + 1, max_e, tail_count));
        }

        result
    }

    fn contains(&self, v: i128) -> bool {
        self.0 <= v && self.1 >= v
    }

    fn intersect_many(mut self, others: &[Range]) -> Vec<Range> {
        let mut result = vec![];

        let mut prev_opt = None;
        for other in others {
            if let Some(prev) = prev_opt {
                result.pop();
                self.0 = prev;
            }

            let next = self.intersect(*other);

            prev_opt = Some(next.last().unwrap().0);
            result.extend(next);
        }

        result
    }
}

#[derive(Debug, Default)]
struct RangeSet(BTreeMap<i128, Range>);

impl RangeSet {
    fn intersecting(&self, other: Range) -> Vec<Range> {
        let min_range = other.0;
        let max_range = other.1;
        self.0
            .range(..min_range)
            .next_back()
            .map(|(_, v)| *v)
            .filter(|v| v.contains(other.0))
            .into_iter()
            .chain(self.0.range(min_range..=max_range).map(|(_, v)| *v))
            .collect()
    }

    fn acc(&mut self, range: Range) {
        let intersecting = self.intersecting(range);

        if intersecting.is_empty() {
            self.0.insert(range.0, range);
        } else {
            let updates = range.intersect_many(&intersecting);

            intersecting.iter().for_each(|i| {
                self.0.remove(&i.0);
            });

            updates.into_iter().for_each(|new| {
                self.0.insert(new.0, new);
            });
        }
    }

    fn drain(&mut self) -> Vec<Range> {
        let result = self.0.iter().map(|(_, v)| *v).collect_vec();
        self.0.clear();
        result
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
                    pivot: pivot + 1,
                    left: Transform { shift: 0, scale: 1 },
                    right: transform,
                }
            } else {
                Self::Split {
                    pivot,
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
                if v >= *pivot {
                    right.eval(v)
                } else {
                    left.eval(v)
                }
            }
        }
    }

    fn eval_range(&self, i: Range) -> V3<Range> {
        match self {
            Self::Shift(s) => {
                V3::from_iter([Range::new(s.eval(i.0), s.eval(i.1), i.2)])
            }
            Self::Split { pivot, left, right } => {
                if i.0 >= *pivot {
                    V3::from_iter([Range::new(
                        right.eval(i.0),
                        right.eval(i.1),
                        i.2,
                    )])
                } else if i.1 < *pivot {
                    V3::from_iter([Range::new(
                        left.eval(i.0),
                        left.eval(i.1),
                        i.2,
                    )])
                } else {
                    V3::from_iter([
                        Range::new(left.eval(i.0), left.eval(pivot - 1), i.2),
                        Range::new(right.eval(*pivot), right.eval(i.1), i.2),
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
        map(preceded(tag("acc + "), i128), |v| Transform {
            shift: v,
            scale: 1,
        }),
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

    let mut ranges = RangeSet(BTreeMap::from_iter([(
        i64::MIN as i128,
        Range(i64::MIN as i128, i64::MAX as i128, 1),
    )]));

    for step in steps.into_iter() {
        let to_check = ranges.drain();

        to_check
            .into_iter()
            .flat_map(|range| step.eval_range(range))
            .for_each(|next| ranges.acc(next));
    }

    ranges.0.range(..=2026).next_back().map(|(_, v)| v.2)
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
