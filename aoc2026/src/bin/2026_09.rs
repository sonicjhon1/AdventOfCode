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
    const LEFT: u8 = 1 << 0;
    const TOP: u8 = 1 << 1;
    const RIGHT: u8 = 1 << 2;
    const BOTTOM: u8 = 1 << 3;

    fn connections(self) -> u8 {
        match self {
            Self::TraceVertical => Self::TOP | Self::BOTTOM,
            Self::TraceHorizontal => Self::LEFT | Self::RIGHT,
            Self::TraceCornerBR => Self::RIGHT | Self::BOTTOM,
            Self::TraceCornerBL => Self::LEFT | Self::BOTTOM,
            Self::TraceCornerTR => Self::RIGHT | Self::TOP,
            Self::TraceCornerTL => Self::LEFT | Self::TOP,
            Self::Obstruction | Self::TraceDamaged => 0,
        }
    }

    fn from_connections(mask: u8) -> Option<Self> {
        const LEFT: u8 = 1 << 0;
        const TOP: u8 = 1 << 1;
        const RIGHT: u8 = 1 << 2;
        const BOTTOM: u8 = 1 << 3;

        match mask {
            m if m == TOP | BOTTOM => Some(Self::TraceVertical),
            m if m == LEFT | RIGHT => Some(Self::TraceHorizontal),
            m if m == RIGHT | BOTTOM => Some(Self::TraceCornerBR),
            m if m == LEFT | BOTTOM => Some(Self::TraceCornerBL),
            m if m == RIGHT | TOP => Some(Self::TraceCornerTR),
            m if m == LEFT | TOP => Some(Self::TraceCornerTL),
            _ => None,
        }
    }

    fn infer(neighbors: [Option<Self>; 4]) -> Option<Self> {
        let mut inferred = None;

        for candidate in [
            Self::TraceVertical,
            Self::TraceHorizontal,
            Self::TraceCornerBR,
            Self::TraceCornerBL,
            Self::TraceCornerTR,
            Self::TraceCornerTL,
        ] {
            let connections = candidate.connections();

            let valid = [
                (Self::LEFT, Self::RIGHT),
                (Self::TOP, Self::BOTTOM),
                (Self::RIGHT, Self::LEFT),
                (Self::BOTTOM, Self::TOP),
            ]
            .into_iter()
            .zip(neighbors)
            .all(|((direction, opposite), neighbor)| match neighbor {
                None | Some(Self::Obstruction) => connections & direction == 0,
                Some(Self::TraceDamaged) => true,
                Some(neighbor) => {
                    let connects = connections & direction != 0;
                    let neighbor_connects = neighbor.connections() & opposite != 0;

                    connects == neighbor_connects
                }
            });

            if valid {
                // More than one candidate means the tile is ambiguous.
                if inferred.is_some() {
                    return None;
                }

                inferred = Some(candidate);
            }
        }

        inferred
    }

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
                let position_factor = 1 + (y as u64) + ((x as u64) * 1000);

                duration += base_cost * position_factor;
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

        loop {
            let mut repairs = Vec::new();

            for position_y in 0..mainboard_repaired.height {
                for position_x in 0..mainboard_repaired.width {
                    let position = USizeVec2 {
                        x: position_x,
                        y: position_y,
                    };

                    if mainboard_repaired.get(&position) != Some(&Tile::TraceDamaged) {
                        continue;
                    }

                    let left = position_x
                        .checked_sub(1)
                        .and_then(|x| mainboard_repaired.get(&USizeVec2 { x, y: position_y }))
                        .copied();

                    let top = position_y
                        .checked_sub(1)
                        .and_then(|y| mainboard_repaired.get(&USizeVec2 { x: position_x, y }))
                        .copied();

                    let right = position_x
                        .checked_add(1)
                        .filter(|&x| x < mainboard_repaired.width)
                        .and_then(|x| mainboard_repaired.get(&USizeVec2 { x, y: position_y }))
                        .copied();

                    let bottom = position_y
                        .checked_add(1)
                        .filter(|&y| y < mainboard_repaired.height)
                        .and_then(|y| mainboard_repaired.get(&USizeVec2 { x: position_x, y }))
                        .copied();

                    if let Some(tile) = Tile::infer([left, top, right, bottom]) {
                        repairs.push((position, tile));
                    }
                }
            }

            if repairs.is_empty() {
                break;
            }

            debug!("Repairing {} tiles", repairs.len());

            // Apply repairs only after inspecting the entire board.
            for (position, tile) in repairs {
                mainboard_repaired
                    .update(&position, tile)
                    .expect("Tile should exist");
            }

            debug!("Mainboard Grid Repaired ({})", mainboard_repaired.0);
        }

        debug!("Mainboard Grid ({})", mainboard_repaired.0);

        mainboard_repaired.microseconds()
    }
}

