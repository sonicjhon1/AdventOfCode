use aoc2026::prelude::*;
use core::str::FromStr;
use derive_more::Display;
use rootcause::option_ext::OptionExt;

const INPUT: &str = include_str!("2026_08_input.txt");

fn main() -> Result<(), Report> {
    init_tracing();

    Solution::new(INPUT)?;

    Ok(())
}

#[derive(Clone, PartialEq, Eq, Debug, Hash, Display)]
#[display("Solution: [part_1: ({part_1}), part_2: ({part_2:?})]")]
pub struct Solution {
    pub part_1: String,
    pub part_2: String,
}

impl Solution {
    fn new(text_input: &str) -> Result<Self, Report> {
        debug!("\n---Input---\n{text_input}\n---EOF---");

        let mut solution = Self {
            part_1: String::default(),
            part_2: String::default(),
        };

        let graph = Parameters::from_str(text_input)?;

        solution.part_1 = Part1 { parameters: &graph }.solve();

        solution.part_2 = Part2 { parameters: &graph }.solve();

        info!("{solution}");

        return Ok(solution);
    }
}

#[derive(Clone, Debug, Default)]
struct Parameters {
    seed: String,
    password_start: u64,
    password_length: u64,
}

impl Parameters {
    fn calculate(&self, offset: u64) -> String {
        let seed = self.seed.as_bytes();
        let seed_len = seed.len() as u64;

        let password_start = self.password_start + offset - 1;

        (password_start..password_start + self.password_length)
            .map(|mut index| {
                while index >= seed_len {
                    let target = index - seed_len;

                    let mut low = 1u64;
                    let mut high = target + 1;

                    while low < high {
                        let mid = low + (high - low) / 2;
                        let length = u128::from(mid) * (u128::from(mid) + 1) / 2;

                        if length > u128::from(target) {
                            high = mid;
                        } else {
                            low = mid + 1;
                        }
                    }

                    let step = low;

                    let previous_length =
                        seed_len + (u128::from(step - 1) * u128::from(step) / 2) as u64;

                    index = previous_length + 2 * (step - 1) - index;
                }

                seed[index as usize] as char
            })
            .collect()
    }
}

impl FromStr for Parameters {
    type Err = Report;

    /// ```md
    /// Seed: abcde
    /// Password start: 60
    /// Password length: 8
    /// ```
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut parameter_seed = None;
        let mut parameter_password_start = None;
        let mut parameter_password_length = None;

        for (line_i, line) in value.lines().enumerate() {
            if line.is_empty() {
                continue;
            }

            match line.split(": ").collect::<Vec<_>>().as_slice() {
                ["Seed", value] => {
                    parameter_seed = Some(value.to_string());
                }
                ["Password start", value] => {
                    parameter_password_start = Some(value.parse().context(format!(
                        "Expected ({value}) to be parseable at line ({line_i})"
                    ))?);
                }
                ["Password length", value] => {
                    parameter_password_length = Some(value.parse().context(format!(
                        "Expected ({value}) to be parseable at line ({line_i})"
                    ))?);
                }
                _ => {
                    bail!("Unexpected line ({line}) at line ({line_i})")
                }
            }
        }

        return Ok(Self {
            seed: parameter_seed.context("Expected seed to be populated")?,
            password_start: parameter_password_start
                .context("Expected password_start to be populated")?,
            password_length: parameter_password_length
                .context("Expected password_length to be populated")?,
        });
    }
}

#[derive(Debug)]
struct Part1<'i> {
    parameters: &'i Parameters,
}

impl Part1<'_> {
    fn solve(self) -> String {
        debug!("{self:#?}");

        self.parameters.calculate(0)
    }
}

#[derive(Debug)]
struct Part2<'i> {
    parameters: &'i Parameters,
}

impl Part2<'_> {
    fn solve(self) -> String {
        debug!("{self:#?}");

        self.parameters.calculate(100000000000000)
    }
}

#[test]
fn part_1() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, &str)] = &[(
        "
Seed: abcde
Password start: 60
Password length: 8
",
        "dceacbed",
    )];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part1 {
                parameters: &Parameters::from_str(input)?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}

#[test]
fn part_2() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, &str)] = &[(
        "
Seed: abcde
Password start: 60
Password length: 8
",
        "edebcaac",
    )];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part2 {
                parameters: &Parameters::from_str(input)?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}
