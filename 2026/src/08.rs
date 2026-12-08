use aoc_util::Parse;

fn main() {
    let input = include_str!("../input/08.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

fn part_1(input: &str) -> String {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start: usize = lines.next().unwrap().parse_after_colon::<usize>() - 1;
    let len: usize = lines.next().unwrap().parse_after_colon();

    let mut s: Vec<_> = seed.chars().collect();
    let mut step = 1;
    loop {
        for i in (0..step).rev() {
            s.push(s[step - 1 + i]);
            if s.len() >= start + len {
                return s[start..start + len].iter().collect();
            }
        }
        step += 1;
    }
}

fn part_2(input: &str) -> String {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start: usize = lines.next().unwrap().parse_after_colon::<usize>() - 1 + 100000000000000;
    let len: usize = lines.next().unwrap().parse_after_colon();

    let mut out = String::new();
    for mut i in start..start + len {
        while i >= seed.len() {
            let x = 1.0 + 8.0 * (i - seed.len()) as f64;
            let n = (1.0 + x.sqrt()) / 2.0;
            let n = n.floor() as usize;
            i = 2 * (n - 1) + seed.len() + n * (n - 1) / 2 - i;
        }
        out.push(seed.as_bytes()[i] as char);
    }
    out
}

#[test]
fn test_part_1() {
    let data = r"Seed: abcde
Password start: 60
Password length: 8";
    assert_eq!(part_1(data), "dceacbed");
}

#[test]
fn test_part_2() {
    let data = r"Seed: abcde
Password start: 60
Password length: 8";
    assert_eq!(part_2(data), "edebcaac");
}
