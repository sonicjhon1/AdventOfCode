use aoc2026::prelude::*;
use core::str::FromStr;
use derive_more::{Deref, DerefMut, Display};
use rootcause::option_ext::OptionExt;
use std::collections::HashSet;

const INPUT: &str = include_str!("2026_05_input.txt");

fn main() -> Result<(), Report> {
    init_tracing();

    Solution::new(INPUT)?;

    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Display)]
#[display("Solution: [part_1: ({part_1}), part_2: ({part_2})]")]
pub struct Solution {
    /// Sum of every number reachable in at most three button presses
    pub part_1: u64,
    /// Sum of every number (atmost four digits) reachable in any button presses
    pub part_2: u64,
}

impl Solution {
    fn new(text_input: &str) -> Result<Self, Report> {
        debug!("\n---Input---\n{text_input}\n---EOF---");

        let mut solution = Self {
            part_1: 0,
            part_2: 0,
        };

        let buttons = Buttons::from_str(text_input)?;

        solution.part_1 = Part1 { buttons: &buttons }.solve();

        solution.part_2 = Part2 { buttons: &buttons }.solve();

        info!("{solution}");

        return Ok(solution);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Display)]
enum Button {
    #[display("[{_0}]")]
    Append(u64),
    #[display("[*{_0}]")]
    Multiply(u64),
    #[display("[/{_0}]")]
    Divide(u64),
    #[display("[{_0}->{_1}]")]
    Replace(u64, u64),
    #[display("[oct]")]
    Octal,
    #[display("[bksp]")]
    Backspace,
}

impl Button {
    const fn calculate(&self, lhs: u64) -> u64 {
        match *self {
            Button::Append(rhs) => {
                if lhs == 0 {
                    return rhs;
                }

                if rhs == 0 {
                    return lhs * 10;
                }

                return lhs * 10u64.pow(rhs.ilog10() + 1) + rhs;
            }
            Button::Multiply(rhs) => return lhs * rhs,
            Button::Divide(rhs) => return lhs / rhs,
            Button::Replace(from, to) => {
                const fn digit_len(n: u64) -> u32 { if n == 0 { 1 } else { n.ilog10() + 1 } }

                let from_len = digit_len(from);
                let to_len = digit_len(to);

                let mut lhs_remaining_len = digit_len(lhs);
                let mut output = 0u64;

                while lhs_remaining_len > 0 {
                    let matches_len = lhs_remaining_len >= from_len
                        && lhs / 10u64.pow(lhs_remaining_len - from_len) % 10u64.pow(from_len)
                            == from;

                    let (value, value_width, consumed) = if matches_len {
                        (to, to_len, from_len)
                    } else {
                        (lhs / 10u64.pow(lhs_remaining_len - 1) % 10, 1, 1)
                    };

                    output = output * 10u64.pow(value_width) + value;
                    lhs_remaining_len -= consumed;
                }

                output
            }
            Button::Octal => {
                let mut remaining = lhs;
                let mut place_value = 1u64;
                let mut result = 0u64;

                while remaining > 0 {
                    result += remaining % 8 * place_value;
                    place_value *= 10;
                    remaining /= 8;
                }

                result
            }
            Button::Backspace => return lhs / 10,
        }
    }
}

impl FromStr for Button {
    type Err = Report;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        assert_eq!(value.split_ascii_whitespace().count(), 1);

        let value = value.strip_prefix('[').context("Expected [ at the start")?;
        let value = value.strip_suffix(']').context("Expected ] at the end")?;

        match value {
            _ if let Ok(value) = value.parse() => {
                return Ok(Self::Append(value));
            }

            _ if let Some(value) = value.strip_prefix('*') => {
                return Ok(Self::Multiply(value.parse()?));
            }

            _ if let Some(value) = value.strip_prefix('/') => {
                return Ok(Self::Divide(value.parse()?));
            }

            _ if let Some((value_from, value_to)) = value.split_once("->") => {
                return Ok(Self::Replace(value_from.parse()?, value_to.parse()?));
            }
            "oct" => return Ok(Self::Octal),
            "bksp" => return Ok(Self::Backspace),
            _ => bail!("Unknown operation ({value})"),
        }
    }
}

const _TEST_BUTTON_CALCULATE: () = const {
    assert!(Button::Append(3).calculate(0) == 3);
    assert!(Button::Multiply(11).calculate(0) == 0);
    assert!(Button::Multiply(11).calculate(123) == 1353);
    assert!(Button::Divide(7).calculate(118) == 16);
    assert!(Button::Divide(7).calculate(16) == 2);
    assert!(Button::Replace(1, 8).calculate(101) == 808);
    assert!(Button::Replace(0, 8).calculate(0) == 8);
    assert!(Button::Octal.calculate(123) == 173);
    assert!(Button::Octal.calculate(173) == 255);
    assert!(Button::Backspace.calculate(26) == 2);
    assert!(Button::Backspace.calculate(6) == 0);
};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Deref, DerefMut)]
struct Buttons(pub Vec<Button>);

impl FromStr for Buttons {
    type Err = Report;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        return Ok(Self(
            value
                .split_ascii_whitespace()
                .map(Button::from_str)
                .collect::<Result<_, Report>>()?,
        ));
    }
}

#[derive(Debug)]
struct Part1<'i> {
    buttons: &'i Buttons,
}

impl Part1<'_> {
    fn solve(self) -> u64 {
        debug!("{self:#?}");

        let mut numbers_set = HashSet::from([0u64]);
        let mut numbers_frontier = vec![0u64];

        for _ in 0..3 {
            let mut numbers_frontier_next = Vec::new();

            for &number in numbers_frontier.iter() {
                for button in self.buttons.iter() {
                    let number_next = button.calculate(number);

                    if numbers_set.insert(number_next) {
                        numbers_frontier_next.push(number_next);
                    }
                }
            }

            numbers_frontier = numbers_frontier_next;
        }

        numbers_set.into_iter().sum()
    }
}

#[derive(Debug)]
struct Part2<'i> {
    buttons: &'i Buttons,
}

impl Part2<'_> {
    fn solve(self) -> u64 {
        debug!("{self:#?}");

        let mut numbers_set = HashSet::from([0u64]);
        let mut numbers_stack = vec![0u64];

        while let Some(number) = numbers_stack.pop() {
            for button in self.buttons.iter() {
                let number_next = button.calculate(number);

                if number_next <= 9999 && numbers_set.insert(number_next) {
                    numbers_stack.push(number_next);
                }
            }
        }

        numbers_set.into_iter().sum()
    }
}

#[test]
fn part_1() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, u64)] = &[("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part1 {
                buttons: &Buttons::from_str(input)?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}

#[test]
fn part_2() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, u64)] = &[("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part2 {
                buttons: &Buttons::from_str(input)?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}
