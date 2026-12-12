use aoc2026::prelude::*;
use core::str::FromStr;
use derive_more::{Deref, DerefMut, Display};
use glam::ISizeVec2;
use rootcause::option_ext::OptionExt;
use std::collections::{BTreeMap, HashSet};

const INPUT: &str = include_str!("2026_07_input.txt");

fn main() -> Result<(), Report> {
    init_tracing_debug();

    Solution::new(INPUT)?;

    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Display)]
#[display("Solution: [part_1: ({part_1}), part_2: ({part_2:?})]")]
pub struct Solution {
    pub part_1: ISizeVec2,
    pub part_2: ISizeVec2,
}

impl Solution {
    fn new(text_input: &str) -> Result<Self, Report> {
        debug!("\n---Input---\n{text_input}\n---EOF---");

        let mut solution = Self {
            part_1: ISizeVec2::default(),
            part_2: ISizeVec2::default(),
        };

        let graph = Graph::from_str(text_input)?;

        solution.part_1 = Part1 { graph: &graph }.solve();

        solution.part_2 = Part2 { graph: &graph }.solve();

        info!("{solution}");

        return Ok(solution);
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Display, Deref, DerefMut)]
struct Variable(String);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Display, Deref, DerefMut)]
struct Position(ISizeVec2);

impl FromStr for Position {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (position_x, position_y) = s
            .split_once(",")
            .expect("Position token should contain (,) token");

