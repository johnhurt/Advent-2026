use std::collections::HashSet;

use advent_of_code::ws;
use itertools::Itertools;
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::i64,
    combinator::{iterator, map},
    sequence::{delimited, preceded},
    IResult, Parser,
};
advent_of_code::solution!(5);

#[derive(Debug)]
enum B {
    Val(i64),
    Mul(i64),
    Div(i64),
    Replace(i64, i64),
    Oct,
    Bksp,
}

fn to_oct(mut v: i64) -> i64 {
    let mut r = 0;
    let mut p = 1;
    while v > 0 {
        let n = v % 8;
        r += p * n;
        p *= 10;
        v /= 8;
    }
    r
}

fn replace(mut c: i64, a: i64, b: i64) -> i64 {
    let mut r = 0;
    let mut p = 1;

    if c == 0 && a == 0 {
        return b;
    }

    while c > 0 {
        let n = c % 10;
        r += p * if n == a { b } else { n };
        p *= 10;
        c /= 10;
    }
    r
}

impl B {
    fn eval(&self, c: i64) -> i64 {
        match self {
            B::Val(v) => c * 10 + v,
            B::Mul(v) => c * v,
            B::Div(v) => c / v,
            B::Oct => to_oct(c),
            B::Replace(a, b) => replace(c, *a, *b),
            B::Bksp => c / 10,
        }
    }

    fn safe_eval(&self, c: i64) -> i64 {
        let r = self.eval(c);
        if r > 9999 {
            c
        } else {
            r
        }
    }
}

fn parse_button(input: &str) -> IResult<&'_ str, B> {
    ws(delimited(
        tag("["),
        alt((
            // Not to self. Nom doesn't back track, so parsing vals first
            // causes parsing to fail siltently for everything after 🤦
            map((i64, tag("->"), i64), |(a, _, b)| {
                debug_assert!(a < 10);
                debug_assert!(b < 10);
                B::Replace(a, b)
            }),
            map(tag("oct"), |_| B::Oct),
            map(tag("bksp"), |_| B::Bksp),
            map(i64, |v| {
                debug_assert!(v < 10);
                B::Val(v)
            }),
            map(preceded(tag("*"), i64), |v| B::Mul(v)),
            map(preceded(tag("/"), i64), |v| B::Div(v)),
        )),
        tag("]"),
    ))
    .parse(input)
}

fn buttons(input: &str) -> Vec<B> {
    iterator(input, parse_button).collect()
}

fn one_step(buttons: &[B], inputs: &HashSet<i64>) -> Vec<i64> {
    inputs
        .into_iter()
        .cartesian_product(buttons)
        .map(|(i, b)| b.safe_eval(*i))
        .collect()
}

pub fn part_one(input: &str) -> Option<i64> {
    let buttons = buttons(input);
    let mut results = HashSet::from_iter([0]);

    for _ in 0..3 {
        results.extend(one_step(&buttons, &results));
    }

    Some(results.into_iter().sum())
}

pub fn part_two(input: &str) -> Option<i64> {
    let buttons = buttons(input);
    let mut results = HashSet::from_iter([0]);
    let mut new = results.clone();

    while !new.is_empty() {
        new.clear();
        new.extend(
            one_step(&buttons, &results)
                .into_iter()
                .filter(|v| results.insert(*v)),
        );
    }

    Some(results.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oct() {
        assert_eq!(173, to_oct(123))
    }

    #[test]
    fn test_replace() {
        assert_eq!(replace(30385243, 3, 5), 50585245)
    }

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
