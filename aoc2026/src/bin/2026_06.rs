use aoc2026::prelude::*;
use core::str::FromStr;
use derive_more::{Deref, DerefMut, Display};
use rootcause::option_ext::OptionExt;
use std::collections::{BTreeSet, HashMap, HashSet};

const INPUT: &str = include_str!("2026_06_input.txt");

fn main() -> Result<(), Report> {
    init_tracing();

    Solution::new(INPUT)?;

    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Display)]
#[display("Solution: [part_1: ({part_1}), part_2: ({part_2:?})]")]
pub struct Solution {
    pub part_1: u64,
    pub part_2: (i64, i64),
}

impl Solution {
    fn new(text_input: &str) -> Result<Self, Report> {
        debug!("\n---Input---\n{text_input}\n---EOF---");

        let mut solution = Self {
            part_1: 0,
            part_2: (0, 0),
        };

        let buttons = LightGraph::from_str(text_input)?;

        solution.part_1 = Part1 {
            lightning_system: &buttons,
        }
        .solve();

        solution.part_2 = Part2 {
            lightning_system: &buttons,
            predefined_lights: HashMap::from([
                (LightId(1), (47, 30)),
                (LightId(2), (29, 59)),
                (LightId(3), (56, 35)),
            ]),
            target_id: LightId(2026),
        }
        .solve();

        info!("{solution}");

        return Ok(solution);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Display, Deref, DerefMut)]
struct LightId(u64);

#[derive(Clone, Debug, Default)]
struct LightGraph {
    graph: HashMap<LightId, BTreeSet<LightId>>,
}

impl LightGraph {
    fn find_corner(&self) -> Option<&LightId> {
        self.graph
            .iter()
            .find(|(_, l_connections)| l_connections.len() == 2)
            .map(|(id, _)| id)
    }

    fn get_neighbours(&self, id: &LightId) -> Option<&BTreeSet<LightId>> { self.graph.get(id) }

    /// Lights wired to both `a` and `b`.
    fn get_common<'a>(
        &'a self,
        light_a_id: &LightId,
        light_b_id: &LightId,
    ) -> impl Iterator<Item = &'a LightId> + use<'a> {
        self.get_neighbours(light_a_id)
            .zip(self.get_neighbours(light_b_id))
            .into_iter()
            .flat_map(|(a, b)| a.intersection(b))
    }

    /// Next light diagonally away from `previous_diagonal_id`.
    fn diagonal_step(
        &self,
        current_id: &LightId,
        previous_diagonal_id: Option<&LightId>,
    ) -> Option<&LightId> {
        let previous_neighbours = previous_diagonal_id.map(|id| {
            self.get_neighbours(id)
                .expect("Light should have atleast 2 neighbours")
        });
        let mut visited = HashSet::new();

        self.get_neighbours(current_id)
            .expect("Light should have atleast 2 neighbours")
            .iter()
            .filter(|neighbour_id| {
                !previous_neighbours
                    .is_some_and(|previous_neighbours| previous_neighbours.contains(neighbour_id))
            })
            .flat_map(|neighbour_id| {
                self.get_neighbours(neighbour_id)
                    .expect("Light should have atleast 2 neighbours")
            })
            .find(|&neighbour_neighbour_id| {
                neighbour_neighbour_id != current_id && !visited.insert(neighbour_neighbour_id)
            })
    }
}

impl FromStr for LightGraph {
    type Err = Report;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut map = HashMap::new();

        for line in value.lines() {
            if line.is_empty() {
                continue;
            }

            let (light_id, light_connections) = line
                .split_once("-")
                .context("Light should have atleast 1 connection")?;

            let light_id = light_id.parse().map(LightId)?;

            for light_connection in light_connections.split(",") {
                let light_connection = light_connection.parse().map(LightId)?;

                map.entry(light_id)
                    .or_insert(BTreeSet::new())
                    .insert(light_connection);

                map.entry(light_connection)
                    .or_insert(BTreeSet::new())
                    .insert(light_id);
            }
        }

        return Ok(Self { graph: map });
    }
}

#[derive(Debug)]
struct Part1<'i> {
    lightning_system: &'i LightGraph,
}

impl Part1<'_> {
    fn solve(self) -> u64 {
        debug!("{self:#?}");

        let length = self.lightning_system.graph.len().isqrt() / 2;
        let mut current_id = self
            .lightning_system
            .find_corner()
            .expect("Lightning system shouldn't be empty");
        let mut previous_id = None;

        for _ in 0..length {
            let Some(next_diagonal_id) =
                self.lightning_system.diagonal_step(current_id, previous_id)
            else {
                warn!("Next diagonal not found");
                break;
            };

            debug!(
                "length ({length}); current_id ({current_id}); previous_id ({previous_id:?}); next_diagonal_id ({next_diagonal_id})"
            );

            previous_id = Some(current_id);
            current_id = next_diagonal_id;
        }

        current_id.0
    }
}

