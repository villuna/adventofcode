use ahash::AHashSet as HashSet;

use aoc::AOContext;

type Coord = (i64, i64);

#[derive(Debug, Clone)]
struct Env {
    map: Vec<Vec<u8>>,
    width: usize,
    height: usize,
    traces: usize,
}

const CONNECT_MAP: &[(u8, &[Coord])] = &[
    (b'|', &[(0, -1), (0, 1)]),
    (b'-', &[(-1, 0), (1, 0)]),
    (b'L', &[(1, 0), (0, -1)]),
    (b'J', &[(-1, 0), (0, -1)]),
    (b'F', &[(1, 0), (0, 1)]),
    (b'7', &[(-1, 0), (0, 1)]),
];

// Check if a trace at a certain offset from another trace can connect
fn connects(trace: u8, offset: Coord) -> bool {
    CONNECT_MAP
        .iter()
        .any(|(c, offs)| trace == *c && offs.contains(&(-offset.0, -offset.1)))
}

fn connecting_char(offsets: &[Coord]) -> Option<u8> {
    if offsets.len() != 2 {
        return None;
    }

    CONNECT_MAP
        .iter()
        .find_map(|(c, offs)| offs.iter().all(|o| offsets.contains(o)).then_some(*c))
}

fn microseconds_per_char(char: u8) -> Option<usize> {
    match char {
        b'|' => Some(2),
        b'-' => Some(3),
        b'F' => Some(5),
        b'7' => Some(7),
        b'L' => Some(11),
        b'J' => Some(13),
        _ => None,
    }
}

impl Env {
    fn new(input: &str) -> Self {
        let height = input.lines().count();
        let width = input.lines().next().unwrap().len();
        let map = input.lines().map(|l| l.as_bytes().to_owned()).collect();
        let traces = input.chars().filter(|c| "JLF7-|.".contains(*c)).count();

        Self {
            map,
            width,
            height,
            traces,
        }
    }
    // Attempts to fix this trace. If it does and the map was modified, returns true.
    fn fix(&mut self, index: Coord) -> bool {
        if self.get(index) != Some(b'.') {
            return false;
        }

        // Check if there are exactly two neighbours that can connect

        for wildcardok in [true, false] {
            let neighbours = self.connecting_neighbours(index, wildcardok);
            if neighbours.len() == 2 {
                let c = connecting_char(&neighbours).unwrap();
                *self.get_mut(index).unwrap() = c;
                return true;
            }
        }

        false
    }

    fn connecting_neighbours(&self, index: Coord, wildcard_ok: bool) -> Vec<Coord> {
        let offsets = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        offsets
            .into_iter()
            .filter_map(|(dx, dy)| {
                let coord = (index.0 + dx, index.1 + dy);
                if let Some(c) = self.get(coord) {
                    if (wildcard_ok && c == b'.') || connects(c, (dx, dy)) {
                        return Some((dx, dy));
                    }
                }

                None
            })
            .collect()
    }

    fn get(&self, index: Coord) -> Option<u8> {
        self.map
            .get(index.1 as usize)
            .and_then(|v| v.get(index.0 as usize))
            .map(|x| *x)
    }

    fn get_mut(&mut self, index: Coord) -> Option<&mut u8> {
        self.map
            .get_mut(index.1 as usize)
            .and_then(|v| v.get_mut(index.0 as usize))
    }

    fn calculate_time(&self) -> usize {
        let mut res = 0;

        for x in 0..self.width {
            for y in 0..self.height {
                if let Some(c) = self.get((x as _, y as _)) {
                    if let Some(ms) = microseconds_per_char(c) {
                        res += ms * (1 + 1000 * x + y);
                    }
                }
            }
        }

        res
    }

    // returns a list of possible ways the given index could be to connect to its connectable
    // neighbours
    fn possible_connections(&self, index: Coord) -> Vec<u8> {
        let must_connect = self.connecting_neighbours(index, false);

        // Too many things we must connect to, so impossible to actually connect to them all
        if must_connect.len() > 2 {
            return Vec::new();
        }

        let neighbours = self.connecting_neighbours(index, true);

        CONNECT_MAP
            .iter()
            .filter_map(|(c, offs)| {
                if offs.iter().all(|off| neighbours.contains(off))
                    && must_connect.iter().all(|must| offs.contains(must))
                {
                    Some(*c)
                } else {
                    None
                }
            })
            .collect()
    }

    // checks if the entire board is one connected circuit
    fn one_circuit(&self) -> bool {
        let mut visited = HashSet::new();
        // This is basically hardcoded so that I can get an abritrary position to start at without
        // having to find one. Sorry! I can fix it eventually maybe.
        let mut prev = (0, 1);
        let mut current = (0, 0);

        loop {
            if visited.contains(&current) {
                break;
            }

            visited.insert(current);

            if let Some(c) = self.get(current) {
                let next_offs = CONNECT_MAP.iter().find_map(|(cc, offs)| {
                    if *cc == c {
                        Some(
                            offs.iter()
                                .filter(|off| **off != (prev.0 - current.0, prev.1 - current.1))
                                .next()
                                .unwrap(),
                        )
                    } else {
                        None
                    }
                });

                if let Some(offs) = next_offs {
                    prev = current;
                    current.0 += offs.0;
                    current.1 += offs.1;
                }
            } else {
                return false;
            }
        }

        visited.len() == self.traces
    }

