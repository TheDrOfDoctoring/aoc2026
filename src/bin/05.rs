use advent_of_code::*;
use itertools::Itertools;
use std::{collections::HashSet, iter::repeat_n};

use crate::Button::*;

advent_of_code::solution!(5);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Button {
    Num(i64),
    Mult(i64),
    Divide(i64),
    Replace(i64, i64),
    Oct(),
    Bksp(),
}

impl Button {
    pub fn try_apply_to(&self, input: i64) -> i64 {
        let result = self.apply_to(input);
        if digits(result) > 4 {
            return input;
        }
        result
    }

    pub fn apply_to(&self, input: i64) -> i64 {
        match self {
            Num(a) => {
                if input == 0 {
                    return *a;
                }
                input * 10 + a
            }
            Mult(a) => a * input,
            Divide(a) => input / a,
            Replace(a, b) => replace(*a, *b, input),
            Oct() => to_octal(input),
            Bksp() => input / 10,
        }
    }
}

fn parse(input: &str) -> Option<Button> {
    let str: String = input.replace(['[', ']'], "");
    match str.chars().next() {
        Some('*') => str
            .chars()
            .nth(1)
            .and_then(|x| x.to_digit(10).map(|i| Mult(i as i64))),
        Some('/') => str
            .chars()
            .nth(1)
            .and_then(|x| x.to_digit(10).map(|i| Divide(i as i64))),
        Some('o') => Some(Oct()),
        Some('b') => Some(Bksp()),
        Some(i) => match str.chars().nth(3) {
            Some(j) => i
                .to_digit(10)
                .map(|x| Replace(x as i64, j.to_digit(10).unwrap_or(x) as i64)),
            None => i.to_digit(10).map(|x| Num(x as i64)),
        },
        None => None,
    }
}

fn parse_line(input: &str) -> Vec<Button> {
    input.split(' ').flat_map(parse).collect()
}

fn combinations(buttons: Vec<Button>, combinations: usize) -> Vec<Vec<Button>> {
    let mut v = vec![];
    for i in 0..=(combinations) {
        v.append(
            &mut repeat_n(buttons.iter().cloned(), i)
                .multi_cartesian_product()
                .map(|p| p.iter().cloned().collect_vec())
                .collect_vec(),
        );
    }
    v
}

fn all_distinct(buttons: Vec<Vec<Button>>) -> HashSet<i64> {
    buttons
        .iter()
        .map(|b| {
            b.iter()
                .fold(0, |input: i64, button: &Button| button.try_apply_to(input))
        })
        .collect()
}

fn all_combinations(buttons: Vec<Button>) -> HashSet<i64> {
    let mut located: HashSet<i64> = buttons.iter().map(|b| b.try_apply_to(0)).collect();
    loop {
        let new: HashSet<i64> = located
            .iter()
            .flat_map(|n| buttons.iter().map(|b| b.try_apply_to(*n)))
            .collect();
        if new.len() == located.len() {
            break;
        }
        located.extend(new);
    }
    located
}

pub fn part_one(input: &str) -> Option<u64> {
    let result: i64 = all_distinct(combinations(parse_line(input), 3))
        .into_iter()
        .sum();
    Some(result as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let result: i64 = all_combinations(parse_line(input)).into_iter().sum();
    Some(result as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]

    fn test() {
        assert_eq!(808, Replace(1, 8).apply_to(101));
        assert_eq!(8, Replace(0, 8).apply_to(0));
        assert_eq!(9, Replace(0, 6).apply_to(9));
        assert_eq!(173, Oct().apply_to(123));
        assert_eq!(255, Oct().apply_to(173));
        assert_eq!(13, Oct().apply_to(11));
        assert_eq!(0, Oct().apply_to(0));
        assert_eq!(2, Bksp().apply_to(26));
        assert_eq!(0, Bksp().apply_to(2));
        assert_eq!(0, Bksp().apply_to(0));
        assert_eq!(3, Num(3).apply_to(0));
        assert_eq!(34, Num(4).apply_to(3));
        assert_eq!(16, Divide(7).apply_to(118));
        assert_eq!(2, Divide(7).apply_to(16));
    }
    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
