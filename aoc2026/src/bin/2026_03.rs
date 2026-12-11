use aoc2026::prelude::*;
use core::str::FromStr;
use derive_more::{Deref, DerefMut, Display};
use glam::USizeVec2;

const INPUT: &str = include_str!("2026_03_input.txt");

fn main() -> Result<(), Report> {
    init_tracing();

    Solution::new(INPUT)?;

    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Display)]
#[display("Solution: [part_1: ({part_1}), part_2: ({part_2})]")]
pub struct Solution {
    // Squares of trees in the forest
    pub part_1: u64,
    // Squares (including rotated) of trees in the forest
    pub part_2: u64,
}

impl Solution {
    fn new(text_input: &str) -> Result<Self, Report> {
        debug!("\n---Input---\n{text_input}\n---EOF---");

        let mut solution = Self {
            part_1: 0,
            part_2: 0,
        };

        let forest = Forest::try_from(text_input)?;
        debug!("forest: ({forest:#?})");

        solution.part_1 = Part1 { forest: &forest }.solve();
        solution.part_2 = Part2 { forest: &forest }.solve();

        info!("{solution}");

        return Ok(solution);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Display)]
pub enum Point {
    #[display("#")]
    Tree,
    #[display(".")]
    Ground,
}

impl TryFrom<char> for Point {
    type Error = Report;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Tree),
            '.' => Ok(Self::Ground),
            _ => bail!("Unknown character"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Deref, DerefMut)]
pub struct Forest(GridMap<Point>);

impl TryFrom<&str> for Forest {
    type Error = Report;

    fn try_from(value: &str) -> Result<Self, Self::Error> { Self::from_str(value) }
}

impl FromStr for Forest {
    type Err = Report;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        return Ok(Self(GridMap::try_from_input(value)?));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Square {
    pub top_left: USizeVec2,
    pub top_right: USizeVec2,
    pub bottom_left: USizeVec2,
    pub bottom_right: USizeVec2,
}

impl Square {
    /// Creates an axis-aligned square.
    pub const fn from_top_left(top_left: USizeVec2, size: usize) -> Self {
        Self {
            top_left: USizeVec2 {
                x: top_left.x,
                y: top_left.y,
            },
            top_right: USizeVec2 {
                x: top_left.x + size,
                y: top_left.y,
            },
            bottom_left: USizeVec2 {
                x: top_left.x,
                y: top_left.y + size,
            },
            bottom_right: USizeVec2 {
                x: top_left.x + size,
                y: top_left.y + size,
            },
        }
    }

    /// Creates a rotated square.
    pub const fn from_diagonal(
        (diagonal_top_left_x, diagonal_top_left_y): (usize, usize),
        distance_x: usize,
        distance_y: usize,
    ) -> Self {
        Self {
            top_left: USizeVec2 {
                x: diagonal_top_left_x,
                y: diagonal_top_left_y,
            },
            top_right: USizeVec2 {
                x: diagonal_top_left_x + distance_x,
                y: diagonal_top_left_y + distance_y,
            },
            bottom_left: USizeVec2 {
                x: diagonal_top_left_x - distance_y,
                y: diagonal_top_left_y + distance_x,
            },
            bottom_right: USizeVec2 {
                x: diagonal_top_left_x + distance_x - distance_y,
                y: diagonal_top_left_y + distance_y + distance_x,
            },
        }
    }
}

#[derive(Debug)]
pub struct Part1<'p> {
    pub forest: &'p GridMap<Point>,
}

impl Part1<'_> {
    fn solve(self) -> u64 {
        debug!("{self:#?}");

        let mut square_count = 0;

        for (point_i, point) in self
            .forest
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, p)| p == &&Point::Tree)
        {
            debug!("point_i ({point_i}); point ({point:?})");

            let position_tl = self.forest.index_to_local_position(point_i);

            let length_maximum =
                (self.forest.width - position_tl.x).min(self.forest.height - position_tl.y);

            for length in 1..length_maximum {
                let square = Square::from_top_left(position_tl, length);

                debug!(
                    "position_tl ({position_tl}); length_maximum ({length_maximum}); length ({length}); square ({square:?})"
                );

                if [square.top_right, square.bottom_left, square.bottom_right]
                    .into_iter()
                    .all(|position| self.forest.get(&position) == Some(&Point::Tree))
                {
                    square_count += 1;
                    debug!("squares ({square_count})")
                }
            }
        }

        square_count
    }
}

#[derive(Debug)]
pub struct Part2<'p> {
    pub forest: &'p GridMap<Point>,
}

impl Part2<'_> {
    fn solve(self) -> u64 {
        debug!("{self:#?}");

        let mut square_count = 0;

        for (point_i, point) in self
            .forest
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, p)| p == &&Point::Tree)
        {
            debug!("point_i ({point_i}); point ({point:?})");

            let position_tl = self.forest.index_to_local_position(point_i);

            let length_maximum =
                (self.forest.width - position_tl.x).min(self.forest.height - position_tl.y);

            for length in 1..length_maximum {
                for rotation_offset in 0..=position_tl.x {
                    let square = Square::from_diagonal(
                        (position_tl.x, position_tl.y),
                        length,
                        rotation_offset,
                    );

                    debug!(
                        "position_tl ({position_tl}); length ({length}); rotation_offset ({rotation_offset}); square ({square:?})"
                    );

                    if [square.top_right, square.bottom_left, square.bottom_right]
                        .into_iter()
                        .all(|position| self.forest.get(&position) == Some(&Point::Tree))
                    {
                        square_count += 1;
                        debug!("squares ({square_count})")
                    }
                }
            }
        }

        square_count
    }
}

#[test]
fn part_1() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, u64)] = &[
        (
            "
#...#
.....
.....
.....
#...#
",
            1,
        ),
        (
            "
.#..#
.....
.....
.#..#
.....
",
            1,
        ),
        (
            "
.....
.....
.##..
.##..
.....
",
            1,
        ),
        (
            "
#.###
.##.#
##.##
.#.#.
.##.#
",
            1,
        ),
        (
            "
#..#
.##.
.##.
#..#",
            2,
        ),
        (
            "
#...#
.....
..#.#
.....
#.#.#",
            2,
        ),
        (
            "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        ),
        (
            "
.##..
.##.#
.....
#.##.
..##.",
            2,
        ),
        (
            "
#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        ),
        (
            "
#####
#####
#####
#####
#####",
            30,
        ),
    ];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        let forest = Forest::try_from(*input)?;

        assert_eq!(Part1 { forest: &forest }.solve(), *input_expects);
    }

    Ok(())
}

#[test]
fn part_2() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, u64)] = &[
        (
            "
#...#
.....
.....
.....
#...#
",
            1,
        ),
        (
            "
.#...
....#
.....
#....
...#.
",
            1,
        ),
        (
            "
..#..
.....
#...#
.....
..#..
",
            1,
        ),
        (
            "
....#..
.......
#......
.......
......#
.......
..#....
",
            1,
        ),
        (
            "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
            6,
        ),
        (
            "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
            6,
        ),
        (
            "
#.###
.##.#
##.##
.#.#.
.##.#
",
            5,
        ),
        (
            "
#######
#######
#######
#######
#######
#######
#######
",
            196,
        ),
    ];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        let forest = Forest::try_from(*input)?;

        assert_eq!(Part2 { forest: &forest }.solve(), *input_expects);
    }

    Ok(())
}
