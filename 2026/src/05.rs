use std::collections::HashSet;

fn main() {
    let input = include_str!("../input/05.txt");
    println!("Part 1: {}", part_1(input));
    println!("Part 2: {}", part_2(input));
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Digit(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn new(s: &str) -> Self {
        if s == "oct" {
            Self::Octal
        } else if s == "bksp" {
            Self::Backspace
        } else if let Some(rest) = s.strip_prefix('*') {
            Self::Mul(rest.parse().unwrap())
        } else if let Some(rest) = s.strip_prefix('/') {
            Self::Div(rest.parse().unwrap())
        } else if let Some((a, b)) = s.split_once("->") {
            Self::Replace(a.parse().unwrap(), b.parse().unwrap())
        } else {
            Self::Digit(s.parse().unwrap())
        }
    }

    fn apply(self, value: i32) -> i32 {
        match self {
            Button::Digit(digit) => {
                if value == 0 {
                    digit as i32
                } else {
                    value * 10 + digit as i32
                }
            }
            Button::Mul(digit) => value * digit as i32,
            Button::Div(digit) => value / digit as i32,
            Button::Replace(from_digit, to_digit) => {
                if value == 0 {
                    return if from_digit == 0 { to_digit as i32 } else { 0 };
                }

                let mut old = value;
                let mut new = 0;
                let mut i = 0;
                while old > 0 {
                    let old_digit = old % 10;
                    let digit = if old_digit == from_digit as i32 {
                        to_digit as i32
                    } else {
                        old_digit
                    };
                    old = old / 10;
                    new += digit * 10_i32.pow(i);
                    i += 1;
                }
                new
            }
            Button::Octal => format!("{:o}", value).parse().unwrap(),
            Button::Backspace => value / 10,
        }
    }
}

fn eval(buttons: &[Button]) -> i32 {
    let mut value = 0;
    for button in buttons {
        value = button.apply(value);
    }
    value
}

fn solver(
    buttons: &[Button],
    i: usize,
    max: usize,
    curr: &mut Vec<Button>,
    result: &mut HashSet<i32>,
) {
    result.insert(eval(&curr));
    if i == max {
        return;
    }

    for button in buttons {
        curr.push(*button);
        solver(buttons, i + 1, max, curr, result);
        curr.pop();
    }
}

fn part_1(input: &str) -> i32 {
    let buttons: Vec<_> = input
        .trim_matches(&[']', '['])
        .split("] [")
        .map(Button::new)
        .collect();

    let mut out = HashSet::new();
    solver(&buttons, 0, 3, &mut Vec::new(), &mut out);
    out.into_iter().sum()
}

fn solver_2(buttons: &[Button], curr: i32, button: Button, result: &mut HashSet<i32>) {
    let value = button.apply(curr);
    if value > 9999 {
        return;
    }

    if !result.insert(value) {
        return;
    }
    for button in buttons {
        solver_2(buttons, value, *button, result);
    }
}

fn part_2(input: &str) -> i32 {
    let buttons: Vec<_> = input
        .trim_matches(&[']', '['])
        .split("] [")
        .map(Button::new)
        .collect();

    let mut out = HashSet::new();
    for button in buttons.iter() {
        solver_2(&buttons, 0, *button, &mut out);
    }
    out.into_iter().sum()
}

#[test]
fn test_part_1() {
    let data = r"[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part_1(data), 4268);
}

#[test]
fn test_part_2() {
    let data = r"[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part_2(data), 35332647);
}
