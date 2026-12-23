use std::{collections::HashSet, fs::read_to_string};

#[derive(PartialEq, Debug, Clone, Copy)]
enum ButtonPress {
    Value(u32),
    Multiplication(u32),
    Division(u32),
    Replace(char, char),
    Octal,
    Backspace,
    None,
}

fn main() {
    let input = read_to_string("fixtures/day05/input.txt").expect("file to exist");
    let button_presses = serialize(&input);

    let mut numbers: HashSet<u32> = HashSet::new();
    let initial_presses: Vec<&ButtonPress> = button_presses
        .iter()
        .filter(|press| matches!(press, ButtonPress::Value(_) | ButtonPress::None))
        .collect();
    for a in initial_presses {
        for b in &button_presses {
            for c in &button_presses {
                let mut number = 0;
                for x in [a, b, c] {
                    number = press_button(number, *x);
                }
                numbers.insert(number);
            }
        }
    }

    let sum: u32 = numbers.iter().sum();
    println!(
        "Sum of all distinct numbers from combinations of three buttons is {}",
        sum
    );
}

fn serialize(input: &str) -> Vec<ButtonPress> {
    let mut presses: Vec<ButtonPress> = input
        .split_whitespace()
        .map(|s| segment_to_button(s))
        .collect();
    presses.push(ButtonPress::None);
    presses
}

fn press_button(state: u32, button_press: ButtonPress) -> u32 {
    match button_press {
        ButtonPress::Value(a) => match state {
            0 => a,
            _ => format!("{}{}", state.to_string(), a)
                .parse::<u32>()
                .unwrap(),
        },
        ButtonPress::Multiplication(a) => state * a,
        ButtonPress::Division(a) => state / a,
        ButtonPress::Replace(a, b) => {
            let replaced: String = state
                .to_string()
                .chars()
                .map(|c| if c == a { b } else { c })
                .filter(|c| !c.is_whitespace())
                .collect();
            replaced
                .parse::<u32>()
                .expect("replacement to be valid int")
        }
        ButtonPress::Octal => format!("{:o}", state).parse::<u32>().unwrap(),
        ButtonPress::Backspace => state
            .to_string()
            .strip_suffix(|c: char| c.is_ascii_digit())
            .map(|v| if v.is_empty() { "0" } else { v })
            .unwrap()
            .parse::<u32>()
            .unwrap(),
        ButtonPress::None => state,
    }
}

fn segment_to_button(segment: &str) -> ButtonPress {
    match segment {
        s if s.len() == 3 => {
            let v = s
                .strip_circumfix("[", "]")
                .expect("value button to be encapsulated in square brackets")
                .parse::<u32>()
                .expect("string to be a number");
            ButtonPress::Value(v)
        }
        s if s.contains("*") => {
            let v = s
                .strip_circumfix("[*", "]")
                .expect("value button to be encapsulated in square brackets")
                .parse::<u32>()
                .expect("string to be a number");
            ButtonPress::Multiplication(v)
        }
        s if s.contains("/") => {
            let v = s
                .strip_circumfix("[/", "]")
                .expect("value button to be encapsulated in square brackets")
                .parse::<u32>()
                .expect("string to be a number");
            ButtonPress::Division(v)
        }
        s if s.contains("->") => {
            let ab = s
                .strip_circumfix("[", "]")
                .expect("value button to be encapsulated in square brackets");
            let (a, b) = ab
                .split_once("->")
                .map(|v| {
                    let da = v.0.chars().next().unwrap();
                    let db = v.1.chars().next().unwrap();
                    (da, db)
                })
                .unwrap();
            ButtonPress::Replace(a, b)
        }
        "[oct]" => ButtonPress::Octal,
        "[bksp]" => ButtonPress::Backspace,
        s => panic!("Button '{}' was not matched", s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_segment_backspace() {
        let press = segment_to_button("[bksp]");
        assert_eq!(press, ButtonPress::Backspace);
    }

    #[test]
    fn test_segment_octal() {
        let press = segment_to_button("[oct]");
        assert_eq!(press, ButtonPress::Octal);
    }

    #[test]
    fn test_segment_value() {
        let press = segment_to_button("[5]");
        assert_eq!(press, ButtonPress::Value(5));
    }

    #[test]
    fn test_segment_replace() {
        let press = segment_to_button("[1->2]");
        assert_eq!(press, ButtonPress::Replace('1', '2'));
    }

    #[test]
    fn test_segment_division() {
        let press = segment_to_button("[/2]");
        assert_eq!(press, ButtonPress::Division(2));
    }

    #[test]
    fn test_segment_multiply() {
        let press = segment_to_button("[*2]");
        assert_eq!(press, ButtonPress::Multiplication(2));
    }

    #[test]
    fn test_press_button_backspace() {
        let press = press_button(52, ButtonPress::Backspace);
        assert_eq!(press, 5);
    }

    #[test]
    fn test_press_button_backspace_single_digit() {
        let press = press_button(5, ButtonPress::Backspace);
        assert_eq!(press, 0);
    }

    #[test]
    fn test_press_button_backspace_none() {
        let press = press_button(0, ButtonPress::Backspace);
        assert_eq!(press, 0);
    }

    #[test]
    fn test_press_button_octal() {
        let press: u32 = press_button(press_button(123, ButtonPress::Octal), ButtonPress::Octal);
        assert_eq!(press, 255);
    }

    #[test]
    fn test_press_button_value() {
        let press = press_button(50, ButtonPress::Value(5));
        assert_eq!(press, 505);
    }

    #[test]
    fn test_press_button_value_none() {
        let press = press_button(0, ButtonPress::Value(5));
        assert_eq!(press, 5);
    }

    #[test]
    fn test_press_button_replace() {
        let press = press_button(123, ButtonPress::Replace('2', '5'));
        assert_eq!(press, 153);
    }

    #[test]
    fn test_press_button_replace_none() {
        let press = press_button(123, ButtonPress::Replace('5', '5'));
        assert_eq!(press, 123);
    }

    #[test]
    fn test_press_button_replace_zero() {
        let press = press_button(0, ButtonPress::Replace('0', '9'));
        assert_eq!(press, 9);
    }

    #[test]
    fn test_press_button_division() {
        let press = press_button(10, ButtonPress::Division(2));
        assert_eq!(press, 5);
    }

    #[test]
    fn test_press_button_division_floor() {
        let press = press_button(9, ButtonPress::Division(2));
        assert_eq!(press, 4);
    }

    #[test]
    fn test_press_button_multiply() {
        let press = press_button(10, ButtonPress::Multiplication(2));
        assert_eq!(press, 20);
    }
}
