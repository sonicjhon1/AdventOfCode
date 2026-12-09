use aoc2026::prelude::*;
use derive_more::{Deref, DerefMut, Display};
use std::collections::HashMap;

const INPUT_TEST: &str = include_str!("2026_02_input_test.txt");
const INPUT: &str = include_str!("2026_02_input.txt");

fn main() -> Result<(), Report> {
    init_tracing();

    {
        let solution = Solution::new(INPUT_TEST);
        let Solution { part_1, part_2 } = solution?;
        assert_eq!(part_1, 16);
        assert_eq!(part_2, 22);
    }

    Solution::new(INPUT)?;

    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Display)]
#[display("Solution: [part_1: ({part_1}), part_2: ({part_2})]")]
pub struct Solution {
    /// Robot travel distance
    pub part_1: u64,
    /// Optimized Program's travel distance
    pub part_2: u64,
}

impl Solution {
    fn new(text_input: &str) -> Result<Self, Report> {
        debug!("\n---Input---\n{text_input}\n---EOF---");

        let mut solution = Self {
            part_1: 0,
            part_2: 0,
        };

        let mut program = Program::new();

        for line in text_input.lines() {
            debug!("Line: {line}");

            program = Program::from(line);
        }

        debug!("program: ({program:#?})");

        solution.part_1 = Part1 { program: &program }.solve();
        solution.part_2 = Part2 { program: &program }.solve();

        info!("{solution}");

        return Ok(solution);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Display)]
pub struct Waypoint(pub char);

impl Waypoint {
    pub const WAYPOINTS: [Waypoint; 6] = [
        Waypoint('r'),
        Waypoint('o'),
        Waypoint('y'),
        Waypoint('g'),
        Waypoint('b'),
        Waypoint('v'),
    ];
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Deref, DerefMut)]
pub struct Program(pub Vec<Waypoint>);

impl Program {
    const fn new() -> Self { Self(Vec::new()) }

    fn travel_distance(&self) -> u64 {
        let mut travel_distance = 0;

        let mut waypoints_cycle = Waypoint::WAYPOINTS.iter().cycle();

        let _ = waypoints_cycle.next();
        for waypoint_target in &self.0 {
            for waypoint in &mut waypoints_cycle {
                travel_distance += 1;

                if waypoint == waypoint_target {
                    break;
                }
            }
        }

        travel_distance
    }
}

impl From<&str> for Program {
    fn from(value: &str) -> Self { Self(value.chars().map(Waypoint).collect()) }
}

pub struct Part1<'p> {
    pub program: &'p Program,
}

impl Part1<'_> {
    fn solve(self) -> u64 { return self.program.travel_distance() }
}

pub struct Part2<'p> {
    pub program: &'p Program,
}

impl Part2<'_> {
    fn solve(self) -> u64 {
        let waypoints_furthest_lut = {
            let mut lut = HashMap::new();

            for (i, waypoint) in Waypoint::WAYPOINTS.into_iter().enumerate() {
                let waypoints = (0..6)
                    .map(|offset| Waypoint::WAYPOINTS[(i + 6 - offset) % 6])
                    .collect::<Vec<_>>();

                lut.insert(waypoint, waypoints);
            }

            lut
        };

        debug!("lut ({waypoints_furthest_lut:#?})");

        let mut waypoints_cycle = Waypoint::WAYPOINTS.iter().cycle();

        let _ = waypoints_cycle.next();

        let program_optimized = {
            let mut program_map = HashMap::new();

            for waypoint in self.program.iter() {
                *program_map.entry(waypoint).or_insert(0u16) += 1;
            }

            {
                let mut program = Program::new();

                let mut waypoint = Waypoint::WAYPOINTS
                    .iter()
                    .find(|w| self.program.contains(w))
                    .expect("Program should contain waypoints from WAYPOINTS");

                {
                    let waypoint_count = program_map
                        .remove(&waypoint)
                        .expect("waypoint should exist");

                    program.extend([waypoint].repeat(waypoint_count.into()));
                }

                while !program_map.is_empty() {
                    for waypoint_furthest in waypoints_furthest_lut
                        .get(waypoint)
                        .expect("LUT should contain all waypoints")
                    {
                        if let Some(waypoint_furthest_count) = program_map.remove(waypoint_furthest)
                        {
                            waypoint = waypoint_furthest;
                            program.extend([waypoint].repeat(waypoint_furthest_count.into()));
                        }
                    }
                }

                program
            }
        };

        debug!("program_optimized ({program_optimized:?})");

        return program_optimized.travel_distance();
    }
}
