use ahash::{AHashMap as HashMap, AHashSet as HashSet};

use aoc::{AOContext, parsers::int};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    sequence::{delimited, preceded},
};

#[derive(Debug, Copy, Clone)]
enum Button {
    Append(u8),
    Mult(u8),
    Div(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

fn command(input: &str) -> IResult<&str, Button> {
    delimited(
        tag("["),
        alt((
            (int, tag("->"), int).map(|(a, _, b)| Button::Replace(a, b)),
            int.map(Button::Append),
            preceded(tag("*"), int).map(Button::Mult),
            preceded(tag("/"), int).map(Button::Div),
            tag("oct").map(|_| Button::Oct),
            tag("bksp").map(|_| Button::Bksp),
        )),
        tag("]"),
    )
    .parse(input)
}

fn push(current: u32, button: Button) -> u32 {
    match button {
        Button::Append(i) => current * 10 + i as u32,
        Button::Mult(i) => current * i as u32,
        Button::Div(i) => current / i as u32,
        Button::Replace(a, b) => {
            if current == a as u32 {
                return b as u32;
            }

            let mut next = 0;
            let mut base = 1;
            let mut n = current;

            while n > 0 {
                let mut digit = n % 10;
                n /= 10;

                if digit == a as u32 {
                    digit = b as u32;
                }
                next += base * digit;
                base *= 10;
            }

            next
        }

        Button::Oct => {
            let mut n = current;
            let mut next = 0;
            let mut base = 1;

            while n > 0 {
                let digit = n % 8;
                n /= 8;
                next += base * digit;
                base *= 10;
            }
            next
        }

        Button::Bksp => current / 10,
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_ascii_whitespace()
        .map(|s| command(s).unwrap().1)
        .collect()
}

fn solve_p1(
    buttons: &[Button],
    current: u32,
    presses: u8,
    limit: Option<u8>,
    cache: &mut HashMap<u32, u8>,
) {
    if limit.is_some_and(|limit| presses > limit) {
        return;
    }

    // If we have already seen this number before
    if let Some(val) = cache.get_mut(&current) {
        if *val > presses {
            // If we reached this in fewer presses than the best, update the best and keep going
            *val = presses;
        } else {
            // Otherwise we have already explored this number well enough for now
            return;
        }
    } else {
        cache.insert(current, presses);
    }

    for button in buttons {
        let next = push(current, *button);
        if next > 9999 {
            continue;
        }
        let next_presses = if limit.is_some() { presses + 1 } else { 0 };
        solve_p1(buttons, next, next_presses, limit, cache);
    }
}

fn solve_p2(buttons: &[Button], current: u32, cache: &mut HashSet<u32>) {
    if cache.contains(&current) {
        return;
    }

    cache.insert(current);

    for button in buttons {
        let next = push(current, *button);
        if next > 9999 {
            continue;
        }
        solve_p2(buttons, next, cache);
    }
}

fn part1(buttons: &[Button]) -> u32 {
    let mut cache = HashMap::new();
    solve_p1(buttons, 0, 0, Some(3), &mut cache);
    cache.keys().sum()
}

fn part2(buttons: &[Button]) -> u32 {
    let mut cache = HashSet::new();
    solve_p2(buttons, 0, &mut cache);
    cache.iter().sum()
}

pub fn day5(input: String, ctx: &mut AOContext) {
    let buttons = parse(&input);
    ctx.parsing_done();
    let p1 = part1(&buttons);
    ctx.part1_done();
    let p2 = part2(&buttons);
    ctx.part2_done();
    ctx.display_results(p1, p2);
}
