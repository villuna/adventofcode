use ahash::{AHashMap as HashMap, AHashSet as HashSet};
use aoc::AOContext;
use priority_queue::PriorityQueue;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use smallvec::SmallVec;
use std::{cmp::Reverse, collections::VecDeque};

type Coord = (i64, i64);

const STEPS: [Coord; 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

#[derive(Default)]
struct Region {
    walls: HashSet<Coord>,
    robots: SmallVec<[Coord; 16]>,
    shelters: SmallVec<[Coord; 16]>,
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
        // Recording the shelters in order so that we can have a one-to-one matchup of robots to the
        // shelters they correspond to for part 2.
        let mut found = SmallVec::new();

        let res = self
            .robots
            .iter()
            .cloned()
            .map(|start| {
                let mut frontier = VecDeque::new();
                let mut visited = HashSet::new();
                frontier.push_back((start, 0));
                visited.insert(start);

                while let Some((current, dist)) = frontier.pop_front() {
                    for step in STEPS {
                        let next = (current.0 + step.0, current.1 + step.1);
                        if self.shelters.contains(&next) {
                            found.push(next);
                            return dist + 1;
                        }
                        if !visited.contains(&next) && !self.walls.contains(&next) {
                            visited.insert(next);
                            frontier.push_back((next, dist + 1));
                        }
                    }
                }

                panic!("Couldn't find a solution");
            })
            .sum();

        self.shelters = found;
        res
    }

    fn distmap(&self) -> HashMap<Coord, usize> {
        let mut res = HashMap::new();

        // Since the robots r isolated from eachother we lowkey don't actually have to return 3
        // hashmaps we can put them in the one
        for shelter in &self.shelters {
            self.floodfill(*shelter, 0, &mut res);
        }

        res
    }

    fn floodfill(&self, coord: Coord, dist: usize, map: &mut HashMap<Coord, usize>) {
        map.insert(coord, dist);

        for step in STEPS {
            let next = (coord.0 + step.0, coord.1 + step.1);
            if !self.walls.contains(&next) && !map.contains_key(&next) {
                self.floodfill(next, dist + 1, map);
            }
        }
    }

    fn solve_p2(&self) -> usize {
        let distmap = self.distmap();
        let mut frontier = PriorityQueue::new();
        let mut visited = HashSet::new();
        let start = self.robots.clone();
        let heuristic = |robots: &[Coord]| {
            *robots
                .iter()
                .map(|r| distmap.get(r).unwrap())
                .max()
                .unwrap()
        };
        frontier.push((start.clone(), 0), Reverse(heuristic(&start)));
        visited.insert(start);

        while let Some(((current, dist), _)) = frontier.pop() {
            visited.insert(current.clone());
            for step in STEPS {
                let next = current
                    .iter()
                    .map(|r| {
                        let next = (r.0 + step.0, r.1 + step.1);
                        if self.walls.contains(&next) { *r } else { next }
                    })
                    .collect::<SmallVec<_>>();

                if next == self.shelters {
                    return dist + 1;
                }

                if next != current && !visited.contains(&next) {
                    frontier.push_increase(
                        (next.clone(), dist + 1),
                        Reverse(dist + 1 + heuristic(&next)),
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

    // part 1 is actually too fast for parallel iterators, they'd just make it slower!
    let p1 = regions.iter_mut().map(|r| r.solve_p1()).product::<usize>();
    ctx.part1_done();

    let p2 = regions.par_iter().map(|r| r.solve_p2()).product::<usize>();
    ctx.part2_done();

    ctx.display_results(p1, p2);
}
