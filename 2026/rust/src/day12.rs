use std::cmp::Reverse;
use std::collections::VecDeque;

use ahash::AHashMap as HashMap;
use ahash::AHashSet as HashSet;

use aoc::AOContext;
use nom::{IResult, Parser, bytes::tag, character::satisfy};
use priority_queue::PriorityQueue;

const STEPS: [(i64, i64); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
enum Side {
    Left,
    Up,
    Right,
    Down,
}

impl Side {
    // Returns the coord of the point this side is on in the mundane room repr
    fn coord(&self, side_len: i64) -> (i64, i64) {
        assert!(side_len % 2 == 1);
        let midpoint = side_len / 2;
        match self {
            Side::Left => (0, midpoint),
            Side::Up => (midpoint, 0),
            Side::Right => (side_len - 1, midpoint),
            Side::Down => (midpoint, side_len - 1),
        }
    }

    fn step(&self) -> (i64, i64) {
        match self {
            Side::Left => (-1, 0),
            Side::Up => (0, -1),
            Side::Right => (1, 0),
            Side::Down => (0, 1),
        }
    }

    fn opposite(&self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Up => Side::Down,
            Side::Right => Side::Left,
            Side::Down => Side::Up,
        }
    }
}

const SIDES: [Side; 4] = [Side::Left, Side::Up, Side::Right, Side::Down];

// Gets the edge id from within a room, i.e. which edge to take when going from one side of the
// room to another
fn edge_id(mut edge: [Side; 2]) -> usize {
    edge.sort();

    match edge {
        [Side::Left, Side::Up] => 0,
        [Side::Left, Side::Right] => 1,
        [Side::Left, Side::Down] => 2,
        [Side::Up, Side::Right] => 3,
        [Side::Up, Side::Down] => 4,
        [Side::Right, Side::Down] => 5,
        _ => panic!("No valid edge"),
    }
}

type EdgeMap = [usize; 6];

fn edge_map(mundane: &[Vec<char>]) -> EdgeMap {
    let mut res = [0; 6];
    assert!(mundane.len() == mundane[0].len());
    let side_len = mundane.len() as i64;

    for (i, &a) in SIDES.iter().enumerate() {
        for &b in SIDES[i + 1..].iter() {
            // dijkstras again
            let start = a.coord(side_len);
            let mut frontier = VecDeque::new();
            let mut visited = HashSet::new();
            frontier.push_back((start, 0));
            visited.insert(start);

            while let Some((current, dist)) = frontier.pop_back() {
                if current == b.coord(side_len) {
                    res[edge_id([a, b])] = dist;
                    break;
                }

                // how many times have i written this this year
                for step in STEPS {
                    let next = (current.0 + step.0, current.1 + step.1);

                    // bounds check
                    if next.0 < 0 || next.0 >= side_len || next.1 < 0 || next.1 >= side_len {
                        continue;
                    }

                    if !visited.contains(&next) && mundane[next.1 as usize][next.0 as usize] != '#'
                    {
                        frontier.push_back((next, dist + 1));
                        visited.insert(next);
                    }
                }
            }
        }
    }

    res
}

#[derive(Debug)]
struct Room {
    recursive: Vec<Vec<char>>,
    edges: EdgeMap,
}

fn name(input: &str) -> IResult<&str, char> {
    (
        tag("Room \""),
        satisfy(|c: char| c.is_alphanumeric()),
        tag("\":"),
    )
        .map(|(_, c, _)| c)
        .parse(input)
}

fn parse(input: &str) -> HashMap<char, Room> {
    let mut res = HashMap::new();

    for room in input.split("\n\n\n") {
        let mut segments = room.split("\n\n");
        let name = name(segments.next().unwrap()).unwrap().1;
        let recursive = segments
            .next()
            .unwrap()
            .lines()
            .map(|l| l.chars().collect())
            .collect();
        let mundane = segments
            .next()
            .unwrap()
            .lines()
            .map(|l| l.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();

        res.insert(
            name,
            Room {
                recursive,
                edges: edge_map(&mundane),
            },
        );
    }

    res
}

fn solve(
    rooms: &HashMap<char, Room>,
    level: u8,
    target: char,
    cache: &mut HashMap<(char, u8), EdgeMap>,
) -> EdgeMap {
    // I analysed the input and found it to be BULLSHIT!!!
    // this wouldn't work generally
    if level == 0 {
        return rooms[&target].edges;
    }

    if let Some(res) = cache.get(&(target, level)) {
        return *res;
    }

    // Do dijkstras on map
    let room = rooms.get(&target).unwrap();
    let side_len = room.recursive.len() as i64;
    let mut res = [0; 6];

    for (i, &a) in SIDES.iter().enumerate() {
        for &b in SIDES[i + 1..].iter() {
            let mut frontier = PriorityQueue::new();
            frontier.push((a.coord(side_len), a), Reverse(0));
            let mut visited = HashSet::new();

            while let Some(((coord, side), Reverse(dist))) = frontier.pop() {
                if (coord, side) == (b.coord(side_len), b) {
                    res[edge_id([a, b])] = dist;
                    break;
                }

                visited.insert((coord, side));
                // Try moving to one of the other sides of the square
                for target_side in SIDES.into_iter().filter(|s| *s != side) {
                    if !visited.contains(&(coord, target_side)) {
                        // recursive dijkstra's algorithm. what a concept
                        //
                        // shouldn't be too costly because we cache our results
                        // and there will be far more cache hits than misses.
                        let coord_map = solve(
                            rooms,
                            level - 1,
                            room.recursive[coord.1 as usize][coord.0 as usize],
                            cache,
                        );
                        let step_len = coord_map[edge_id([side, target_side])];
                        if step_len != 0 {
                            frontier.push_increase((coord, target_side), Reverse(dist + step_len));
                        }
                    }
                }

                // Try moving to the immediately adjacent square
                let step = side.step();
                let next = (coord.0 + step.0, coord.1 + step.1);
                if next.0 < 0 || next.0 >= side_len || next.1 < 0 || next.1 >= side_len {
                    continue;
                }

                if !visited.contains(&(next, side.opposite())) {
                    frontier.push_increase((next, side.opposite()), Reverse(dist + 1));
                }
            }
        }
    }

    cache.insert((target, level), res);
    res
}

fn part1(rooms: &HashMap<char, Room>) -> usize {
    solve(rooms, 9, 'T', &mut HashMap::new())[edge_id([Side::Left, Side::Right])]
}

pub fn day12(input: String, ctx: &mut AOContext) {
    let rooms = parse(&input);
    ctx.parsing_done();

    let p1 = part1(&rooms);
    ctx.both_done();
    ctx.display_results(p1, "merry christmas!");
}
