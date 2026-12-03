use aoc_util::{Grid, Vec2, vec2};

fn main() {
    let input = include_str!("../input/03.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

fn is_tree(grid: &Grid<u8>, point: Vec2) -> bool {
    matches!(grid.get(point), Some(b'#'))
}

fn is_square_at(grid: &Grid<u8>, (a, b, c, d): (Vec2, Vec2, Vec2, Vec2)) -> bool {
    is_tree(grid, a) && is_tree(grid, b) && is_tree(grid, c) && is_tree(grid, d)
}

fn rotate_points(
    (a, b, c, d): (Vec2, Vec2, Vec2, Vec2),
    size: isize,
) -> Vec<(Vec2, Vec2, Vec2, Vec2)> {
    (0..size)
        .map(|x| {
            (
                a + vec2(x, 0),
                b + vec2(0, x),
                c + vec2(-x, 0),
                d + vec2(0, -x),
            )
        })
        .collect()
}

fn part_1(input: &str) -> i32 {
    let mut count = 0;
    let grid = Grid::from_bytes(input);
    for point in grid.points() {
        if !is_tree(&grid, point) {
            continue;
        }
        for size in 1..grid.width() as isize - point.x {
            let right = point + vec2(size, 0);
            let diag = point + vec2(size, size);
            let down = point + vec2(0, size);
            if is_square_at(&grid, (point, right, diag, down)) {
                count += 1;
            }
        }
    }
    count
}

fn part_2(input: &str) -> i32 {
    let mut count = 0;
    let grid = Grid::from_bytes(input);
    for point in grid.points() {
        for size in 1..grid.width() as isize {
            let right = point + vec2(size, 0);
            let diag = point + vec2(size, size);
            let down = point + vec2(0, size);
            for x in rotate_points((point, right, diag, down), size) {
                if is_square_at(&grid, x) {
                    count += 1;
                }
            }
        }
    }
    count
}

#[test]
fn test_part_1() {
    let data = r"#.#.#
.....
#.#.#
.....
#.#.#
";
    assert_eq!(part_1(data), 5);
}

#[test]
fn test_part_2() {
    let data = r"#######
#######
#######
#######
#######
#######
#######";
    assert_eq!(part_2(data), 196);
}

#[test]
fn test_part_2_001() {
    let data = r".#...
....#
.....
#....
...#.
";
    assert_eq!(part_2(data), 1);
}
