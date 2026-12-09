use aoc_util::{Dir, Grid, Vec2};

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

fn fit(grid: &Grid<char>, p: Vec2) -> Option<char> {
    let mut neighbors: Vec<_> = Dir::all()
        .filter_map(|dir| {
            let n = p.neighbor(dir);
            if grid.has(n) && (has_edge(grid[n], dir) || grid[n] == '.') {
                Some(dir)
            } else {
                None
            }
        })
        .collect();
    if neighbors.len() > 2 {
        neighbors.retain(|&dir| has_edge(grid[p.neighbor(dir)], dir));
    }
    if let [a, b] = neighbors[..] {
        match (a, b) {
            (Dir::Up, Dir::Down) => Some('|'),
            (Dir::Left, Dir::Right) => Some('-'),
            (Dir::Up, Dir::Left) => Some('J'),
            (Dir::Up, Dir::Right) => Some('L'),
            (Dir::Down, Dir::Left) => Some('7'),
            (Dir::Down, Dir::Right) => Some('F'),
            _ => unreachable!(),
        }
    } else {
        None
    }
}

fn cost(tile: char) -> isize {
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

fn part_1(input: &str) -> isize {
    let mut grid = Grid::from_chars(input);
    let points = grid.points().collect::<Vec<_>>();
    loop {
        let mut changed = false;
        for &p in points.iter() {
            if grid[p] != '.' {
                continue;
            }
            if let Some(c) = fit(&grid, p) {
                grid[p] = c;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    let mut sum = 0;
    for p in grid.points() {
        let c = grid[p];
        let cost = (1 + p.x * 1000 + p.y) * cost(c);
        // println!("{p:?} '{}' = {cost}", c as char);
        sum += cost;
    }
    sum
}

fn part_2(input: &str) -> i32 {
    0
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
    assert_eq!(part_2(data), 0);
}
