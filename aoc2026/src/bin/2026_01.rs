use aoc2026::prelude::*;
use derive_more::Display;
use itertools::Itertools;
use std::collections::HashMap;

const INPUT_TEST: &str = include_str!("2026_01_input_test.txt");
const INPUT: &str = include_str!("2026_01_input.txt");

fn main() -> Result<(), Report> {
    init_tracing_debug();

    {
        let solution = Solution::new(INPUT_TEST);
        let Solution { part_1, part_2 } = solution?;
        assert_eq!(part_1, 186276);
        assert_eq!(part_2, 193050);
    }

    Solution::new(INPUT)?;

    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Display)]
#[display("Solution: [part_1: ({part_1}), part_2: ({part_2})]")]
pub struct Solution {
    /// Multiplied 3 most common IDs
    pub part_1: u64,
    /// Multiplied 3 most uncommon IDs
    pub part_2: u64,
}

impl Solution {
    fn new(text_input: &str) -> Result<Self, Report> {
        debug!("\n---Input---\n{text_input}\n---EOF---");

        let mut solution = Self {
            part_1: 0,
            part_2: 0,
        };

        let mut ids = HashMap::new();

        for line in text_input.lines() {
            debug!("Line: {line}");

            let id = Id(line.parse::<u16>()?);

            let id_count = ids.entry(id).or_insert(0);
            *id_count += 1;

            debug!("id: ({id}); id_count: ({id_count})");
        }

        debug!("ids: ({ids:#?})");

        solution.part_1 = ids
            .iter()
            .sorted_by(|(id_a, count_a), (id_b, count_b)| {
                count_b.cmp(count_a).then_with(|| id_a.cmp(id_b))
            })
            .take(3)
            .map(|(id, _)| id.0 as u64)
            .product::<u64>();

        solution.part_2 = ids
            .into_iter()
            .sorted_by(|(id_a, count_a), (id_b, count_b)| {
                count_b.cmp(count_a).then_with(|| id_a.cmp(id_b))
            })
            .rev()
            .take(3)
            .map(|(id, _)| id.0 as u64)
            .product::<u64>();

        info!("{solution}");

        return Ok(solution);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Display)]
pub struct Id(pub u16);