    fn print(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                print!("{}", self.map[y][x] as char);
            }
            println!("");
        }
    }

    fn clouds(&self) -> Vec<Vec<Coord>> {
        let mut visited = HashSet::new();
        let mut res = Vec::new();

        for x in 0..self.width {
            for y in 0..self.height {
                let coord = (x as i64, y as i64);
                if self.get(coord) == Some(b'.') && !visited.contains(&coord) {
                    let mut cloud = Vec::new();
                    self.expand_cloud(coord, &mut visited, &mut cloud);
                    res.push(cloud);
                }
            }
        }

        res
    }

    fn expand_cloud(&self, start: Coord, visited: &mut HashSet<Coord>, cloud: &mut Vec<Coord>) {
        cloud.push(start);
        visited.insert(start);

        for offs in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let next = (start.0 + offs.0, start.1 + offs.1);
            if !visited.contains(&next) && self.get(next) == Some(b'.') {
                self.expand_cloud(next, visited, cloud);
            }
        }
    }

    fn path_has_cycle(
        &self,
        start: Coord,
        prev: Option<Coord>,
        current: Coord,
        visited: &mut HashSet<Coord>,
    ) -> bool {
        visited.insert(current);
        let Some(this_char) = self.get(start) else {
            return false;
        };

        if let Some(offs) = CONNECT_MAP
            .iter()
            .find_map(|c| (c.0 == this_char).then_some(c.1))
        {
            for off in offs {
                let next = (current.0 + off.0, current.1 + off.1);
                if self.get(next).is_none_or(|c| !"JK7f-|".contains(c as char)) {
                    return false;
                }

                if prev.is_some() && next == start {
                    return true;
                }

                if prev.is_none_or(|prev| prev != next) {
                    if self.path_has_cycle(start, Some(current), next, visited) {
                        return true;
                    }
                }
            }
        }

        return false;
    }

    fn cloud_soln_creates_cycle(&mut self, cloud: &[Coord], soln: &[u8]) -> bool {
        for (i, c) in cloud.iter().enumerate() {
            *self.get_mut(*c).unwrap() = soln[i];
        }

        // Puttin this in a closure for early return
        let res = (|| {
            let mut visited = HashSet::new();
            for x in 0..self.width {
                for y in 0..self.height {
                    let coord = (x as _, y as _);
                    if !visited.contains(&coord) {
                        if self.path_has_cycle(coord, None, coord, &mut visited) {
                            return true;
                        }
                    }
                }
            }

            false
        })();

        for c in cloud {
            *self.get_mut(*c).unwrap() = b'.';
        }

        res
    }
}

fn part1(env: &mut Env) -> usize {
    loop {
        let mut modified = false;

        for x in 0..env.width {
            for y in 0..env.height {
                modified |= env.fix((x as _, y as _));
            }
        }

        if !modified {
            break;
        }
    }

    env.calculate_time()
}

fn solve_cloud(
    env: &mut Env,
    cloud: &mut Vec<Coord>,
    solutions: &mut Vec<Vec<u8>>,
    current: Vec<u8>,
) {
    if let Some(&coord) = cloud.last() {
        let possible = env.possible_connections(coord);
        if possible.len() == 0 {
            return;
        }

        cloud.pop();
        for c in possible {
            *env.get_mut(coord).unwrap() = c;
            let mut next = current.clone();
            next.push(c);
            solve_cloud(env, cloud, solutions, next);
        }
        *env.get_mut(coord).unwrap() = b'.';
        cloud.push(coord);
    } else {
        solutions.push(current.into_iter().rev().collect());
    }
}

fn part2(env: &mut Env) -> usize {
    // Find a list of "clouds" of dots
    let mut clouds = env.clouds();
    let mut possible = 1;
    for cloud in clouds.iter_mut() {
        let mut solutions = Vec::new();
        solve_cloud(env, cloud, &mut solutions, vec![]);

        // Filter out solutions that create a small cycle
        solutions = solutions
            .into_iter()
            .filter(|s| !env.cloud_soln_creates_cycle(&cloud, s))
            .collect();
        possible *= solutions.len();
        dbg!(possible);
    }
    panic!();

    // For each cloud, create a list of possible ways to fill the cloud

    // For each list of cloud solutions, pick one and test if the filled map is valid

    // When we encounter a valid solution, return

    todo!()
}

pub fn day9(input: String, ctx: &mut AOContext) {
    let mut env = Env::new(&input);
    let p1 = part1(&mut env);
    env.print();
    ctx.part1_done();
    let p2 = part2(&mut env);
    ctx.part2_done();
    ctx.display_results(p1, p2);
}

#[cfg(test)]
mod test {
    use crate::day9::*;

    #[test]
    fn time() {
        let board2 = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        let board1 = "F-7
|#|
L-J";
        let env1 = Env::new(board1);
        assert_eq!(env1.calculate_time(), 50104);

        let env2 = Env::new(board2);
        assert_eq!(env2.calculate_time(), 1853455);
    }

    #[test]
    fn test_input() {
        let board = "...#..
......
F...F.
L..7..
......
...#..";
        let mut env = Env::new(board);
        assert_eq!(part1(&mut env), 290521);
        assert_eq!(part2(&mut env), 662985);
    }
}
