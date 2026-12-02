use std::collections::HashMap;

fn main() {
    let input = include_str!("./input.txt");
    let ordered_lists = order_lists(input);
    let part1 = part1(ordered_lists.clone());
    dbg!(part1);
    let part2 = part2(ordered_lists);
    dbg!(part2);
}

fn order_lists(input: &str) -> HashMap<&str, i32> {
    let mut map: HashMap<&str, i32> = HashMap::new();

    for line in input.lines() {
        if (map.contains_key(line)){
            map.insert(line, map.get(line).unwrap() + 1);
        }
        else {
        map.insert(line, 1);
        }
    }

    map
}

fn part1(input: HashMap<&str, i32>) -> i32 {
    let mut total = 1;

    let mut frequencies: Vec<_> = input.iter().collect();
    frequencies.sort_by(|a, b| b.1.cmp(a.1));
    frequencies.iter().take(3).for_each(|(k, _)| total *= k.parse::<i32>().unwrap());

    total
}

fn part2(input: HashMap<&str, i32>) -> i32 {
    let mut total = 1;

    let mut frequencies: Vec<_> = input.iter().collect();
    frequencies.sort_by(|a, b| a.1.cmp(b.1));
    frequencies.iter().take(3).for_each(|(k, _)| total *= k.parse::<i32>().unwrap());

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = "57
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
        let order = order_lists(input);
        let result = part1(order);
        assert_eq!(result, 186276);
    }

    #[test]
    fn it_works_part2() {
        let input = "57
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
        let order = order_lists(input);
        let result = part2(order);
        assert_eq!(result, 193050);
    }
}