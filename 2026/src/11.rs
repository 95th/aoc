use regex::Regex;

fn main() {
    let input = include_str!("../input/11.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

enum Cond {
    None,
    Less(isize),
    Greater(isize),
}

enum Instr {
    Add(isize, Cond),
    Sub(isize, Cond),
}

impl Instr {
    fn parse(input: &str) -> Vec<Self> {
        let re_add = Regex::new(r#"acc = acc \+ ([-]?\d+)( if acc ([<>]) ([-]?\d+))?"#).unwrap();
        let re_sub = Regex::new(r#"acc = ([-]?\d+) \- acc( if acc ([<>]) ([-]?\d+))?"#).unwrap();

        let mut out = Vec::new();
        for line in input.lines() {
            let instr = if let Some(capture) = re_add.captures(line) {
                let value = capture.get(1).unwrap().as_str();
                let value = value.parse().unwrap();
                let cond = if let Some(cond) = capture.get(3) {
                    let op = cond.as_str();
                    let cond_value = capture.get(4).unwrap().as_str();
                    let cond_value = cond_value.parse().unwrap();
                    if op == ">" {
                        Cond::Greater(cond_value)
                    } else {
                        Cond::Less(cond_value)
                    }
                } else {
                    Cond::None
                };
                Instr::Add(value, cond)
            } else if let Some(capture) = re_sub.captures(line) {
                let value = capture.get(1).unwrap().as_str();
                let value = value.parse().unwrap();
                let cond = if let Some(cond) = capture.get(3) {
                    let op = cond.as_str();
                    let cond_value = capture.get(4).unwrap().as_str();
                    let cond_value = cond_value.parse().unwrap();
                    if op == ">" {
                        Cond::Greater(cond_value)
                    } else {
                        Cond::Less(cond_value)
                    }
                } else {
                    Cond::None
                };
                Instr::Sub(value, cond)
            } else {
                unreachable!()
            };
            out.push(instr)
        }
        out
    }

    fn eval(&self, acc: isize) -> isize {
        match self {
            Instr::Add(value, cond) => {
                if cond.check(acc) {
                    acc + value
                } else {
                    acc
                }
            }
            Instr::Sub(value, cond) => {
                if cond.check(acc) {
                    value - acc
                } else {
                    acc
                }
            }
        }
    }
}

impl Cond {
    fn check(&self, acc: isize) -> bool {
        match *self {
            Cond::None => true,
            Cond::Less(other) => acc < other,
            Cond::Greater(other) => acc > other,
        }
    }
}

fn part_1(input: &str) -> isize {
    let mut acc = 2026;
    for instr in Instr::parse(input) {
        acc = instr.eval(acc);
    }
    acc
}

fn part_2(input: &str) -> i32 {
    0
}

#[test]
fn test_part_1() {
    let data = r"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    assert_eq!(part_1(data), 3545);
}

#[test]
fn test_part_2() {
    let data = r"";
    assert_eq!(part_2(data), 0);
}
