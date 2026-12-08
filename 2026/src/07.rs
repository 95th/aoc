use std::collections::HashMap;

use regex::Regex;
use z3::{
    Solver,
    ast::{Int, Real},
};

fn main() {
    let input = include_str!("../input/07.txt");
    println!("Part 1: {:?}", part_1(input));
    println!("Part 2: {:?}", part_2(input));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Location<'a> {
    Absolute(isize, isize),
    Relative(isize, isize, &'a str),
    Between(&'a str, &'a str),
}

fn part_1(input: &str) -> (isize, isize) {
    let re_at = Regex::new(r#"(\w+) is at (\d+),(\d+)"#).unwrap();
    let re_from = Regex::new(r#"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)"#).unwrap();
    let re_between = Regex::new(r#"(\w+) is between (\w+) and (\w+)"#).unwrap();

    let mut map = HashMap::<&str, Location>::new();
    for line in input.lines() {
        if let Some(captures) = re_at.captures(line) {
            let id = captures.get(1).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str();
            let y = captures.get(3).unwrap().as_str();
            map.insert(
                id,
                Location::Absolute(x.parse().unwrap(), y.parse().unwrap()),
            );
        } else if let Some(captures) = re_from.captures(line) {
            let id = captures.get(1).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str();
            let y = captures.get(3).unwrap().as_str();
            let from = captures.get(4).unwrap().as_str();
            map.insert(
                id,
                Location::Relative(x.parse().unwrap(), y.parse().unwrap(), from),
            );
        } else if let Some(captures) = re_between.captures(line) {
            let id = captures.get(1).unwrap().as_str();
            let a = captures.get(2).unwrap().as_str();
            let b = captures.get(3).unwrap().as_str();
            map.insert(id, Location::Between(a, b));
        } else {
            unreachable!()
        }
    }

    fn dfs<'a>(map: &mut HashMap<&'a str, Location<'a>>, node: &'a str) -> (isize, isize) {
        match map[node] {
            Location::Absolute(x, y) => (x, y),
            Location::Relative(x, y, from) => {
                let (x1, y1) = dfs(map, from);
                let x = x + x1;
                let y = y + y1;
                map.insert(node, Location::Absolute(x, y));
                (x, y)
            }
            Location::Between(a, b) => {
                let (x1, y1) = dfs(map, a);
                let (x2, y2) = dfs(map, b);
                let x = (x1 + x2) / 2;
                let y = (y1 + y2) / 2;
                map.insert(node, Location::Absolute(x, y));
                (x, y)
            }
        }
    }

    dfs(&mut map, "SHOVEL")
}

fn part_2(input: &str) -> (isize, isize) {
    let re_at = Regex::new(r#"(\w+) is at (\d+),(\d+)"#).unwrap();
    let re_from = Regex::new(r#"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)"#).unwrap();
    let re_between = Regex::new(r#"(\w+) is between (\w+) and (\w+)"#).unwrap();

    let mut list = Vec::new();

    for line in input.lines() {
        if let Some(captures) = re_at.captures(line) {
            let p = captures.get(1).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str().parse::<isize>().unwrap();
            let y = captures.get(3).unwrap().as_str().parse::<isize>().unwrap();
            list.push((p, Location::Absolute(x, y)));
        } else if let Some(captures) = re_from.captures(line) {
            let p = captures.get(1).unwrap().as_str();
            let x = captures.get(2).unwrap().as_str().parse::<isize>().unwrap();
            let y = captures.get(3).unwrap().as_str().parse::<isize>().unwrap();
            let q = captures.get(4).unwrap().as_str();
            list.push((p, Location::Relative(x, y, q)));
        } else if let Some(captures) = re_between.captures(line) {
            let p = captures.get(1).unwrap().as_str();
            let q = captures.get(2).unwrap().as_str();
            let r = captures.get(3).unwrap().as_str();
            list.push((p, Location::Between(q, r)));
        } else {
            unreachable!()
        }
    }

    fn point(name: &str) -> (Real, Real) {
        let x = Real::new_const(format!("{name}_x"));
        let y = Real::new_const(format!("{name}_y"));
        (x, y)
    }

    fn real(n: isize) -> Real {
        Real::from_int(&Int::from_i64(n as i64))
    }

    let solver = Solver::new();
    for (p, loc) in list {
        let (px, py) = point(p);
        match loc {
            Location::Absolute(x, y) => {
                solver.assert(px.eq(real(x)));
                solver.assert(py.eq(real(y)));
            }
            Location::Relative(dx, dy, q) => {
                let (qx, qy) = point(q);
                solver.assert(px.eq(qx + real(dx)));
                solver.assert(py.eq(qy + real(dy)));
            }
            Location::Between(q, r) => {
                let (qx, qy) = point(q);
                let (rx, ry) = point(r);
                solver.assert((px * real(2)).eq(&(qx + rx)));
                solver.assert((py * real(2)).eq(&(qy + ry)));
            }
        }
    }

    let (x, y) = point("X");
    let [x, y] = solver.solutions([x, y], true).next().unwrap();
    let x = x.approx_f64() as isize;
    let y = y.approx_f64() as isize;
    (x, y)
}

#[test]
fn test_part_1() {
    let data = r"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    assert_eq!(part_1(data), (10185, 13797));
}

// #[test]
// fn test_part_2() {
//     let data = r"";
//     assert_eq!(part_2(data), 0);
// }
