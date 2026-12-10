use ahash::AHashSet as HashSet;
use aoc::AOContext;
use priority_queue::PriorityQueue;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::{cmp::Reverse, collections::VecDeque};

type Coord = (i64, i64);

fn manhattan_distance(c1: Coord, c2: Coord) -> usize {
    ((c1.0 - c2.0).abs() + (c1.1 - c2.1).abs()) as _
}

#[derive(Default)]
struct Region {
    walls: HashSet<Coord>,
    robots: Vec<Coord>,
    shelters: Vec<Coord>,
}

impl Region {
    fn parse(input: &str) -> Self {
        let mut res = Self::default();

        for (y, l) in input.lines().enumerate() {
            for (x, c) in l.chars().enumerate() {
                let coord = (x as _, y as _);
                match c {
                    '#' => {
                        res.walls.insert(coord);
                    }
                    '@' => {
                        res.robots.push(coord);
                    }
                    'S' => {
                        res.shelters.push(coord);
                    }
                    _ => {}
                }
            }
        }

        res
    }

    // tfw you are implementing bfs again for an advent of code problem
    fn solve_p1(&mut self) -> usize {
        let mut res = 0;
        // Recording the shelters in order so that we can have a one-to-one matchup of robots to the
        // shelters they correspond to for part 2.
        let mut found = Vec::new();

        'outer: for &start in &self.robots {
            let mut frontier = VecDeque::new();
            let mut visited = HashSet::new();
            frontier.push_back((start, 0));
            visited.insert(start);

            while let Some((current, dist)) = frontier.pop_front() {
                for offs in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let next = (current.0 + offs.0, current.1 + offs.1);
                    if self.shelters.contains(&next) {
                        res += dist + 1;
                        found.push(next);
                        continue 'outer;
                    }
                    if !visited.contains(&next) && !self.walls.contains(&next) {
                        visited.insert(next);
                        frontier.push_back((next, dist + 1));
                    }
                }
            }

            panic!("Couldn't find a way to get to a shelter");
        }

        self.shelters = found;
        res
    }

    fn robot_heuristic(&self, robots: &[Coord]) -> usize {
        assert!(robots.len() == self.shelters.len());

        robots
            .iter()
            .zip(self.shelters.iter())
            .map(|(rob, sh)| manhattan_distance(*rob, *sh))
            .max()
            .unwrap()
    }

    fn solve_p2(&self) -> usize {
        let mut frontier = PriorityQueue::new();
        let mut visited = HashSet::new();
        let start = self.robots.clone();
        frontier.push((start.clone(), 0), Reverse(self.robot_heuristic(&start)));
        visited.insert(start);

        while let Some(((current, dist), _)) = frontier.pop() {
            visited.insert(current.clone());
            for offs in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let next = current
                    .iter()
                    .map(|r| {
                        let next = (r.0 + offs.0, r.1 + offs.1);
                        if self.walls.contains(&next) { *r } else { next }
                    })
                    .collect::<Vec<_>>();

                if next == current {
                    continue;
                }

                if next == self.shelters {
                    return dist + 1;
                }

                if !visited.contains(&next) {
                    frontier.push_increase(
                        (next.clone(), dist + 1),
                        Reverse(dist + 1 + self.robot_heuristic(&next)),
                    );
                }
            }
        }

        panic!("Couldn't find a solution")
    }
}

pub fn day10(input: String, ctx: &mut AOContext) {
    let mut regions = input
        .split("\n\n")
        .map(|s| Region::parse(s))
        .collect::<Vec<_>>();
    ctx.parsing_done();
    let p1 = regions.iter_mut().map(|r| r.solve_p1()).product::<usize>();
    ctx.part1_done();
    let p2 = regions
        .par_iter()
        .map(|r| {
            let ans = r.solve_p2();
            dbg!(ans);
            ans
        })
        .product::<usize>();
    ctx.part2_done();
    ctx.display_results(p1, p2);
}
