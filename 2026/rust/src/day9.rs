use ahash::AHashSet as HashSet;

use aoc::AOContext;

type Coord = (i64, i64);

const STEPS: [Coord; 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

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
        STEPS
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

    fn circuit_floodfill(
        &self,
        start: Coord,
        prev: Option<Coord>,
        visited: &mut HashSet<Coord>,
    ) -> bool {
        //dbg!(start);
        let c = self.get(start);
        if c.is_none_or(|c| !"JLF7-|".contains(c as char)) {
            return false;
        }

        let c = c.unwrap();

        if visited.contains(&start) {
            return true;
        }

        visited.insert(start);
        for offs in CONNECT_MAP
            .iter()
            .find_map(|(cc, os)| (*cc == c).then_some(*os))
            .unwrap()
        {
            let next = (start.0 + offs.0, start.1 + offs.1);

            if prev.is_none_or(|prev| prev != next) {
                return self.circuit_floodfill(next, Some(start), visited);
            }
        }

        unreachable!()
    }

    // Test if the board has any circuits
    fn has_circuits(&self) -> bool {
        let mut visited = HashSet::new();

        for x in 0..self.width {
            for y in 0..self.height {
                let coord = (x as _, y as _);
                if !visited.contains(&coord) {
                    let mut cycle_visited = HashSet::new();
                    if self.circuit_floodfill(coord, None, &mut cycle_visited) {
                        return true;
                    }
                    visited.extend(cycle_visited.into_iter());
                }
            }
        }

        false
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

        for step in STEPS {
            let next = (start.0 + step.0, start.1 + step.1);
            if !visited.contains(&next) && self.get(next) == Some(b'.') {
                self.expand_cloud(next, visited, cloud);
            }
        }
    }

    fn apply_cloud_soln(&mut self, cloud: &[Coord], soln: &[u8]) {
        for (i, c) in cloud.iter().enumerate() {
            *self.get_mut(*c).unwrap() = soln[i];
        }
    }

    fn clear_cloud(&mut self, cloud: &[Coord]) {
        for c in cloud {
            *self.get_mut(*c).unwrap() = b'.';
        }
    }

    fn cloud_soln_creates_cycle(&mut self, cloud: &[Coord], soln: &[u8]) -> bool {
        self.apply_cloud_soln(cloud, soln);
        let res = self.has_circuits();
        self.clear_cloud(cloud);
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

fn part2_backtrack(env: &mut Env, clouds: &[Vec<Coord>], solns: &[Vec<Vec<u8>>]) -> Option<usize> {
    if clouds.is_empty() {
        env.one_circuit().then(|| env.calculate_time())
    } else {
        if env.has_circuits() {
            return None;
        }

        for soln in solns[0].iter() {
            env.apply_cloud_soln(&clouds[0], soln);

            if let Some(res) = part2_backtrack(env, &clouds[1..], &solns[1..]) {
                return Some(res);
            }
            env.clear_cloud(&clouds[0]);
        }

        None
    }
}

fn part2(env: &mut Env) -> usize {
    // Find a list of "clouds" of dots
    let mut clouds = env.clouds();

    // For each cloud, look at all the possible solutions and filter out which ones make a cycle
    let mut cloud_solutions = Vec::new();
    for cloud in clouds.iter_mut() {
        let mut solutions = Vec::new();
        solve_cloud(env, cloud, &mut solutions, vec![]);

        // Filter out solutions that create a small cycle
        solutions = solutions
            .into_iter()
            .filter(|s| !env.cloud_soln_creates_cycle(&cloud, s))
            .collect();
        cloud_solutions.push(solutions);
    }

    let mut filtered_solns = Vec::new();
    let mut filtered_clouds = Vec::new();
    // If the cloud only has one solution apply that and remove it from the list of clouds
    for (i, solns) in cloud_solutions.into_iter().enumerate() {
        if solns.len() == 1 {
            env.apply_cloud_soln(&clouds[i], &solns[0]);
        } else {
            filtered_solns.push(solns);
            filtered_clouds.push(clouds[i].clone());
        }
    }

    // Now do backtracking over the solutions, applying combinations and checking if those combos
    // create cycles. Stop when we reach the first combo that full fills the entire cloud without
    // any cycles left.
    part2_backtrack(env, &filtered_clouds, &filtered_solns).unwrap()
}

pub fn day9(input: String, ctx: &mut AOContext) {
    let mut env = Env::new(&input);
    let p1 = part1(&mut env);
    ctx.part1_done();
    let p2 = part2(&mut env);
    ctx.part2_done();
    ctx.display_results(p1, p2);
}
