fn main() {
    let input = include_str!("../input/04.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

fn is_match(str: &[u8], pat: &mut [u8]) -> bool {
    for (&c, p) in str.iter().zip(pat.iter_mut()) {
        if c == *p || c == b'?' {
            continue;
        }
        if *p == b'?' {
            *p = c;
            continue;
        }
        return false;
    }
    true
}

fn solve(s: &str) -> usize {
    'outer: for size in 1..=s.len() {
        let mut chunks = s.as_bytes().chunks(size);
        let mut pat = chunks.next().unwrap().to_vec();
        for chunk in chunks {
            if !is_match(chunk, &mut pat) {
                continue 'outer;
            }
        }
        return size;
    }
    s.len()
}

fn part_1(input: &str) -> i32 {
    let mut out = 0;
    for s in input.lines() {
        out += solve(s);
    }
    out as i32
}

fn part_2(input: &str) -> i32 {
    solve(&input.replace('\n', "")) as i32
}

#[test]
fn test_part_1() {
    let data = r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    assert_eq!(part_1(data), 16);
}

#[test]
fn test_part_2() {
    let data = r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    assert_eq!(part_2(data), 16);
}
