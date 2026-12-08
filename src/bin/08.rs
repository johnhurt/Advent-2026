use itertools::Itertools;

advent_of_code::solution!(8);

struct Setup {
    seed: String,
    start: usize,
    len: usize,
}

impl Setup {
    fn parse(input: &str) -> Self {
        let lines = input.lines().collect_vec();
        Setup {
            seed: lines[0].split(" ").last().unwrap().trim().into(),
            start: lines[1]
                .split(" ")
                .last()
                .unwrap()
                .trim()
                .parse::<usize>()
                .unwrap()
                - 1,
            len: lines[2].split(" ").last().unwrap().trim().parse().unwrap(),
        }
    }

    fn calc_full(&self, min: usize) -> String {
        let mut result = String::with_capacity(min);

        result.push_str(&self.seed);

        (0..)
            .take_while(|i| {
                (*i..=(2 * i)).rev().for_each(|j| {
                    result.push(result.as_bytes()[j as usize] as char)
                });
                result.len() < min
            })
            .count();

        result
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let s = Setup::parse(input);
    let min = s.start + s.len;
    let result = s.calc_full(min);

    Some(result[s.start..(s.start + s.len)].to_owned())
}

fn prev_triangle_number(i: usize) -> (usize, usize) {
    let n = ((((i as f64) * 8. + 1.).sqrt() - 1.) / 2.) as usize;
    (n, (n * (n + 1)) / 2)
}

fn reduced_triangle_index(i: usize) -> usize {
    let (r, t) = prev_triangle_number(i);
    let c = r - (i - t);
    r + c
}

fn eval(seed: &str, known: &str, mut i: usize) -> char {
    while i >= known.len() {
        i -= seed.len();
        i = reduced_triangle_index(i);
    }

    known.as_bytes()[i] as char
}

pub fn part_two(input: &str) -> Option<String> {
    let s = Setup::parse(input);
    let min = (s.seed.len() + 2) * (s.seed.len() + 1) / 2;
    let known = s.calc_full(min);

    Some(
        (0..s.len)
            .map(|i| i + s.start + 100000000000000)
            .map(|j| eval(&s.seed, &known, j))
            .join(""),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rti() {
        assert_eq!(reduced_triangle_index(6), 6);
        assert_eq!(reduced_triangle_index(20), 5);
        assert_eq!(reduced_triangle_index(10), 8);
    }

    #[test]
    fn test_part_one() {
        let result =
            part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("dceacbed")));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("edebcaac")));
    }
}