#[derive(Debug)]
struct Part2<'p> {
    mainboard: &'p Mainboard,
}

impl Part2<'_> {
    fn solve(self) -> u64 {
        debug!("{self:#?}");
        debug!("Mainboard Grid ({})", self.mainboard.0);

        const NO_EDGE: usize = usize::MAX;

        fn rollback(states: &mut [i8], trail: &mut Vec<usize>, checkpoint: usize) {
            while trail.len() > checkpoint {
                states[trail.pop().unwrap()] = 0;
            }
        }

        fn is_connected(
            incident: &[[usize; 4]],
            edges: &[(usize, usize)],
            states: &[i8],
            visited: &mut [bool],
            stack: &mut Vec<usize>,
        ) -> bool {
            if incident.is_empty() {
                return false;
            }

            visited.fill(false);
            stack.clear();

            visited[0] = true;
            stack.push(0);

            while let Some(vertex) = stack.pop() {
                for &edge in &incident[vertex] {
                    if edge == usize::MAX || states[edge] == -1 {
                        continue;
                    }

                    let (a, b) = edges[edge];
                    let next = if a == vertex { b } else { a };

                    if !visited[next] {
                        visited[next] = true;
                        stack.push(next);
                    }
                }
            }

            visited.iter().all(|&reachable| reachable)
        }

        fn propagate(
            incident: &[[usize; 4]],
            edges: &[(usize, usize)],
            states: &mut [i8],
            trail: &mut Vec<usize>,
            visited: &mut [bool],
            stack: &mut Vec<usize>,
        ) -> bool {
            loop {
                let mut changed = false;

                for directions in incident {
                    let mut selected = 0;
                    let mut unknown = 0;

                    for &edge in directions {
                        if edge == usize::MAX {
                            continue;
                        }

                        match states[edge] {
                            1 => selected += 1,
                            0 => unknown += 1,
                            _ => {}
                        }
                    }

                    if selected > 2 || selected + unknown < 2 {
                        return false;
                    }

                    let forced = match (selected, selected + unknown) {
                        (2, _) => -1,
                        (_, 2) => 1,
                        _ => 0,
                    };

                    if forced == 0 {
                        continue;
                    }

                    for &edge in directions {
                        if edge == usize::MAX || states[edge] != 0 {
                            continue;
                        }

                        states[edge] = forced;
                        trail.push(edge);
                        changed = true;
                    }
                }

                if !changed {
                    return is_connected(incident, edges, states, visited, stack);
                }
            }
        }

        fn search(
            incident: &[[usize; 4]],
            edges: &[(usize, usize)],
            states: &mut [i8],
            trail: &mut Vec<usize>,
            visited: &mut [bool],
            stack: &mut Vec<usize>,
        ) -> bool {
            let checkpoint = trail.len();

            if !propagate(incident, edges, states, trail, visited, stack) {
                rollback(states, trail, checkpoint);
                return false;
            }

            let mut best: Option<((usize, usize), usize)> = None;

            for directions in incident {
                let mut selected = 0;
                let mut unknown = 0;

                for &edge in directions {
                    if edge == usize::MAX {
                        continue;
                    }

                    match states[edge] {
                        1 => selected += 1,
                        0 => unknown += 1,
                        _ => {}
                    }
                }

                if unknown == 0 {
                    continue;
                }

                let key = (unknown - (2 - selected), unknown);

                if best.is_none_or(|(best_key, _)| key < best_key) {
                    let edge = directions
                        .iter()
                        .copied()
                        .find(|&edge| edge != usize::MAX && states[edge] == 0)
                        .unwrap();

                    best = Some((key, edge));
                }
            }

            let Some((_, edge)) = best else {
                return true;
            };

            for value in [1, -1] {
                let branch = trail.len();

                states[edge] = value;
                trail.push(edge);

                if search(incident, edges, states, trail, visited, stack) {
                    return true;
                }

                rollback(states, trail, branch);
            }

            rollback(states, trail, checkpoint);
            false
        }

        let board = self.mainboard;
        let (width, height) = (board.width, board.height);

        let mut vertex_at = vec![NO_EDGE; width * height];
        let mut cells = Vec::new();

        for (y, row) in board.rows().enumerate() {
            for (x, &tile) in row.iter().enumerate() {
                if tile == Tile::Obstruction {
                    continue;
                }

                vertex_at[y * width + x] = cells.len();
                cells.push(y * width + x);
            }
        }

        let mut incident = vec![[NO_EDGE; 4]; cells.len()];
        let mut edges = Vec::with_capacity(cells.len() * 2);

        for y in 0..height {
            for x in 0..width {
                let vertex = vertex_at[y * width + x];

                if vertex == NO_EDGE {
                    continue;
                }

                if x + 1 < width {
                    let other = vertex_at[y * width + x + 1];

                    if other != NO_EDGE {
                        let edge = edges.len();
                        edges.push((vertex, other));

                        incident[vertex][2] = edge;
                        incident[other][0] = edge;
                    }
                }

                if y + 1 < height {
                    let other = vertex_at[(y + 1) * width + x];

                    if other != NO_EDGE {
                        let edge = edges.len();
                        edges.push((vertex, other));

                        incident[vertex][3] = edge;
                        incident[other][1] = edge;
                    }
                }
            }
        }

        let mut states = vec![0i8; edges.len()];

        for (vertex, &cell) in cells.iter().enumerate() {
            let position = USizeVec2 {
                x: cell % width,
                y: cell / width,
            };

            let tile = *board.get(&position).expect("Tile should exist");

            if tile == Tile::TraceDamaged {
                continue;
            }

            for (direction, &edge) in incident[vertex].iter().enumerate() {
                let required = tile.connections() & (1 << direction) != 0;

                assert!(
                    edge != NO_EDGE || !required,
                    "Trace connects outside the board or into an obstruction"
                );

                if edge == NO_EDGE {
                    continue;
                }

                let value = if required { 1 } else { -1 };

                assert!(
                    states[edge] == 0 || states[edge] == value,
                    "Existing traces have incompatible connections"
                );

                states[edge] = value;
            }
        }

        let mut trail = Vec::with_capacity(edges.len());
        let mut visited = vec![false; cells.len()];
        let mut stack = Vec::with_capacity(cells.len());

        assert!(
            search(
                &incident,
                &edges,
                &mut states,
                &mut trail,
                &mut visited,
                &mut stack,
            ),
            "No valid single closed circuit exists"
        );

        let mut repaired = board.clone();

        for (vertex, &cell) in cells.iter().enumerate() {
            let connections =
                incident[vertex]
                    .iter()
                    .enumerate()
                    .fold(0u8, |mask, (direction, &edge)| {
                        if edge != NO_EDGE && states[edge] == 1 {
                            mask | (1 << direction)
                        } else {
                            mask
                        }
                    });

            let tile = Tile::from_connections(connections)
                .expect("Every tile must have exactly two connections");

            repaired
                .update(
                    &USizeVec2 {
                        x: cell % width,
                        y: cell / width,
                    },
                    tile,
                )
                .expect("Tile should exist");
        }

        debug!("Mainboard Grid ({})", repaired.0);

        repaired.microseconds()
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
fn part_2() -> Result<(), Report> {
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
            662985,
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
            2663193,
        ),
    ];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part2 {
                mainboard: &Mainboard::from_str(input)?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}
