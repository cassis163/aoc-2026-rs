use std::fs::read_to_string;

enum Color {
    Known(char),
    Unknown,
}

fn main() {
    let input = read_to_string("fixtures/day04/input.txt").expect("file to exist");
    let barcodes: Vec<&str> = input.lines().filter(|l| !l.is_empty()).collect();
    let instructions: u32 = barcodes.iter().map(|b| get_instructions(b)).sum();
    println!("Total number of required instructions is {}", instructions);

    let big_barcode = barcodes.join("");
    let big_instructions = get_instructions(big_barcode.as_str());
    println!(
        "Total number of required instructions for big barcode is {}",
        big_instructions
    );
}

fn get_instructions(barcode: &str) -> u32 {
    if barcode.len() == 1 {
        return 1;
    }

    let chars: Vec<char> = barcode.chars().collect();
    for l in 1..barcode.len() {
        let mut pattern: Vec<Color> = chars
            .iter()
            .take(l)
            .filter(|c| !c.is_whitespace())
            .map(|c| map_color(*c))
            .collect();
        let remaining_chars = chars[l..].to_vec();
        if pattern_holds(&mut pattern, &remaining_chars) {
            return pattern.len() as u32;
        }
    }

    barcode.len() as u32
}

fn pattern_holds(pattern: &mut Vec<Color>, remaining_chars: &Vec<char>) -> bool {
    for (index, rc) in remaining_chars.iter().enumerate() {
        let pattern_index = index % pattern.len();
        let pattern_color = &pattern[pattern_index];
        match pattern_color {
            Color::Known(c) => {
                if *rc == '?' {
                    continue;
                }
                if *c != *rc {
                    return false;
                }
            }
            Color::Unknown => {
                if *rc != '?' {
                    pattern[pattern_index] = Color::Known(*rc);
                }
            }
        }
    }

    true
}

fn map_color(color: char) -> Color {
    match color {
        '?' => Color::Unknown,
        c => Color::Known(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_instruction(barcode: &str, expected: u32) {
        let actual = get_instructions(barcode);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_get_instruction_simple() {
        assert_instruction("rgbrgbrgb", 3);
    }

    #[test]
    fn test_get_instruction_wildcard_cut_off_but_all_colors_used() {
        assert_instruction("?rv", 2);
    }

    #[test]
    fn test_get_instruction_wildcard_repeat() {
        assert_instruction("o??v???y", 5);
    }

    #[test]
    fn test_get_instruction_wildcard_one() {
        assert_instruction("??b?????", 1);
    }

    #[test]
    fn test_get_instruction_wildcard_long() {
        assert_instruction("??bg?v??", 4);
    }

    #[test]
    fn test_get_instruction_wildcard_only() {
        assert_instruction("???", 1);
    }
}
