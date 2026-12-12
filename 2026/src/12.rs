use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use aoc_util::{Dir, Grid, Vec2, vec2};
use itertools::Itertools;

fn main() {
    let input = include_str!("../input/12.txt");
    println!("Part 1: {}", part_1(input));
}

struct Room {
    template: Grid<char>,
    cost: HashMap<(Dir, Dir), u64>,
}

fn min_dist(room: &Grid<char>, start: Vec2, end: Vec2) -> Option<u64> {
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    let mut seen = room.with_fill(false);
    while let Some((p, dist)) = queue.pop_front() {
        if p == end {
            return Some(dist);
        }
        if seen[p] {
            continue;
        }
        seen[p] = true;
        for q in room.neighbors(p) {
            if room[q] == '.' {
                queue.push_back((q, dist + 1));
            }
        }
    }
    None
}

fn calc_costs(room: &Grid<char>) -> HashMap<(Dir, Dir), u64> {
    let h = room.height() as isize;
    let points = [
        (Dir::Left, vec2(0, h / 2)),
        (Dir::Up, vec2(h / 2, 0)),
        (Dir::Right, vec2(h - 1, h / 2)),
        (Dir::Down, vec2(h / 2, h - 1)),
    ];

    let mut map = HashMap::<(Dir, Dir), u64>::new();
    for (a, b) in points.into_iter().tuple_combinations() {
        if let Some(dist) = min_dist(room, a.1, b.1) {
            map.insert((a.0, b.0), dist);
            map.insert((b.0, a.0), dist);
        }
    }
    map
}

fn dfs(
    rooms: &HashMap<char, Room>,
    name: char,
    depth: u8,
    start: Dir,
    end: Dir,
    cache: &mut HashMap<(char, u8, Dir, Dir), Option<u64>>,
) -> Option<u64> {
    if let Some(&cost) = cache.get(&(name, depth, start, end)) {
        return cost;
    }
    let cost = dfs_uncached(rooms, name, depth, start, end, cache);
    cache.insert((name, depth, start, end), cost);
    cost
}

fn dfs_uncached(
    rooms: &HashMap<char, Room>,
    name: char,
    depth: u8,
    start_side: Dir,
    end_side: Dir,
    cache: &mut HashMap<(char, u8, Dir, Dir), Option<u64>>,
) -> Option<u64> {
    if depth == 0 {
        return rooms[&name].cost.get(&(start_side, end_side)).copied();
    }

    let mut heap = BinaryHeap::new();
    let mut seen = HashSet::<(Vec2, Dir)>::new();
    let mut end = HashSet::new();

    let room = &rooms[&name].template;
    let h = room.height() as isize;
    for i in 0..h {
        let start_pos = match start_side {
            Dir::Up => vec2(i, 0),
            Dir::Down => vec2(i, h - 1),
            Dir::Left => vec2(0, i),
            Dir::Right => vec2(h - 1, i),
        };
        let end_pos = match end_side {
            Dir::Up => vec2(i, 0),
            Dir::Down => vec2(i, h - 1),
            Dir::Left => vec2(0, i),
            Dir::Right => vec2(h - 1, i),
        };
        heap.push((Reverse(0), start_pos, start_side));
        end.insert((end_pos, end_side));
    }

    while let Some((Reverse(dist), pos, side)) = heap.pop() {
        if !room.has(pos) {
            continue;
        }
        if !seen.insert((pos, side)) {
            continue;
        }
        if end.contains(&(pos, side)) {
            return Some(dist);
        }
        for new_side in Dir::all() {
            if new_side != side {
                let cost = dfs(rooms, room[pos], depth - 1, side, new_side, cache);
                if let Some(cost) = cost {
                    heap.push((Reverse(dist + cost), pos, new_side));
                }
            }
        }
        heap.push((Reverse(dist + 1), pos + side.unit_vector(), side.inverse()));
    }
    None
}

fn part_1(input: &str) -> u64 {
    let mut rooms = HashMap::new();
    for room in input.split("\n\n\n") {
        let (room, template, expansion) = room.split("\n\n").collect_tuple().unwrap();
        let template = Grid::from_chars(template);
        let expansion = Grid::from_chars(expansion);
        let cost = calc_costs(&expansion);
        rooms.insert(room.as_bytes()[6] as char, Room { template, cost });
    }

    dfs(&rooms, 'T', 9, Dir::Left, Dir::Right, &mut HashMap::new()).unwrap()
}

#[test]
fn test_part_1() {
    let data = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;
    assert_eq!(part_1(data), 19472200);
}
