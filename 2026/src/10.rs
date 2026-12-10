use std::{
    cmp::{Ordering, Reverse},
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use aoc_util::{Dir, Grid, Vec2};
use itertools::Itertools;

fn main() {
    let input = include_str!("../input/10.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

fn part_1(input: &str) -> usize {
    let mut out = 1;

    for region in input.split("\n\n") {
        let g = Grid::from_chars(region);
        let mut instrs = 0;
        let mut taken = g.with_fill(false);
        for robot in g.points().filter(|&p| g[p] == '@') {
            let mut visited = taken.clone();
            let mut pending = VecDeque::new();
            pending.push_back((robot, 0));
            while let Some((p, dist)) = pending.pop_front() {
                if visited[p] {
                    continue;
                }
                visited[p] = true;
                for n in g.neighbors(p) {
                    match g[n] {
                        'S' => {
                            instrs += dist + 1;
                            taken[n] = true;
                            break;
                        }
                        '#' | '@' => {}
                        '.' => {
                            pending.push_back((n, dist + 1));
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
        println!("instrs = {instrs}");
        out *= instrs;
    }

    out
}

fn part_2(input: &str) -> usize {
    let mut out = 1;
    for region in input.split("\n\n") {
        out *= process_region(region);
    }
    out
}

fn process_region(region: &str) -> usize {
    let g = Grid::from_chars(region);
    let robots = g.points().filter(|&p| g[p] == '@').collect_vec();
    let targets = g.points().filter(|&p| g[p] == 'S').collect_vec();
    let cost_map = get_cost_map(&g, &targets);

    let mut heap = BinaryHeap::new();
    heap.push(State {
        cur_cost: 0,
        est_cost: remaining_cost(&cost_map, &robots),
        state: robots.clone(),
        instr: 0,
    });
    let targets: HashSet<_> = targets.into_iter().collect();
    let mut visited = HashMap::new();
    visited.insert(robots, 0);
    while let Some(s) = heap.pop() {
        if s.state.iter().all(|p| targets.contains(p)) {
            return s.instr;
        }
        if s.cur_cost > visited.get(&s.state).copied().unwrap_or(usize::MAX) {
            continue;
        }
        for dir in Dir::all() {
            let d = dir.unit_vector();
            let mut next_state = s.state.clone();
            let mut occupied: HashSet<_> = s.state.iter().copied().collect();
            let mut order = (0..next_state.len()).collect_vec();
            order.sort_by_key(|&i| Reverse(s.state[i].x * d.x + s.state[i].y * d.y));
            for i in order {
                let p = s.state[i];
                let q = p + d;
                if g.has(q) && g[q] != '#' && !occupied.contains(&q) {
                    occupied.remove(&p);
                    occupied.insert(q);
                    next_state[i] = q;
                }
            }
            if s.cur_cost + 1 < visited.get(&next_state).copied().unwrap_or(usize::MAX) {
                visited.insert(next_state.clone(), s.cur_cost + 1);
                heap.push(State {
                    est_cost: s
                        .cur_cost
                        .saturating_add(1)
                        .saturating_add(remaining_cost(&cost_map, &next_state)),
                    cur_cost: s.cur_cost.saturating_add(1),
                    state: next_state,
                    instr: s.instr + 1,
                })
            }
        }
    }

    unreachable!()
}

fn remaining_cost(cost_map: &HashMap<Vec2, usize>, robots: &[Vec2]) -> usize {
    robots
        .iter()
        .map(|r| cost_map.get(r).copied().unwrap_or(usize::MAX))
        .max()
        .unwrap()
}

fn get_cost_map(g: &Grid<char>, targets: &[Vec2]) -> HashMap<Vec2, usize> {
    let mut map = HashMap::new();
    let mut queue = VecDeque::new();
    for &target in targets.iter() {
        queue.push_back(target);
        map.insert(target, 0);
    }
    while let Some(p) = queue.pop_front() {
        for dir in Dir::all() {
            let q = p.neighbor(dir);
            if g.has(q) && g[q] != '#' && !map.contains_key(&q) {
                map.insert(q, map[&p] + 1);
                queue.push_back(q);
            }
        }
    }
    map
}

#[derive(Debug)]
struct State {
    est_cost: usize,
    cur_cost: usize,
    state: Vec<Vec2>,
    instr: usize,
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.est_cost == other.est_cost
    }
}

impl Eq for State {}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.est_cost.cmp(&self.est_cost)
    }
}

#[test]
fn test_part_1() {
    let data = r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
    assert_eq!(part_1(data), 48384);
}

#[test]
fn test_part_2() {
    let data = r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
    assert_eq!(part_2(data), 11424);
}
