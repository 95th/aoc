use std::collections::HashMap;

fn main() {
    let input = include_str!("../input/01.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

fn part_1(input: &str) -> i32 {
    let mut map = HashMap::<u32, u32>::new();
    for line in input.lines() {
        let line = line.parse().unwrap();
        *map.entry(line).or_default() += 1;
    }
    let mut list: Vec<_> = map.into_iter().collect();
    list.sort_by_key(|(_, count)| *count);
    list.iter().rev().map(|(i, _)| i).take(3).product::<u32>() as i32
}

fn part_2(input: &str) -> i32 {
    let mut map = HashMap::<u32, u32>::new();
    for line in input.lines() {
        let line = line.parse().unwrap();
        *map.entry(line).or_default() += 1;
    }
    let mut list: Vec<_> = map.into_iter().collect();
    list.sort_by_key(|(_, count)| *count);
    list.iter().map(|(i, _)| i).take(3).product::<u32>() as i32
}

#[test]
fn test_part_1() {
    let data = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    assert_eq!(part_1(data), 186276);
}

#[test]
fn test_part_2() {
    let data = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    assert_eq!(part_2(data), 193050);
}