#[derive(Debug)]
struct Part2<'i> {
    lightning_system: &'i LightGraph,
    predefined_lights: HashMap<LightId, (u64, u64)>,
    target_id: LightId,
}

impl Part2<'_> {
    fn solve(self) -> (i64, i64) {
        debug!("{self:#?}");

        let length = self.lightning_system.graph.len().isqrt();

        let mut positions = HashMap::new();
        let mut grid = GridMap {
            width: length,
            height: length,
            tiles: vec![LightId(0); self.lightning_system.graph.len()],
        };

        {
            for position_y in 0..grid.height {
                for position_x in 0..grid.width {
                    let left_id = (position_x > 0)
                        .then(|| *grid.get(&(position_x - 1, position_y)).expect("placed"));
                    let top_id = (position_y > 0)
                        .then(|| *grid.get(&(position_x, position_y - 1)).expect("placed"));

                    let current_id = match (left_id, top_id) {
                        // Top Left (Corner)
                        (None, None) => self.lightning_system.find_corner(),
                        // Top Edge
                        (Some(left), None) => self
                            .lightning_system
                            .get_neighbours(&left)
                            .into_iter()
                            .flatten()
                            .find(|id| {
                                !positions.contains_key(*id)
                                    && self
                                        .lightning_system
                                        .get_neighbours(id)
                                        .is_some_and(|n| n.len() < 4)
                            }),
                        // Left Edge
                        (None, Some(above)) => self
                            .lightning_system
                            .get_neighbours(&above)
                            .into_iter()
                            .flatten()
                            .find(|id| !positions.contains_key(*id)),
                        // Inner
                        (Some(left), Some(above)) => self
                            .lightning_system
                            .get_common(&left, &above)
                            .find(|id| !positions.contains_key(*id)),
                    }
                    .expect("input is a square grid");

                    positions.insert(current_id, (position_x, position_y));
                    grid.update(&(position_x, position_y), *current_id)
                        .expect("All light should have been initialized as 0");

                    debug!(
                        "position_y ({position_y}); position_x ({position_x}); left_id ({left_id:?}); top_id ({top_id:?}); current_id ({current_id:?}); predefined_lights_position ({positions:?}); grid ({grid})",
                    );
                }
            }

            debug!("{grid}");
        }

        {
            let locals = self
                .predefined_lights
                .keys()
                .map(|id| {
                    let (x, y) = positions[&id];
                    (x as i64, y as i64)
                })
                .collect::<Vec<_>>();

            let worlds = self
                .predefined_lights
                .values()
                .map(|(world_x, world_y)| (*world_x as i64, *world_y as i64))
                .collect::<Vec<_>>();

            let subtract = |a: (i64, i64), b: (i64, i64)| (a.0 - b.0, a.1 - b.1);
            let (u, v) = (
                subtract(locals[1], locals[0]),
                subtract(locals[2], locals[0]),
            );
            let (s, t) = (
                subtract(worlds[1], worlds[0]),
                subtract(worlds[2], worlds[0]),
            );

            let p = subtract(
                {
                    let (x, y) = positions[&self.target_id];
                    (x as i64, y as i64)
                },
                locals[0],
            );

            let det = u.0 * v.1 - u.1 * v.0;
            let a = (s.0 * v.1 - t.0 * u.1) / det;
            let b = (t.0 * u.0 - s.0 * v.0) / det;
            let c = (s.1 * v.1 - t.1 * u.1) / det;
            let d = (t.1 * u.0 - s.1 * v.0) / det;

            return (
                worlds[0].0 + a * p.0 + b * p.1,
                worlds[0].1 + c * p.0 + d * p.1,
            );
        }
    }
}

#[test]
fn part_1() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, u64)] = &[
        (
            "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
",
            6,
        ),
        (
            "
1-2,6
2-1,3,7
3-2,4,8
4-3,5,9
5-4,10
6-1,7,11
7-2,6,8,12
8-3,7,9,13
9-4,8,10,14
10-5,9,15
11-6,12,16
12-7,11,13,17
13-8,12,14,18
14-9,13,15,19
15-10,14,20
16-11,17,21
17-12,16,18,22
18-13,17,19,23
19-14,18,20,24
20-15,19,25
21-16,22
22-17,21,23
23-18,22,24
24-19,23,25
25-20,24
",
            13,
        ),
    ];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part1 {
                lightning_system: &LightGraph::from_str(input)?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}

#[test]
fn part_2() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, [(LightId, (u64, u64)); 3], LightId, (i64, i64))] = &[(
        "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
",
        [
            (LightId(1), (11, 20)),
            (LightId(2), (10, 22)),
            (LightId(3), (12, 20)),
        ],
        LightId(7),
        (12, 22),
    )];

    init_tracing_debug();

    for (input, input_predefined_lights, input_target_id, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part2 {
                lightning_system: &LightGraph::from_str(input)?,
                predefined_lights: HashMap::from(*input_predefined_lights),
                target_id: *input_target_id
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}
