use aoc::{AOContext, parsers::int};
use nom::{
    Parser,
    bytes::{is_not, tag},
    combinator::recognize,
    multi::many0,
};

#[derive(Debug)]
struct Params<'i> {
    seed: &'i str,
    start: usize,
    length: usize,
}

fn parse<'i>(input: &'i str) -> Params<'i> {
    (
        tag("Seed: "),
        recognize(many0(is_not("\n"))),
        tag("\nPassword start: "),
        int::<usize>,
        tag("\nPassword length: "),
        int::<usize>,
    )
        .map(|(_, seed, _, start, _, length)| Params {
            seed,
            start,
            length,
        })
        .parse(input)
        .unwrap()
        .1
}

fn find_char(params: &Params, index: usize) -> char {
    let offset = params.seed.len();
    if index < offset {
        return params.seed.chars().nth(index).unwrap();
    }

    let n = ((8 * (index - offset) + 1).isqrt() - 1) / 2;
    let r = index - offset - (n * (n + 1) / 2);
    let source_index = 2 * n - r;
    return find_char(params, source_index);
}

fn solve(params: &Params, offset: usize) -> String {
    let start = params.start - 1 + offset;
    (start..start + params.length)
        .map(|i| find_char(params, i))
        .collect()
}

pub fn day8(input: String, ctx: &mut AOContext) {
    let params = parse(&input);
    ctx.parsing_done();
    let p1 = solve(&params, 0);
    ctx.part1_done();
    let p2 = solve(&params, 100000000000000);
    ctx.part2_done();
    ctx.display_results(p1, p2);
}
