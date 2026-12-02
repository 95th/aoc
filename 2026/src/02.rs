use std::collections::HashMap;

fn main() {
    let input = include_str!("../input/02.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

fn part_1(program: &str) -> i32 {
    let mut colors = "oygbvr".bytes().cycle();

    let mut dist = 0;
    for p in program.trim().bytes() {
        while let Some(c) = colors.next() {
            dist += 1;
            if c == p {
                break;
            }
        }
    }
    dist
}

fn part_2(program: &str) -> i32 {
    let mut map = HashMap::<u8, i32>::new();
    for p in program.bytes() {
        *map.entry(p).or_default() += 1;
    }

    let colors = "oygbvr";
    let mut dist = 0;
    let mut gap = 0;
    for c in colors.bytes().rev() {
        if let Some(&count) = map.get(&c) {
            dist += count * colors.len() as i32 - gap;
            gap = 1;
        } else {
            gap += 1;
        }
    }
    dist
}

#[test]
fn test_part_1() {
    let data = r"obbvb";
    assert_eq!(part_1(data), 16);
}

#[test]
fn test_part_2() {
    let data = r"rybryb";
    assert_eq!(part_2(data), 32);
}

#[test]
fn test_part_2_test_2() {
    let data = r"vrvbvg";
    assert_eq!(part_2(data), 33);
}

#[test]
fn test_part_2_test_3() {
    let data = r"groovyyoyo";
    assert_eq!(part_2(data), 55);
}

#[test]
fn test_part_2_test_4() {
    let data = r"roygbvroygbvroygbv";
    assert_eq!(part_2(data), 103);
}
