use aoc2026::prelude::*;
use core::str::FromStr;
use derive_more::{Deref, DerefMut, Display};
use itertools::Itertools;

const INPUT: &str = include_str!("2026_04_input.txt");

fn main() -> Result<(), Report> {
    init_tracing();

    Solution::new(INPUT)?;

    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Display)]
#[display("Solution: [part_1: ({part_1}), part_2: ({part_2})]")]
pub struct Solution {
    /// Minimum instructions needed to replicate the Barcodes
    pub part_1: u64,
    /// Minimum instructions needed to replicate the Barcode (concatenated)
    pub part_2: u64,
}

impl Solution {
    fn new(text_input: &str) -> Result<Self, Report> {
        debug!("\n---Input---\n{text_input}\n---EOF---");

        let mut solution = Self {
            part_1: 0,
            part_2: 0,
        };

        let barcodes = text_input
            .lines()
            .map(Barcode::try_from)
            .collect::<Result<Vec<_>, Report>>()?;

        solution.part_1 = Part1 {
            barcodes: &barcodes,
        }
        .solve();

        solution.part_2 = Part2 {
            barcode: &Barcode(barcodes.into_iter().flat_map(|b| b.0).collect()),
        }
        .solve();

        info!("{solution}");

        return Ok(solution);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Display)]
pub enum Color {
    #[display("r")]
    Red,
    #[display("o")]
    Orange,
    #[display("y")]
    Yellow,
    #[display("g")]
    Green,
    #[display("b")]
    Blue,
    #[display("v")]
    Violet,
    #[display("?")]
    Any,
}

impl TryFrom<char> for Color {
    type Error = Report;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Any),
            _ => bail!("Unknown character ({value})"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Deref, DerefMut)]
pub struct Barcode(pub Vec<Color>);

impl TryFrom<String> for Barcode {
    type Error = Report;

    fn try_from(value: String) -> Result<Self, Self::Error> { Self::from_str(&value) }
}

impl TryFrom<&str> for Barcode {
    type Error = Report;

    fn try_from(value: &str) -> Result<Self, Self::Error> { Self::from_str(value) }
}

impl FromStr for Barcode {
    type Err = Report;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        return Ok(Self(
            value
                .chars()
                .map(Color::try_from)
                .collect::<Result<_, Report>>()?,
        ));
    }
}

#[derive(Debug)]
pub struct Part1<'p> {
    pub barcodes: &'p [Barcode],
}

impl Part1<'_> {
    fn solve(self) -> u64 {
        debug!("{self:#?}");

        let mut instruction_count = 0;

        for barcode in self.barcodes {
            instruction_count += (1..=barcode.len())
                .find(|&length| {
                    (0..length).all(|color_i| {
                        barcode[color_i..]
                            .iter()
                            .step_by(length)
                            .filter(|color| color != &&Color::Any)
                            .all_equal()
                    })
                })
                .unwrap_or(barcode.len()) as u64;
        }

        instruction_count
    }
}

#[derive(Debug)]
pub struct Part2<'p> {
    pub barcode: &'p Barcode,
}

impl Part2<'_> {
    fn solve(self) -> u64 {
        Part1 {
            barcodes: std::slice::from_ref(self.barcode),
        }
        .solve()
    }
}

#[test]
fn part_1() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, u64)] = &[
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
        (
            "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
",
            16,
        ),
    ];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part1 {
                barcodes: &input
                    .lines()
                    .map(Barcode::try_from)
                    .collect::<Result<Vec<_>, Report>>()?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}

#[test]
fn part_2() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, u64)] = &[(
        "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
",
        16,
    )];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part2 {
                barcode: &Barcode(
                    input
                        .lines()
                        .map(Barcode::try_from)
                        .collect::<Result<Vec<_>, Report>>()?
                        .into_iter()
                        .flat_map(|b| b.0)
                        .collect()
                )
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}
