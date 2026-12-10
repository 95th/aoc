use aoc_util::{Dir, Grid, UnionFind, Vec2};
use itertools::Itertools;

fn main() {
    let input = include_str!("../input/09.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

fn has_edge(tile: char, dir: Dir) -> bool {
    match dir {
        Dir::Up => matches!(tile, '|' | 'F' | '7'),
        Dir::Down => matches!(tile, '|' | 'L' | 'J'),
        Dir::Left => matches!(tile, '-' | 'L' | 'F'),
        Dir::Right => matches!(tile, '-' | 'J' | '7'),
    }
}

fn tile_to_dir(tile: char) -> Option<[Dir; 2]> {
    Some(match tile {
        '|' => [Dir::Up, Dir::Down],
        '-' => [Dir::Left, Dir::Right],
        '7' => [Dir::Left, Dir::Down],
        'J' => [Dir::Up, Dir::Left],
        'L' => [Dir::Up, Dir::Right],
        'F' => [Dir::Down, Dir::Right],
        _ => return None,
    })
}

fn tile_for_dir(a: Dir, b: Dir) -> char {
    match (a, b) {
        (Dir::Up, Dir::Down) | (Dir::Down, Dir::Up) => '|',
        (Dir::Left, Dir::Right) | (Dir::Right, Dir::Left) => '-',
        (Dir::Up, Dir::Left) | (Dir::Left, Dir::Up) => 'J',
        (Dir::Up, Dir::Right) | (Dir::Right, Dir::Up) => 'L',
        (Dir::Down, Dir::Left) | (Dir::Left, Dir::Down) => '7',
        (Dir::Down, Dir::Right) | (Dir::Right, Dir::Down) => 'F',
        _ => unreachable!(),
    }
}

fn fit(
    grid: &Grid<char>,
    p: Vec2,
    connected: Option<&UnionFind>,
    allow_connected: bool,
) -> Option<char> {
    let width = grid.width();
    let mut neighbors = Dir::all()
        .filter_map(|dir| {
            let n = p.neighbor(dir);
            if grid.has(n)
                && (has_edge(grid[n], dir)
                    || (grid[n] == '.'
                        && connected.is_none_or(|connected| {
                            !connected.unioned(idx(p, width), idx(n, width)) || allow_connected
                        })))
            {
                Some(dir)
            } else {
                None
            }
        })
        .collect_vec();
    if neighbors.len() > 2 {
        neighbors.retain(|&dir| has_edge(grid[p.neighbor(dir)], dir));
    }
    if let [a, b] = neighbors[..] {
        Some(tile_for_dir(a, b))
    } else {
        None
    }
}

fn get_candidates(
    grid: &Grid<char>,
    p: Vec2,
    connected: &UnionFind,
    allow_connected: bool,
) -> (Vec<Dir>, Vec<Dir>) {
    let width = grid.width();
    let mut required = Vec::new();
    let mut possible = Vec::new();
    for dir in Dir::all() {
        let q = p.neighbor(dir);
        if !grid.has(q) {
            continue;
        }
        if has_edge(grid[q], dir) {
            required.push(dir);
        } else if grid[q] == '.'
            && (!connected.unioned(idx(p, width), idx(q, width)) || allow_connected)
        {
            possible.push(dir);
        }
    }

    (required, possible)
}

fn tile_cost(tile: char) -> isize {
    match tile {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn print_cost(grid: &Grid<char>) -> isize {
    let mut sum = 0;
    for p in grid.points() {
        let c = grid[p];
        let cost = (1 + p.x * 1000 + p.y) * tile_cost(c);
        sum += cost;
    }
    sum
}

fn part_1(input: &str) -> isize {
    let mut grid = Grid::from_chars(input);
    let points = grid.points().collect_vec();
    loop {
        let mut changed = false;
        for &p in points.iter() {
            if grid[p] != '.' {
                continue;
            }
            if let Some(c) = fit(&grid, p, None, false) {
                grid[p] = c;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    print_cost(&grid)
}

fn print(grid: &Grid<char>) {
    for row in grid.rows() {
        for c in row {
            print!(
                "{}",
                match c {
                    '|' => '│',
                    '-' => '─',
                    'F' => '┌',
                    '7' => '┐',
                    'L' => '└',
                    'J' => '┘',
                    _ => *c,
                }
            );
        }
        println!();
    }
    println!();
    println!();
}

fn fill(grid: &mut Grid<char>, connected: &mut UnionFind, p: Vec2, a: Dir, b: Dir) {
    let width = grid.width();
    let c = tile_for_dir(a, b);
    connected.union(idx(p, width), idx(p.neighbor(a), width));
    connected.union(idx(p, width), idx(p.neighbor(b), width));
    grid[p] = c;
}

fn fill_required(grid: &mut Grid<char>, connected: &mut UnionFind) -> bool {
    let mut changed = false;
    let mut remaining = grid.points().filter(|p| grid[*p] == '.').collect_vec();

    while let Some(p) = remaining.pop() {
        let (required, possible) = get_candidates(grid, p, &connected, remaining.is_empty());
        match required[..] {
            [a, b] => {
                fill(grid, connected, p, a, b);
                changed = true;
            }
            [a] => {
                if let [b] = possible[..] {
                    fill(grid, connected, p, a, b);
                    changed = true;
                }
            }
            [] => {
                if let [a, b] = possible[..] {
                    fill(grid, connected, p, a, b);
                    changed = true;
                }
            }
            _ => {}
        }
    }
    changed
}

fn dfs(grid: &Grid<char>, connected: &UnionFind) -> Option<isize> {
    print(&grid);
    let mut grid = grid.clone();
    let mut connected = connected.clone();
    loop {
        let changed = fill_required(&mut grid, &mut connected);
        if !changed {
            break;
        }
    }

    let mut remaining = grid.points().filter(|p| grid[*p] == '.').collect_vec();
    while let Some(p) = remaining.pop() {
        let (required, possible) = get_candidates(&grid, p, &connected, remaining.is_empty());
        match required[..] {
            [a, b] => {
                fill(&mut grid, &mut connected, p, a, b);
                if let Some(cost) = dfs(&grid, &connected) {
                    return Some(cost);
                }
            }
            [a] => {
                for b in possible {
                    fill(&mut grid, &mut connected, p, a, b);
                    if let Some(cost) = dfs(&grid, &connected) {
                        return Some(cost);
                    }
                }
            }
            [] => {
                for (a, b) in possible.into_iter().tuple_combinations() {
                    fill(&mut grid, &mut connected, p, a, b);
                    if let Some(cost) = dfs(&grid, &connected) {
                        return Some(cost);
                    }
                }
            }
            _ => {}
        }
    }

    let p = grid.find(|&c| c != '#');
    let expected = grid.points().filter(|p| grid[*p] != '#').count();
    if connected.member_count(idx(p, grid.width())) == expected {
        let cost = print_cost(&grid);
        Some(cost)
    } else {
        None
    }
}

fn idx(p: Vec2, width: usize) -> usize {
    (p.x + p.y * width as isize) as usize
}

fn part_2(input: &str) -> isize {
    let mut grid = Grid::from_chars(input);
    let mut connected = UnionFind::new(grid.width() * grid.height());
    let width = grid.width();
    for p in grid.points() {
        if let Some([a, b]) = tile_to_dir(grid[p]) {
            let q = p.neighbor(a);
            let r = p.neighbor(b);
            connected.union(idx(p, width), idx(q, width));
            connected.union(idx(p, width), idx(r, width));
        }
    }
    loop {
        let changed = fill_required(&mut grid, &mut connected);
        if !changed {
            break;
        }
    }
    dfs(&grid, &connected).unwrap()
}

#[test]
fn test_part_1() {
    let data = r"...#..
......
F...F.
L..7..
......
...#..";
    assert_eq!(part_1(data), 290521);
}

#[test]
fn test_part_1_2() {
    let data = r"F-7
|#|
L-J";
    assert_eq!(part_1(data), 50104);
}

#[test]
fn test_part_1_3() {
    let data = r"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    assert_eq!(part_1(data), 1853455);
}

#[test]
fn test_part_2() {
    let data = r"...#..
......
F...F.
L..7..
......
...#..";
    assert_eq!(part_2(data), 662985);
}

#[test]
fn test_part_2_2() {
    let data = r"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    assert_eq!(part_2(data), 2663193);
}
