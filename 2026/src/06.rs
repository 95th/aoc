use std::collections::{HashSet, VecDeque};

use aoc_util::{BiGraph, Dir, Grid, Parse, Vec2, vec2};
use itertools::Itertools;

fn main() {
    let input = include_str!("../input/06.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {:?}", part_2(input,));
}

fn shortest_dist(g: &BiGraph<i32>, a: i32, b: i32) -> i32 {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((a, 0));
    while let Some((v, dist)) = queue.pop_front() {
        if v == b {
            return dist;
        }

        for v in g.neighbors(v) {
            if seen.insert(v) {
                queue.push_back((v, dist + 1));
            }
        }
    }
    i32::MAX
}

fn make_grid(g: &BiGraph<i32>) -> Grid<i32> {
    let mut corners = g
        .vertices()
        .filter(|&v| g.neighbors(v).count() == 2)
        .collect::<Vec<_>>();
    corners.sort();

    let mut edge_len = i32::MAX;
    for (a, b) in corners.iter().copied().tuple_combinations() {
        let dist = shortest_dist(&g, a, b);
        edge_len = edge_len.min(dist);
    }

    let mut grid = Grid::new(edge_len as usize + 1, edge_len as usize + 1, 0);
    let mut grid_seen = grid.with_fill(false);

    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();
    queue.push_back((corners[0], vec2(0, 0)));

    let mut dir = Dir::Right;
    while let Some((v, p)) = queue.pop_front() {
        if !seen.insert(v) {
            continue;
        }
        grid[p] = v;
        grid_seen[p] = true;
        if let Some(n) = g
            .neighbors(v)
            .find(|x| !seen.contains(x) && g.neighbors(*x).count() == 3)
        {
            queue.push_back((n, p.neighbor(dir)));
        } else if let Some(n) = g
            .neighbors(v)
            .find(|x| !seen.contains(x) && g.neighbors(*x).count() == 2)
        {
            queue.push_back((n, p.neighbor(dir)));
            dir = dir.turn_right();
        }
    }

    for p in grid.points().collect::<Vec<_>>() {
        if grid_seen[p] {
            continue;
        }

        let a = grid[p.neighbor(Dir::Up)];
        let b = grid[p.neighbor(Dir::Left)];
        if let Some((x, _)) = g
            .neighbors(a)
            .cartesian_product(g.neighbors(b).collect::<Vec<_>>())
            .find(|(x, y)| x == y && !seen.contains(x))
        {
            grid[p] = x;
            grid_seen[p] = true;
            seen.insert(x);
        }
    }
    grid
}

fn part_1(input: &str) -> i32 {
    let mut g = BiGraph::<i32>::new();
    for line in input.lines() {
        let (a, b) = line.split_once('-').unwrap();
        let lhs = a.parse().unwrap();
        let rhs = b.list(",");
        for rhs in rhs {
            g.add_edge(lhs, rhs);
        }
    }

    let corners = g
        .vertices()
        .filter(|&v| g.neighbors(v).count() == 2)
        .collect::<Vec<_>>();

    let mut edge_len = i32::MAX;
    for (a, b) in corners.iter().copied().tuple_combinations() {
        let dist = shortest_dist(&g, a, b);
        edge_len = edge_len.min(dist);
    }

    for v in g.vertices() {
        if corners.iter().all(|c| shortest_dist(&g, *c, v) == edge_len) {
            return v;
        }
    }

    i32::MAX
}

fn part_2(input: &str) -> Vec2 {
    let mut g = BiGraph::<i32>::new();
    for line in input.lines() {
        let (a, b) = line.split_once('-').unwrap();
        let lhs = a.parse().unwrap();
        let rhs = b.list(",");
        for rhs in rhs {
            g.add_edge(lhs, rhs);
        }
    }

    let grid = make_grid(&g);
    println!("{grid}");
    // 45, 53
    vec2(0, 0)
}

#[test]
fn test_part_1() {
    let data = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    assert_eq!(part_1(data), 6);
}

#[test]
fn test_part_2() {
    let data = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    assert_eq!(part_2(data), vec2(0, 0));
}
