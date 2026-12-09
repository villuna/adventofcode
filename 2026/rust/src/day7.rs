use ahash::AHashMap as HashMap;
use ahash::AHashSet as HashSet;

use aoc::{AOContext, parsers::int};
use ndarray::{Array1, Array2};
use ndarray_linalg::LeastSquaresSvd;
use nom::{
    Finish, IResult, Parser, branch::alt, bytes::tag, character::complete::satisfy,
    combinator::recognize, multi::many1, sequence::separated_pair,
};

type Coord = [i64; 2];

#[derive(Copy, Clone, Debug)]
enum Rule<'i> {
    At(Coord),
    From(Coord, &'i str),
    Between(&'i str, &'i str),
}

fn coord(input: &str) -> IResult<&str, Coord> {
    separated_pair(int::<i64>, tag(","), int::<i64>)
        .map(|c| [c.0, c.1])
        .parse(input)
}

fn name(input: &str) -> IResult<&str, &str> {
    recognize(many1(satisfy(|c| c.is_alphabetic()))).parse(input)
}

fn rule<'i>(input: &'i str) -> IResult<&'i str, (&'i str, Rule<'i>)> {
    alt((
        (name, tag(" is at "), coord).map(|(n, _, c)| (n, Rule::At(c))),
        (name, tag(" is "), coord, tag(" from "), name)
            .map(|(n1, _, c, _, n2)| (n1, Rule::From(c, n2))),
        (name, tag(" is between "), name, tag(" and "), name)
            .map(|(n1, _, n2, _, n3)| (n1, Rule::Between(n2, n3))),
    ))
    .parse(input)
}

fn parse<'i>(input: &'i str) -> Vec<(&'i str, Rule<'i>)> {
    input.lines().map(|l| rule(l).finish().unwrap().1).collect()
}

fn solve_everything<'i>(rules: &[(&'i str, Rule<'i>)]) -> HashMap<&'i str, Coord> {
    // Start by just looking through all the rules to see what names there are
    let mut names = HashSet::new();

    for (name, rule) in rules {
        names.insert(*name);

        match rule {
            Rule::From(_, n) => {
                names.insert(*n);
            }
            Rule::Between(n1, n2) => {
                names.insert(*n1);
                names.insert(*n2);
            }
            _ => {}
        }
    }

    let names = names.iter().cloned().collect::<Vec<_>>();
    let names_table = names
        .iter()
        .enumerate()
        .map(|(i, s)| (*s, i))
        .collect::<HashMap<&str, usize>>();
    let mut res = names
        .iter()
        .map(|n| (*n, [0, 0]))
        .collect::<HashMap<&str, Coord>>();

    for di in 0..2 {
        let mut matrix = Array2::<f64>::zeros((rules.len(), names.len()));
        let mut result = Array1::<f64>::zeros(rules.len());

        for (ri, (name, rule)) in rules.iter().enumerate() {
            let ni = names_table[name];

            match rule {
                Rule::At(c) => {
                    matrix[[ri, ni]] = 1.;
                    result[ri] = c[di] as f64;
                }
                Rule::From(dist, other) => {
                    let otheri = names_table[other];
                    matrix[[ri, ni]] = 1.;
                    matrix[[ri, otheri]] = -1.;
                    result[ri] = dist[di] as f64;
                }
                Rule::Between(a, b) => {
                    let ai = names_table[a];
                    let bi = names_table[b];
                    matrix[[ri, ni]] = 1.;
                    matrix[[ri, ai]] = -1. / 2.;
                    matrix[[ri, bi]] = -1. / 2.;
                    result[ri] = 0.;
                }
            }
        }

        let values = matrix.least_squares(&result).unwrap();

        for (v, name) in values.solution.iter().zip(&names) {
            res.get_mut(name).unwrap()[di] = v.round() as i64;
        }
    }

    res
}

pub fn day7(input: String, ctx: &mut AOContext) {
    let rules = parse(&input);
    ctx.parsing_done();

    let solved = solve_everything(&rules);
    ctx.both_done();
    ctx.display_results(
        format!("{:?}", solved["SHOVEL"]),
        format!("{:?}", solved["X"]),
    );
}

/*
// Attempt 1 - works for part 1 only
fn parse_attempt1<'i>(input: &'i str) -> HashMap<&'i str, Rule<'i>> {
    input.lines().map(|l| rule(l).finish().unwrap().1).collect()
}

fn find_coord<'i>(target: &'i str, rules: &HashMap<&'i str, Rule<'i>>) -> Coord {
    match rules[target] {
        Rule::At(c) => c,
        Rule::From(c, n) => {
            let other = find_coord(n, rules);
            [other[0] + c[0], other[1] + c[1]]
        }
        Rule::Between(n1, n2) => {
            let c1 = find_coord(n1, rules);
            let c2 = find_coord(n2, rules);
            [(c1[0] + c2[0]) / 2, (c1[1] + c2[1]) / 2]
        }
    }
}

fn part1_attempt1(rules: &HashMap<&str, Rule>) -> Coord {
    find_coord("SHOVEL", rules)
}
*/
