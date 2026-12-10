use std::collections::{HashSet, VecDeque};

use aoc_util::Grid;
use itertools::Itertools;

fn main() {
    let input = include_str!("../input/10.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

fn part_1(input: &str) -> u128 {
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

fn part_2(input: &str) -> i32 {
    0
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
    assert_eq!(part_2(data), 0);
}
