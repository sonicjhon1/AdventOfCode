use aoc2026::prelude::*;
use core::str::FromStr;
use derive_more::{Deref, DerefMut, Display};
use glam::USizeVec2;

const INPUT: &str = include_str!("2026_09_input.txt");

fn main() -> Result<(), Report> {
    init_tracing();

    Solution::new(INPUT)?;

    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Display)]
#[display("Solution: [part_1: ({part_1}), part_2: ({part_2})]")]
pub struct Solution {
    /// Microseconds needed to print a partially repaired mainboard
    pub part_1: u64,
    pub part_2: u64,
}

impl Solution {
    fn new(text_input: &str) -> Result<Self, Report> {
        debug!("\n---Input---\n{text_input}\n---EOF---");

        let mut solution = Self {
            part_1: 0,
            part_2: 0,
        };

        let mainboard = Mainboard::from_str(text_input)?;

        solution.part_1 = Part1 {
            mainboard: &mainboard,
        }
        .solve();

        solution.part_2 = Part2 {
            mainboard: &mainboard,
        }
        .solve();

        info!("{solution}");

        return Ok(solution);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Display)]
enum Tile {
    #[display("#")]
    Obstruction,
    #[display(".")]
    TraceDamaged,
    #[display("|")]
    TraceVertical,
    #[display("-")]
    TraceHorizontal,
    #[display("F")]
    TraceCornerBR,
    #[display("7")]
    TraceCornerBL,
    #[display("L")]
    TraceCornerTR,
    #[display("J")]
    TraceCornerTL,
}

impl Tile {
    fn microseconds(&self) -> u64 {
        match self {
            Tile::Obstruction => 0,
            Tile::TraceDamaged => 0,
            Tile::TraceVertical => 2,
            Tile::TraceHorizontal => 3,
            Tile::TraceCornerBR => 5,
            Tile::TraceCornerBL => 7,
            Tile::TraceCornerTR => 11,
            Tile::TraceCornerTL => 13,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = Report;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::TraceDamaged),
            '|' => Ok(Self::TraceVertical),
            '-' => Ok(Self::TraceHorizontal),
            'F' => Ok(Self::TraceCornerBR),
            '7' => Ok(Self::TraceCornerBL),
            'L' => Ok(Self::TraceCornerTR),
            'J' => Ok(Self::TraceCornerTL),
            _ => bail!("Unknown character ({value})"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Deref, DerefMut)]
struct Mainboard(pub GridMap<Tile>);

impl Mainboard {
    fn microseconds(&self) -> u64 {
        let mut duration = 0;

        for (y, row) in self.rows().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                let base_cost = tile.microseconds();
                let y_cost = y as u64 + 1;
                let x_cost = (x as u64 + 1) * 1000;

                duration += base_cost + y_cost + x_cost;
            }
        }

        return duration;
    }
}

impl FromStr for Mainboard {
    type Err = Report;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        return Ok(Self(GridMap::try_from_input(value)?));
    }
}

#[derive(Debug)]
struct Part1<'p> {
    mainboard: &'p Mainboard,
}

impl Part1<'_> {
    fn solve(self) -> u64 {
        debug!("{self:#?}");
        debug!("Mainboard Grid ({})", self.mainboard.0);

        let mut mainboard_repaired = self.mainboard.clone();

        [
            (USizeVec2 { x: 0, y: 0 }, Tile::TraceCornerBR),
            (
                USizeVec2 {
                    x: mainboard_repaired.width - 1,
                    y: 0,
                },
                Tile::TraceCornerBL,
            ),
            (
                USizeVec2 {
                    x: 0,
                    y: mainboard_repaired.height - 1,
                },
                Tile::TraceCornerTR,
            ),
            (
                USizeVec2 {
                    x: mainboard_repaired.width - 1,
                    y: mainboard_repaired.height - 1,
                },
                Tile::TraceCornerTL,
            ),
        ]
        .iter()
        .for_each(|(position, tile_replace)| {
            let tile = mainboard_repaired
                .0
                .get_mut(position)
                .expect("Position should exist");

            assert_eq!(*tile, Tile::TraceDamaged);

            *tile = *tile_replace;
        });

        for (position_y, row) in mainboard_repaired.clone().rows().enumerate() {
            for tile in row.iter() {}
        }

        debug!("Mainboard Grid Repaired ({})", mainboard_repaired.0);

        mainboard_repaired.microseconds()
    }
}

#[derive(Debug)]
struct Part2<'p> {
    mainboard: &'p Mainboard,
}

impl Part2<'_> {
    fn solve(self) -> u64 {
        warn!("Not implemented yet!");

        0
    }
}

#[test]
fn part_1() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, u64)] = &[
        (
            "
...#..
......
F...F.
L..7..
......
...#..
",
            290521,
        ),
        (
            "
F-7
|#|
L-J
",
            50104,
        ),
        (
            "
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
",
            1853455,
        ),
    ];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part1 {
                mainboard: &Mainboard::from_str(input)?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}

#[test]
fn part_2() -> Result<(), Report> { Ok(()) }
