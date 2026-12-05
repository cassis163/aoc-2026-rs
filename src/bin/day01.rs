use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let lines: Vec<u32> = read_to_string("fixtures/day01/input.txt")
        .expect("Failed to read input file")
        .lines()
        .map(|l| l.parse::<u32>().unwrap())
        .collect();
    let count_by_number = get_count_by_number(lines);
    let top_numbers = get_top_numbers_by_count(&count_by_number, 3, false);
    let product = top_numbers.iter().copied().reduce(|a, b| a * b).unwrap();
    println!("Product of top three is {}", product);

    let bottom_numbers = get_top_numbers_by_count(&count_by_number, 3, true);
    let bottom_product = bottom_numbers.iter().copied().reduce(|a, b| a * b).unwrap();
    println!("Product of bottom three is {}", bottom_product);
}

fn get_top_numbers_by_count(
    count_by_number: &HashMap<u32, u32>,
    x: usize,
    reverse: bool,
) -> Vec<u32> {
    let mut sorted: Vec<(&u32, &u32)> = count_by_number.iter().collect();
    sorted.sort_by(|a, b| {
        let comp = b.1.cmp(a.1);
        if reverse { comp.reverse() } else { comp }
    });
    sorted[0..x].iter().map(|val| *val.0).collect()
}

fn get_count_by_number(lines: Vec<u32>) -> HashMap<u32, u32> {
    let mut top: HashMap<u32, u32> = HashMap::new();
    for line in lines {
        top.entry(line).and_modify(|count| *count += 1).or_insert(1);
    }

    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_count_by_number() {
        let lines = vec![1, 1, 2];
        let count_by_number = get_count_by_number(lines);
        assert_eq!(count_by_number.get(&1).unwrap(), &2);
        assert_eq!(count_by_number.get(&2).unwrap(), &1);
    }

    #[test]
    fn test_get_top_numbers_by_count() {
        let mut map: HashMap<u32, u32> = HashMap::new();
        map.insert(50, 1);
        map.insert(78, 2);
        map.insert(90, 3);
        let top_numbers = get_top_numbers_by_count(&map, 2, false);
        assert_eq!(top_numbers.len(), 2);
        assert_eq!(top_numbers.get(0).unwrap(), &90);
        assert_eq!(top_numbers.get(1).unwrap(), &78);
    }
}
