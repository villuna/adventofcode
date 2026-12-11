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

fn cull(range: (i64, i64), lim: i64, greater: bool) -> Option<(i64, i64)> {
    if greater {
        (range.0 <= lim).then_some((range.0, std::cmp::min(range.1, lim)))
    } else {
        (range.1 >= lim).then_some((std::cmp::max(range.0, lim), range.1))
    }
}

fn isolate_ranges(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    // good old lexicographic sort works
    ranges.sort();

    let mut res = vec![];
    let mut current = ranges[0];

    for &range in ranges[1..].into_iter() {
        if range.0 > current.1 + 1 {
            res.push(current);
            current = range;
        } else {
            current.1 = range.1;
        }
    }

    res.push(current);

    res
}

fn part2(rules: &[Rule]) -> usize {
    let mut ranges = Vec::new();
    ranges.push((2026, 2026));

    for rule in rules.iter().rev() {
        ranges = ranges
            .into_iter()
            .flat_map(|(a, b)| match rule.cond {
                None => {
                    if rule.op.add {
                        vec![(a - rule.op.other, b - rule.op.other)]
                    } else {
                        vec![(rule.op.other - b, rule.op.other - a)]
                    }
                }
                Some(Conditional { greater, other }) => {
                    let mut res = vec![];

                    res.extend(cull((a, b), other, greater));

                    if rule.op.add {
                        res.extend(cull(
                            (a - rule.op.other, b - rule.op.other),
                            other + 1,
                            !greater,
                        ));
                    } else {
                        res.extend(cull(
                            (rule.op.other - b, rule.op.other - a),
                            other + 1,
                            !greater,
                        ));
                    }
                    res
                }
            })
            .collect();

        ranges = isolate_ranges(ranges);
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
