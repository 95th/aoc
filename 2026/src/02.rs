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
    let mut colors = "oygbvr".bytes().cycle();

    let mut program: Vec<u8> = program.trim().bytes().collect();
    program.sort_by_cached_key(|c| b"rvbgyo".iter().position(|x| x == c));

    let mut dist = 0;
    for p in program.iter().copied() {
        while let Some(c) = colors.next() {
            dist += 1;
            if c == p {
                break;
            }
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
