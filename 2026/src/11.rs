use regex::Regex;

fn main() {
    let input = include_str!("../input/11.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

#[derive(Clone, Copy)]
enum Cond {
    None,
    Less(isize),
    Greater(isize),
}

#[derive(Clone, Copy)]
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

fn part_2(input: &str) -> isize {
    let program = Instr::parse(input);
    let mut ranges = vec![(2026, 2026)];
    for instr in program.iter().rev() {
        for p in std::mem::take(&mut ranges) {
            let (mut n, cond) = match *instr {
                Instr::Add(val, cond) => ((p.0 - val, p.1 - val), cond),
                Instr::Sub(val, cond) => ((val - p.0, val - p.1), cond),
            };
            if n.0 > n.1 {
                n = (n.1, n.0);
            }
            match cond {
                Cond::None => ranges.push(n),
                Cond::Greater(cond_val) => {
                    if p.1 <= cond_val {
                        ranges.push(p);
                    } else if p.0 <= cond_val {
                        ranges.push((p.0, cond_val));
                    }

                    if n.0 > cond_val {
                        ranges.push(n);
                    } else if n.1 > cond_val {
                        ranges.push((cond_val + 1, n.1));
                    }
                }
                Cond::Less(cond_val) => {
                    if p.0 >= cond_val {
                        ranges.push(p);
                    } else if p.1 >= cond_val {
                        ranges.push((cond_val, p.1));
                    }

                    if n.1 < cond_val {
                        ranges.push(n);
                    } else if n.0 < cond_val {
                        ranges.push((n.0, cond_val - 1));
                    }
                }
            }
        }

        ranges.sort_by_key(|r| r.0);
        let mut a = ranges[0];
        for b in std::mem::take(&mut ranges) {
            if a.0 == b.0 {
                a.1 = a.1.max(b.1);
            } else if a.1 + 1 >= b.0 {
                a.1 = b.1
            } else {
                ranges.push(a);
                a = b;
            }
        }
        ranges.push(a);
    }

    ranges.into_iter().map(|r| r.1 - r.0 + 1).sum()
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
    assert_eq!(part_2(data), 40);
}