        Ok(Self(ISizeVec2 {
            x: position_x.trim_prefix('+').parse()?,
            y: position_y.trim_prefix('+').parse()?,
        }))
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Display)]
enum Value {
    Variable(Variable),
    Position(Position),
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Statement {
    Absolute(StatementAbsolute),
    Relative(StatementRelative),
    Between(StatementBetween),
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct StatementAbsolute(Variable, Position);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct StatementRelative(Value, Position, Value);

impl StatementRelative {
    /// A = Offset + (BPos)
    fn solve_for_a(offset: &Position, b_position: &Position) -> Position {
        Position(offset.0 + b_position.0)
    }

    /// (APos) = Offset + B
    /// (APos) - Offset = B
    /// B = (APos) - Offset
    fn solve_for_b(offset: &Position, a_position: &Position) -> Position {
        Position(a_position.0 - offset.0)
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct StatementBetween(Value, Value, Value);

impl StatementBetween {
    /// A = ((BPos) + (CPos)) / 2
    fn solve_for_a(b_position: &Position, c_position: &Position) -> Position {
        Position((b_position.0 + c_position.0) / 2)
    }

    /// (APos) = (B + (CPos)) / 2
    /// 2 * (APos) = B + (CPos)
    /// B = (2 * (APos)) - (CPos)
    fn solve_for_b(a_position: &Position, c_position: &Position) -> Position {
        Position((2 * a_position.0) - c_position.0)
    }

    /// (APos) = ((BPos) + C) / 2
    /// 2 * (APos) = (BPos) + C
    /// C = (2 * (APos)) - (BPos)
    fn solve_for_c(a_position: &Position, b_position: &Position) -> Position {
        Position((2 * a_position.0) - b_position.0)
    }

    /// 1. (APos) = (B + C) / 2
    /// 2. (DPos) = (B + F) / 2
    ///
    /// 2 * ((APos) - (DPos)) = C - F
    ///
    /// C = 2 * ((APos) - (DPos)) + F
    fn as_relative_b_e(
        a_position: &Position,
        c: Variable,
        d_position: &Position,
        f: Variable,
    ) -> StatementRelative {
        StatementRelative(
            Value::Variable(c),
            Position(2 * (a_position.0 - d_position.0)),
            Value::Variable(f),
        )
    }

    /// 1. (APos) = (B + C) / 2
    /// 2. (DPos) = (E + C) / 2
    ///
    /// 2 * ((APos) - (DPos)) = B - E
    ///
    /// B = 2 * ((APos) - (DPos)) + E
    fn as_relative_b_f(
        a_position: &Position,
        b: Variable,
        d_position: &Position,
        e: Variable,
    ) -> StatementRelative {
        StatementRelative(
            Value::Variable(b),
            Position(2 * (a_position.0 - d_position.0)),
            Value::Variable(e),
        )
    }
}

impl FromStr for Statement {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // A is at 10606,13707
        // B is +17,-161 from A
        // C is -91,+60 from D
        // E is at 10379,13888
        // G is +0,-0 from H
        // SHOVEL is between F and C
        // F is at 9960,13817
        // D is between E and B

        let mut tokens = s.split_ascii_whitespace();

        let variable = Variable(tokens.next().context("Variable token")?.to_string());

        assert!(tokens.next().context("Literal (is) token")? == "is");

        match tokens
            .next()
            .context("Literal (at) or Literal (between) or Position token")?
        {
            "at" => {
                return Ok(Self::Absolute(StatementAbsolute(
                    variable,
                    Position::from_str(tokens.next().context("Position token")?)?,
                )));
            }
            "between" => {
                let mut variable_2 = Variable(tokens.next().context("Variable token")?.to_string());
                assert!(tokens.next().context("Literal (and) token")? == "and");
                let mut variable_3 = Variable(tokens.next().context("Variable token")?.to_string());

                // Canonicalization
                if variable_3 < variable_2 {
                    std::mem::swap(&mut variable_2, &mut variable_3);
                }

                return Ok(Self::Between(StatementBetween(
                    Value::Variable(variable),
                    Value::Variable(variable_2),
                    Value::Variable(variable_3),
                )));
            }
            position => {
                assert!(tokens.next().context("Literal (from) token")? == "from");

                return Ok(Self::Relative(StatementRelative(
                    Value::Variable(variable),
                    Position::from_str(position)?,
                    Value::Variable(Variable(
                        tokens.next().context("Variable token")?.to_string(),
                    )),
                )));
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Graph {
    absolutes: BTreeMap<Variable, StatementAbsolute>,
    relatives: BTreeMap<Variable, HashSet<StatementRelative>>,
    betweens: BTreeMap<Variable, HashSet<StatementBetween>>,
}

impl FromStr for Graph {
    type Err = Report;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut absolutes_map = BTreeMap::new();
        let mut relatives_map = BTreeMap::new();
        let mut betweens_map = BTreeMap::new();

        for (line_i, line) in value.lines().enumerate() {
            if line.is_empty() {
                continue;
            }

            let statement = Statement::from_str(line)
                .attach(line.to_string())
                .attach(format!("At line {line_i}"))?;

            match statement {
                Statement::Absolute(absolute) => {
                    let StatementAbsolute(variable, _position) = absolute.clone();

                    absolutes_map.insert(variable, absolute);
                }
                Statement::Relative(relative) => {
                    let StatementRelative(variable_1, _position, variable_2) = relative.clone();

                    let Value::Variable(variable_1) = variable_1 else {
                        unreachable!()
                    };
                    let Value::Variable(variable_2) = variable_2 else {
                        unreachable!()
                    };

                    relatives_map
                        .entry(variable_1)
                        .or_insert_with(HashSet::new)
                        .insert(relative.clone());

                    relatives_map
                        .entry(variable_2)
                        .or_insert_with(HashSet::new)
                        .insert(relative);
                }
                Statement::Between(between) => {
                    let StatementBetween(variable_1, variable_2, variable_3) = between.clone();

                    let Value::Variable(variable_1) = variable_1 else {
                        unreachable!()
                    };
                    let Value::Variable(variable_2) = variable_2 else {
                        unreachable!()
                    };
                    let Value::Variable(variable_3) = variable_3 else {
                        unreachable!()
                    };

                    betweens_map
                        .entry(variable_1)
                        .or_insert_with(HashSet::new)
                        .insert(between.clone());

                    betweens_map
                        .entry(variable_2)
                        .or_insert_with(HashSet::new)
                        .insert(between.clone());

                    betweens_map
                        .entry(variable_3)
                        .or_insert_with(HashSet::new)
                        .insert(between);
                }
            }
        }

        return Ok(Self {
            absolutes: absolutes_map,
            relatives: relatives_map,
            betweens: betweens_map,
        });
    }
}

#[derive(Debug)]
struct Part1<'i> {
    graph: &'i Graph,
}

impl Part1<'_> {
    fn solve(self) -> ISizeVec2 {
        debug!("{self:#?}");

        let mut solved_absolutes = self.graph.absolutes.clone();
        let mut pruned_relatives = self.graph.relatives.clone();
        let mut pruned_betweens = self.graph.betweens.clone();

        let mut previous_solved_absolutes = None;
        let mut previous_pruned_relatives = None;
        let mut previous_pruned_betweens = None;

        while !(previous_solved_absolutes
            .as_ref()
            .is_some_and(|p| p == &solved_absolutes)
            && previous_pruned_relatives
                .as_ref()
                .is_some_and(|p| p == &pruned_relatives)
            && previous_pruned_betweens
                .as_ref()
                .is_some_and(|p| p == &pruned_betweens))
        {
            previous_solved_absolutes = Some(solved_absolutes.clone());
            previous_pruned_relatives = Some(pruned_relatives.clone());
            previous_pruned_betweens = Some(pruned_betweens.clone());

            for (relative_variable, relative_statements) in pruned_relatives.clone() {
                for relative_statement in relative_statements {
                    debug!("relative_statement: ({relative_statement:?})");

                    match (&relative_statement.0, &relative_statement.2) {
                        (Value::Variable(a), Value::Variable(b)) => {
                            let mut new_statement = relative_statement.clone();

                            if let Some(StatementAbsolute(_a, a_position)) = solved_absolutes.get(a)
                            {
                                new_statement.0 = Value::Position(*a_position);
                            }

                            if let Some(StatementAbsolute(_b, b_position)) = solved_absolutes.get(b)
                            {
                                new_statement.2 = Value::Position(*b_position);
                            }

                            if new_statement != relative_statement {
                                debug!("changed ({relative_statement:?}) to ({new_statement:?})");

                                if let Some(statements) = pruned_relatives.get_mut(a) {
                                    statements.remove(&relative_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_relatives.get_mut(b) {
                                    statements.remove(&relative_statement);
                                    statements.insert(new_statement);
                                }
                            }
                        }
                        (Value::Variable(a), Value::Position(b_position)) => {
                            let a_position =
                                StatementRelative::solve_for_a(&relative_statement.1, b_position);
                            debug!("solved ({a}): ({a_position:?})");

                            solved_absolutes
                                .insert(a.clone(), StatementAbsolute(a.clone(), a_position));

                            if let Some(statements) = pruned_relatives.get_mut(a) {
                                statements.remove(&relative_statement);
                            }
                        }
                        (Value::Position(a_position), Value::Variable(b)) => {
                            let b_position =
                                StatementRelative::solve_for_b(&relative_statement.1, a_position);
                            debug!("solved ({b}): ({b_position:?})");

                            solved_absolutes
                                .insert(b.clone(), StatementAbsolute(b.clone(), b_position));

                            if let Some(statements) = pruned_relatives.get_mut(b) {
                                statements.remove(&relative_statement);
                            }
                        }
                        (Value::Position(_position_1), Value::Position(_position_2)) => {
                            warn!("was already solved");

                            if let Some(statements) = pruned_relatives.get_mut(&relative_variable) {
                                statements.remove(&relative_statement);
                            }
                        }
                    }
                }

                if solved_absolutes.contains_key(&relative_variable)
                    || pruned_relatives
                        .get(&relative_variable)
                        .is_some_and(|relative_statements| relative_statements.is_empty())
                {
                    debug!("pruned_relatives pruning ({relative_variable})");
                    pruned_relatives.remove(&relative_variable);
                }
            }

            for (between_variable, between_statements) in pruned_betweens.clone() {
                for between_statement in between_statements {
                    debug!("between_statement: ({between_statement:?})");

                    match (
                        &between_statement.0,
                        &between_statement.1,
                        &between_statement.2,
                    ) {
                        (Value::Variable(a), Value::Variable(b), Value::Variable(c)) => {
                            let mut new_statement = between_statement.clone();

                            if let Some(StatementAbsolute(_a, a_position)) = solved_absolutes.get(a)
                            {
                                new_statement.0 = Value::Position(*a_position);
                            }

                            if let Some(StatementAbsolute(_b, b_position)) = solved_absolutes.get(b)
                            {
                                new_statement.1 = Value::Position(*b_position);
                            }

                            if let Some(StatementAbsolute(_c, c_position)) = solved_absolutes.get(c)
                            {
                                new_statement.2 = Value::Position(*c_position);
                            }

                            if new_statement != between_statement {
                                debug!("changed ({between_statement:?}) to ({new_statement:?})");

                                if let Some(statements) = pruned_betweens.get_mut(a) {
                                    statements.remove(&between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(b) {
                                    statements.remove(&between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(c) {
                                    statements.remove(&between_statement);
                                    statements.insert(new_statement.clone());
                                }
                            }
                        }
                        (Value::Variable(a), Value::Variable(b), Value::Position(_c_position)) => {
                            let mut new_statement = between_statement.clone();

                            if let Some(StatementAbsolute(_a, a_position)) = solved_absolutes.get(a)
                            {
                                new_statement.0 = Value::Position(*a_position);
                            }

                            if let Some(StatementAbsolute(_b, b_position)) = solved_absolutes.get(b)
                            {
                                new_statement.1 = Value::Position(*b_position);
                            }

                            if new_statement != between_statement {
                                debug!("changed ({between_statement:?}) to ({new_statement:?})");

                                if let Some(statements) = pruned_betweens.get_mut(a) {
                                    statements.remove(&between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(b) {
                                    statements.remove(&between_statement);
                                    statements.insert(new_statement.clone());
                                }
                            }
                        }
                        (Value::Variable(a), Value::Position(_b_position), Value::Variable(c)) => {
                            let mut new_statement = between_statement.clone();

                            if let Some(StatementAbsolute(_a, a_position)) = solved_absolutes.get(a)
                            {
                                new_statement.0 = Value::Position(*a_position);
                            }

                            if let Some(StatementAbsolute(_c, c_position)) = solved_absolutes.get(c)
                            {
                                new_statement.2 = Value::Position(*c_position);
                            }

                            if new_statement != between_statement {
                                debug!("changed ({between_statement:?}) to ({new_statement:?})");
                                if let Some(statements) = pruned_betweens.get_mut(a) {
                                    statements.remove(&between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(c) {
                                    statements.remove(&between_statement);
                                    statements.insert(new_statement.clone());
                                }
                            }
                        }
                        (
                            Value::Variable(a),
                            Value::Position(b_position),
                            Value::Position(c_position),
                        ) => {
                            let a_position = StatementBetween::solve_for_a(b_position, c_position);
                            debug!("solved ({a}): ({a_position:?})");

                            solved_absolutes
                                .insert(a.clone(), StatementAbsolute(a.clone(), a_position));

                            if let Some(statements) = pruned_betweens.get_mut(a) {
                                statements.remove(&between_statement);
                            }
                        }
                        (Value::Position(_a_position), Value::Variable(b), Value::Variable(c)) => {
                            let mut new_statement = between_statement.clone();

                            if let Some(StatementAbsolute(_b, b_position)) = solved_absolutes.get(b)
                            {
                                new_statement.1 = Value::Position(*b_position);
                            }

                            if let Some(StatementAbsolute(_c, c_position)) = solved_absolutes.get(c)
                            {
                                new_statement.2 = Value::Position(*c_position);
                            }

                            if new_statement != between_statement {
                                debug!("changed ({between_statement:?}) to ({new_statement:?})");

                                if let Some(statements) = pruned_betweens.get_mut(b) {
                                    statements.remove(&between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(c) {
                                    statements.remove(&between_statement);
                                    statements.insert(new_statement.clone());
                                }
                            }
                        }
                        (
                            Value::Position(a_position),
                            Value::Variable(b),
                            Value::Position(c_position),
                        ) => {
                            let b_position = StatementBetween::solve_for_b(a_position, c_position);
                            debug!("solved ({b}): ({b_position:?})");

                            solved_absolutes
                                .insert(b.clone(), StatementAbsolute(b.clone(), b_position));

                            if let Some(statements) = pruned_betweens.get_mut(b) {
                                statements.remove(&between_statement);
                            }
                        }
                        (
                            Value::Position(a_position),
                            Value::Position(b_position),
                            Value::Variable(c),
                        ) => {
                            let c_position = StatementBetween::solve_for_c(a_position, b_position);
                            debug!("solved ({c}): ({c_position:?})");

                            solved_absolutes
                                .insert(c.clone(), StatementAbsolute(c.clone(), c_position));

                            if let Some(statements) = pruned_betweens.get_mut(c) {
                                statements.remove(&between_statement);
                            }
                        }
                        (
                            Value::Position(_position_1),
                            Value::Position(_position_2),
                            Value::Position(_position_3),
                        ) => {
                            warn!("was already solved");

                            if let Some(statements) = pruned_betweens.get_mut(&between_variable) {
                                statements.remove(&between_statement);
                            }
                        }
                    }
                }

                if solved_absolutes.contains_key(&between_variable)
                    || pruned_betweens
                        .get(&between_variable)
                        .is_some_and(|between_statements| between_statements.is_empty())
                {
                    debug!("pruned_betweens pruning ({between_variable})");
                    pruned_betweens.remove(&between_variable);
                }
            }
        }

        debug!(
            "solved_absolutes ({solved_absolutes:#?}); pruned_relatives ({pruned_relatives:#?}); pruned_betweens ({pruned_betweens:#?})"
        );

        solved_absolutes
            .get(&Variable("SHOVEL".to_string()))
            .expect("Variable should exist")
            .1
            .0
    }
}

#[derive(Debug)]
struct Part2<'i> {
    graph: &'i Graph,
}

impl Part2<'_> {
    fn solve(self) -> ISizeVec2 {
        debug!("{self:#?}");

        let mut solved_absolutes = self.graph.absolutes.clone();
        let mut pruned_relatives = self.graph.relatives.clone();
        let mut pruned_betweens = self.graph.betweens.clone();

        let mut previous_solved_absolutes = None;
        let mut previous_pruned_relatives = None;
        let mut previous_pruned_betweens = None;

        while !(previous_solved_absolutes
            .as_ref()
            .is_some_and(|p| p == &solved_absolutes)
            && previous_pruned_relatives
                .as_ref()
                .is_some_and(|p| p == &pruned_relatives)
            && previous_pruned_betweens
                .as_ref()
                .is_some_and(|p| p == &pruned_betweens))
        {
            previous_solved_absolutes = Some(solved_absolutes.clone());
            previous_pruned_relatives = Some(pruned_relatives.clone());
            previous_pruned_betweens = Some(pruned_betweens.clone());

            for (relative_variable, relative_statements) in pruned_relatives.clone() {
                for relative_statement in relative_statements {
                    debug!("relative_statement: ({relative_statement:?})");

                    match (&relative_statement.0, &relative_statement.2) {
                        (Value::Variable(a), Value::Variable(b)) => {
                            let mut new_statement = relative_statement.clone();

                            if let Some(StatementAbsolute(_a, a_position)) = solved_absolutes.get(a)
                            {
                                new_statement.0 = Value::Position(*a_position);
                            }

                            if let Some(StatementAbsolute(_b, b_position)) = solved_absolutes.get(b)
                            {
                                new_statement.2 = Value::Position(*b_position);
                            }

                            if new_statement != relative_statement {
                                debug!("changed ({relative_statement:?}) to ({new_statement:?})");

                                if let Some(statements) = pruned_relatives.get_mut(a) {
                                    statements.remove(&relative_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_relatives.get_mut(b) {
                                    statements.remove(&relative_statement);
                                    statements.insert(new_statement);
                                }
                            }
                        }
                        (Value::Variable(a), Value::Position(b_position)) => {
                            let a_position =
                                StatementRelative::solve_for_a(&relative_statement.1, b_position);
                            debug!("solved ({a}): ({a_position:?})");

                            solved_absolutes
                                .insert(a.clone(), StatementAbsolute(a.clone(), a_position));

                            if let Some(statements) = pruned_relatives.get_mut(a) {
                                statements.remove(&relative_statement);
                            }
                        }
                        (Value::Position(a_position), Value::Variable(b)) => {
                            let b_position =
                                StatementRelative::solve_for_b(&relative_statement.1, a_position);
                            debug!("solved ({b}): ({b_position:?})");

                            solved_absolutes
                                .insert(b.clone(), StatementAbsolute(b.clone(), b_position));

                            if let Some(statements) = pruned_relatives.get_mut(b) {
                                statements.remove(&relative_statement);
                            }
                        }
                        (Value::Position(_position_1), Value::Position(_position_2)) => {
                            warn!("was already solved");

                            if let Some(statements) = pruned_relatives.get_mut(&relative_variable) {
                                statements.remove(&relative_statement);
                            }
                        }
                    }
                }

                if solved_absolutes.contains_key(&relative_variable)
                    || pruned_relatives
                        .get(&relative_variable)
                        .is_some_and(|relative_statements| relative_statements.is_empty())
                {
                    debug!("pruned_relatives pruning ({relative_variable})");
                    pruned_relatives.remove(&relative_variable);
                }
            }

            for (between_variable, between_statements) in pruned_betweens.clone() {
                for between_statement in between_statements.iter() {
                    debug!(
                        "between_variable: ({between_variable}); between_statement: ({between_statement:?})"
                    );

                    match (
                        &between_statement.0,
                        &between_statement.1,
                        &between_statement.2,
                    ) {
                        (Value::Variable(a), Value::Variable(b), Value::Variable(c)) => {
                            let mut new_statement = between_statement.clone();

                            if let Some(StatementAbsolute(_a, a_position)) = solved_absolutes.get(a)
                            {
                                new_statement.0 = Value::Position(*a_position);
                            }

                            if let Some(StatementAbsolute(_b, b_position)) = solved_absolutes.get(b)
                            {
                                new_statement.1 = Value::Position(*b_position);
                            }

                            if let Some(StatementAbsolute(_c, c_position)) = solved_absolutes.get(c)
                            {
                                new_statement.2 = Value::Position(*c_position);
                            }

                            if new_statement != *between_statement {
                                debug!("changed ({between_statement:?}) to ({new_statement:?})");

                                if let Some(statements) = pruned_betweens.get_mut(a) {
                                    statements.remove(between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(b) {
                                    statements.remove(between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(c) {
                                    statements.remove(between_statement);
                                    statements.insert(new_statement.clone());
                                }
                            }
                        }
                        (Value::Variable(a), Value::Variable(b), Value::Position(_c_position)) => {
                            let mut new_statement = between_statement.clone();

                            if let Some(StatementAbsolute(_a, a_position)) = solved_absolutes.get(a)
                            {
                                new_statement.0 = Value::Position(*a_position);
                            }

                            if let Some(StatementAbsolute(_b, b_position)) = solved_absolutes.get(b)
                            {
                                new_statement.1 = Value::Position(*b_position);
                            }

                            if new_statement != *between_statement {
                                debug!("changed ({between_statement:?}) to ({new_statement:?})");

                                if let Some(statements) = pruned_betweens.get_mut(a) {
                                    statements.remove(between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(b) {
                                    statements.remove(between_statement);
                                    statements.insert(new_statement.clone());
                                }
                            }
                        }
                        (Value::Variable(a), Value::Position(_b_position), Value::Variable(c)) => {
                            let mut new_statement = between_statement.clone();

                            if let Some(StatementAbsolute(_a, a_position)) = solved_absolutes.get(a)
                            {
                                new_statement.0 = Value::Position(*a_position);
                            }

                            if let Some(StatementAbsolute(_c, c_position)) = solved_absolutes.get(c)
                            {
                                new_statement.2 = Value::Position(*c_position);
                            }

                            if new_statement != *between_statement {
                                debug!("changed ({between_statement:?}) to ({new_statement:?})");
                                if let Some(statements) = pruned_betweens.get_mut(a) {
                                    statements.remove(between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(c) {
                                    statements.remove(between_statement);
                                    statements.insert(new_statement.clone());
                                }
                            }
                        }
                        (
                            Value::Variable(a),
                            Value::Position(b_position),
                            Value::Position(c_position),
                        ) => {
                            let a_position = StatementBetween::solve_for_a(b_position, c_position);
                            debug!("solved ({a}): ({a_position:?})");

                            solved_absolutes
                                .insert(a.clone(), StatementAbsolute(a.clone(), a_position));

                            if let Some(statements) = pruned_betweens.get_mut(a) {
                                statements.remove(between_statement);
                            }
                        }
                        (Value::Position(a_position), Value::Variable(b), Value::Variable(c)) => {
                            let mut new_statement = between_statement.clone();

                            if let Some(StatementAbsolute(_b, b_position)) = solved_absolutes.get(b)
                            {
                                new_statement.1 = Value::Position(*b_position);
                            }

                            if let Some(StatementAbsolute(_c, c_position)) = solved_absolutes.get(c)
                            {
                                new_statement.2 = Value::Position(*c_position);
                            }

                            if new_statement != *between_statement {
                                debug!("changed ({between_statement:?}) to ({new_statement:?})");

                                if let Some(statements) = pruned_betweens.get_mut(b) {
                                    statements.remove(between_statement);
                                    statements.insert(new_statement.clone());
                                }

                                if let Some(statements) = pruned_betweens.get_mut(c) {
                                    statements.remove(between_statement);
                                    statements.insert(new_statement.clone());
                                }
                            } else {
                                between_statements
                                    .iter()
                                    .filter(|s| s != &between_statement)
                                    .for_each(|eliminate_between_statement| {
                                        let StatementBetween(
                                            Value::Position(d_position),
                                            Value::Variable(e),
                                            Value::Variable(f),
                                        ) = eliminate_between_statement else {
                                            return
                                        };

                                        debug!("eliminate_between_statement: ({eliminate_between_statement:?})");

                                        let mut new_relative_statement = None;

                                        if b == e {
                                            new_relative_statement =
                                                Some(StatementBetween::as_relative_b_e(
                                                    a_position,
                                                    c.clone(),
                                                    d_position,
                                                    f.clone(),
                                                ));


                                            if let Some(statements) = pruned_betweens.get_mut(b) {
                                                statements.remove(between_statement);
                                                statements.remove(eliminate_between_statement);
                                            }
                                        };

                                        if b == f {
                                            new_relative_statement =
                                                Some(StatementBetween::as_relative_b_f(
                                                    a_position,
                                                    b.clone(),
                                                    d_position,
                                                    e.clone(),
                                                ));

                                            if let Some(statements) = pruned_betweens.get_mut(c) {
                                                statements.remove(between_statement);
                                                statements.remove(eliminate_between_statement);
                                            }
                                        };

                                        let Some(new_relative_statement) = new_relative_statement else {
                                            return
                                        };
                                        let StatementRelative(Value::Variable(a_new), offset_new, Value::Variable(b_new)) = &new_relative_statement else {
                                            unreachable!()
                                        };

                                        debug!("between_statement to relative_statement: ({new_relative_statement:?})");

                                        pruned_relatives.entry(a_new.clone()).or_default().insert(new_relative_statement.clone());

                                        if let Some(statements) = pruned_betweens.get_mut(a_new) {
                                            statements.remove(between_statement);
                                            statements.remove(eliminate_between_statement);
                                        }

                                        pruned_relatives.entry(b_new.clone()).or_default().insert(new_relative_statement.clone());

                                        if let Some(statements) = pruned_betweens.get_mut(b_new) {
                                            statements.remove(between_statement);
                                            statements.remove(eliminate_between_statement);
                                        }

                                        let Some(new_a_between_statements) = pruned_betweens.get(a_new) else {
                                            return
                                        };

                                        for subtitute_between_statement in new_a_between_statements.clone().iter() {
                                            match (&subtitute_between_statement.0, &subtitute_between_statement.1,  &subtitute_between_statement.2) {
                                                // 1. A = Offset + B
                                                // 2. A = (B + CPos) / 2
                                                // 
                                                // Offset + B = (B + CPos) / 2
                                                // B = ((B + CPos) / 2) - Offset
                                                // B = (B + CPos - (2 * Offset)) / 2
                                                // 2 * B = B + CPos - (2 * Offset)
                                                // B = CPos - (2 * Offset)
                                                (Value::Variable(a_subtitute), Value::Variable(b_subtitute), Value::Position(c_subtitute_position)) if a_subtitute == a_new && b_subtitute == b_new => {
                                                    let b_new_position = Position(c_subtitute_position.0 - (2 * offset_new.0));
                                                    debug!("solved ({b_new}): ({b_new_position:?})");

                                                    solved_absolutes.insert(b_new.clone(), StatementAbsolute(b_new.clone(), b_new_position));

                                                    if let Some(statements) = pruned_betweens.get_mut(a_new) {
                                                        statements.remove(subtitute_between_statement);
                                                    }

                                                    if let Some(statements) = pruned_betweens.get_mut(b_new) {
                                                        statements.remove(subtitute_between_statement);
                                                    }
                                                },
                                                (Value::Variable(a_subtitute), Value::Position(b_subtitute_position), Value::Variable(c_subtitute)) if a_subtitute == a_new && c_subtitute == b_new => {
                                                    let c_new_position = Position(b_subtitute_position.0 - (2 * offset_new.0));
                                                    debug!("solved ({b_new}): ({c_new_position:?})");

                                                    solved_absolutes.insert(b_new.clone(), StatementAbsolute(b_new.clone(), c_new_position));

                                                    if let Some(statements) = pruned_betweens.get_mut(a_new) {
                                                        statements.remove(subtitute_between_statement);
                                                    }

                                                    if let Some(statements) = pruned_betweens.get_mut(b_new) {
                                                        statements.remove(subtitute_between_statement);
                                                    }
                                                },
                                                _ => {},
                                            }
                                        }
                                    });
                            }
                        }
                        (
                            Value::Position(a_position),
                            Value::Variable(b),
                            Value::Position(c_position),
                        ) => {
                            let b_position = StatementBetween::solve_for_b(a_position, c_position);
                            debug!("solved ({b}): ({b_position:?})");

                            solved_absolutes
                                .insert(b.clone(), StatementAbsolute(b.clone(), b_position));

                            if let Some(statements) = pruned_betweens.get_mut(b) {
                                statements.remove(between_statement);
                            }
                        }
                        (
                            Value::Position(a_position),
                            Value::Position(b_position),
                            Value::Variable(c),
                        ) => {
                            let c_position = StatementBetween::solve_for_c(a_position, b_position);
                            debug!("solved ({c}): ({c_position:?})");

                            solved_absolutes
                                .insert(c.clone(), StatementAbsolute(c.clone(), c_position));

                            if let Some(statements) = pruned_betweens.get_mut(c) {
                                statements.remove(between_statement);
                            }
                        }
                        (
                            Value::Position(_position_1),
                            Value::Position(_position_2),
                            Value::Position(_position_3),
                        ) => {
                            warn!("was already solved");

                            if let Some(statements) = pruned_betweens.get_mut(&between_variable) {
                                statements.remove(between_statement);
                            }
                        }
                    }
                }

                if solved_absolutes.contains_key(&between_variable)
                    || pruned_betweens
                        .get(&between_variable)
                        .is_some_and(|between_statements| between_statements.is_empty())
                {
                    debug!("pruned_betweens pruning ({between_variable})");
                    pruned_betweens.remove(&between_variable);
                }
            }
        }

        debug!(
            "solved_absolutes ({solved_absolutes:#?}); pruned_relatives ({pruned_relatives:#?}); pruned_betweens ({pruned_betweens:#?})"
        );

        solved_absolutes
            .get(&Variable("X".to_string()))
            .expect("Variable should exist")
            .1
            .0
    }
}

#[test]
fn part_1() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, ISizeVec2)] = &[(
        "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
",
        ISizeVec2 { x: 10185, y: 13797 },
    )];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part1 {
                graph: &Graph::from_str(input)?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}

#[test]
fn part_2() -> Result<(), Report> {
    const INPUT_TESTS: &[(&str, ISizeVec2)] = &[
        (
            "
A is at 0,2
SHOVEL is at 1,0
D is +1,+0 from SHOVEL
A is between B and C
D is between B and X
C is between D and X
E is between C and F
G is between X and F
",
            ISizeVec2 { x: 10, y: -8 },
        ),
        (
            "
A is at 0,0
B is at 2,2
C is between A and B
C is between D and E
F is -2,+4 from E
D is +2,-4 from G
H is between F and G
H is -3,-3 from X
",
            ISizeVec2 { x: 2, y: 8 },
        ),
    ];

    init_tracing_debug();

    for (input, input_expects) in INPUT_TESTS {
        assert_eq!(
            Part2 {
                graph: &Graph::from_str(input)?
            }
            .solve(),
            *input_expects
        );
    }

    Ok(())
}
