use std::cmp::{max, min};

use aoc::{AOContext, parsers::int};
use nom::{
    IResult, Parser, branch::alt, bytes::complete::tag, character::streaming::one_of,
    combinator::opt,
};

#[derive(Debug, Copy, Clone)]
struct Operation {
    add: bool,
    other: i64,
}

#[derive(Debug, Copy, Clone)]
struct Conditional {
    greater: bool,
    other: i64,
}

#[derive(Debug, Copy, Clone)]
struct Rule {
    op: Operation,
    cond: Option<Conditional>,
}

fn operation(input: &str) -> IResult<&str, Operation> {
    alt((
        (tag("acc + "), int::<i64>).map(|(_, other)| Operation { add: true, other }),
        (int::<i64>, tag(" - acc")).map(|(other, _)| Operation { add: false, other }),
    ))
    .parse(input)
}

fn conditional(input: &str) -> IResult<&str, Conditional> {
    (tag(" if acc "), one_of("<>"), tag(" "), int::<i64>)
        .map(|(_, c, _, other)| Conditional {
            greater: c == '>',
            other,
        })
        .parse(input)
}

fn rule(input: &str) -> Rule {
    (tag("acc = "), operation, opt(conditional))
        .map(|(_, op, cond)| Rule { op, cond })
        .parse(input)
        .unwrap()
        .1
}

fn part1(rules: &[Rule], start: i64) -> i64 {
    let mut acc = start;
    for rule in rules {
        if let Some(Conditional { greater, other }) = rule.cond {
            if greater && (acc <= other) || !greater && (acc >= other) {
                continue;
            }
        }

        if rule.op.add {
            acc += rule.op.other;
        } else {
            acc = rule.op.other - acc;
        }
    }

    acc
}

// return a new range with a bound applied (either greater than or less than the lim, according to the `greater` flag.
// returns None if the resulting range is empty
fn cull(range: (i64, i64), lim: i64, greater: bool) -> Option<(i64, i64)> {
    if greater {
        (range.0 <= lim).then_some((range.0, min(range.1, lim)))
    } else {
        (range.1 >= lim).then_some((max(range.0, lim), range.1))
    }
}

// apply an (unconditional) operation to a range, returning a transformed range
fn apply_op(op: Operation, (a, b): (i64, i64)) -> (i64, i64) {
    if op.add {
        (a - op.other, b - op.other)
    } else {
        (op.other - b, op.other - a)
    }
}

fn part2(rules: &[Rule]) -> usize {
    let mut ranges = Vec::with_capacity(150000);
    let mut new = Vec::with_capacity(150000);
    ranges.push((2026, 2026));

    for rule in rules.iter().rev() {
        new.clear();
        // unapply the operation to all the ranges and store their results in `new`
        for &(a, b) in &ranges {
            let transformed = apply_op(rule.op, (a, b));
            match rule.cond {
                None => new.push(transformed),
                Some(Conditional { greater, other }) => {
                    new.extend(cull((a, b), other, greater));
                    new.extend(cull(transformed, other + 1, !greater));
                }
            }
        }

        // join all adjacent ranges and store results in `ranges`
        new.sort();
        ranges.clear();
        let mut current = new[0];
        for range in new[1..].into_iter() {
            if range.0 <= current.1 + 1 {
                current.1 = range.1;
            } else {
                ranges.push(current);
                current = *range;
            }
        }
        ranges.push(current);
    }

    ranges.iter().map(|(a, b)| (b - a + 1) as usize).sum()
}

pub fn day11(input: String, ctx: &mut AOContext) {
    let rules = input.lines().map(|l| rule(l)).collect::<Vec<_>>();
    ctx.parsing_done();

    let p1 = part1(&rules, 2026);
    ctx.part1_done();

    let p2 = part2(&rules);
    ctx.part2_done();

    ctx.display_results(p1, p2);
}
