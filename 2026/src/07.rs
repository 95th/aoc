use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use regex::Regex;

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
    Side { twice: &'a str, minus: &'a str },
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
            _ => unreachable!(),
        }
    }

    dfs(&mut map, "SHOVEL")
}

struct UnionFind<'a> {
    map: HashMap<&'a str, &'a str>,
}

impl<'a> UnionFind<'a> {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    fn union(&mut self, a: &'a str, b: &'a str) {
        let a = self.find(a);
        let b = self.find(b);
        self.map.insert(a, b);
    }

    fn find(&mut self, node: &'a str) -> &'a str {
        if let Some(&next) = self.map.get(node)
            && next != node
        {
            let root = self.find(next);
            self.map.insert(node, root);
            root
        } else {
            node
        }
    }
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
            list.push((q, Location::Relative(-x, -y, p)));
        } else if let Some(captures) = re_between.captures(line) {
            let p = captures.get(1).unwrap().as_str();
            let q = captures.get(2).unwrap().as_str();
            let r = captures.get(3).unwrap().as_str();
            list.push((p, Location::Between(q, r)));
            list.push((p, Location::Between(r, q)));
            list.push((r, Location::Side { twice: p, minus: q }));
            list.push((q, Location::Side { twice: p, minus: r }));
        } else {
            unreachable!()
        }
    }

    let mut table = UnionFind::new();
    for ((p1, loc1), (p2, loc2)) in list.iter().copied().tuple_combinations() {
        match (loc1, loc2) {
            (Location::Relative(x1, y1, q1), Location::Relative(x2, y2, q2)) => {
                if x1 == x2 && y1 == y2 {
                    if p1 == p2 {
                        table.union(q1, q2);
                    } else if q1 == q2 {
                        table.union(p1, p2);
                    }
                } else if x1 == -x2 && y1 == -y2 {
                    if p1 == q2 {
                        table.union(q1, p2);
                    } else if q1 == p2 {
                        table.union(p1, q2);
                    }
                }
            }
            (Location::Between(q1, r1), Location::Between(q2, r2)) => {
                if q1 == q2 && r1 == r2 {
                    table.union(p1, p2);
                } else if p1 == p2 && r1 == r2 {
                    table.union(q1, r2);
                } else if p1 == p2 && q1 == q2 {
                    table.union(r1, r2);
                }
            }
            _ => {}
        }
    }

    let mut map = HashMap::<&str, Vec<Location>>::new();
    for (p, loc) in list {
        let p = table.find(p);
        let loc = match loc {
            Location::Absolute(x, y) => Location::Absolute(x, y),
            Location::Relative(dx, dy, q) => Location::Relative(dx, dy, table.find(q)),
            Location::Between(q, r) => Location::Between(table.find(q), table.find(r)),
            Location::Side { twice, minus } => Location::Side {
                twice: table.find(twice),
                minus: table.find(minus),
            },
        };
        map.entry(p).or_default().push(loc);
    }

    struct Dfs<'a> {
        map: HashMap<&'a str, Vec<Location<'a>>>,
        seen: HashSet<&'a str>,
        path: Vec<(&'a str, Location<'a>)>,
    }

    impl<'a> Dfs<'a> {
        fn check_node(&mut self, node: &'a str) -> Option<(isize, isize)> {
            if let Some(x) = self.map.get(node) {
                if let [Location::Absolute(x, y)] = x[..] {
                    return Some((x, y));
                }
            }

            if !self.seen.insert(node) {
                return None;
            }
            // println!("Path: {:?} | Checking", self.path);
            if let Some(locations) = self.map.get(node).cloned() {
                for location in locations {
                    self.path.push((node, location));
                    if let Some(x) = self.check_location(node, location) {
                        println!("Path: {:?} | Found result = {x:?}", self.path);
                        self.path.pop();
                        return Some(x);
                    }
                    self.path.pop();
                }
            }
            // println!("Path: {:?} | No solution", self.path);
            None
        }

        fn check_location(&mut self, p: &'a str, location: Location<'a>) -> Option<(isize, isize)> {
            match location {
                Location::Absolute(x, y) => Some((x, y)),
                Location::Relative(dx, dy, q) => {
                    let (x, y) = self.check_node(q)?;
                    let x = x + dx;
                    let y = y + dy;
                    self.map.insert(p, vec![Location::Absolute(x, y)]);
                    Some((x, y))
                }
                Location::Between(q, r) => {
                    let (x1, y1) = self.check_node(q)?;
                    let (x2, y2) = self.check_node(r)?;
                    let x = (x1 + x2) / 2;
                    let y = (y1 + y2) / 2;
                    self.map.insert(p, vec![Location::Absolute(x, y)]);
                    Some((x, y))
                }
                Location::Side { twice, minus } => {
                    let (x1, y1) = self.check_node(twice)?;
                    let (x2, y2) = self.check_node(minus)?;
                    let x = 2 * x1 - x2;
                    let y = 2 * y1 - y2;
                    self.map.insert(p, vec![Location::Absolute(x, y)]);
                    Some((x, y))
                }
            }
        }
    }

    let mut dfs = Dfs {
        map,
        seen: HashSet::new(),
        path: Vec::new(),
    };
    dfs.check_node("X").unwrap()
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
