fn main() {
    let input = include_str!("./input.txt");
    let ordered_lists = order_lists(input);
    let part1 = part1(ordered_lists.clone());
    dbg!(part1);
    let part2 = part2(ordered_lists);
    dbg!(part2);
}

fn order_lists(input: &str) -> Vec<&str> {
    let mut map: Vec<&str> = Vec::new();

    input.lines().into_iter().next().unwrap().split("").for_each(|x| map.push(x));

    map
}

fn part1(input: Vec<&str>) -> usize {
    let mut total = 0;

    let order = vec!["r", "o", "y", "g", "b", "v"];
    let mut start = "r";


    for i in 1..input.len()-1 {
        let looking_for = input[i];

        if looking_for == start {
            total += order.len();
        } else {
            let looking_for_pos = order.iter().position(|&x| x == looking_for).unwrap_or(0) +1;
            let current = order.iter().position(|&x| x == start).unwrap_or(0)+1;
            total += looking_for_pos.abs_diff(current);
            start = looking_for;
        }
    }

    total
}

fn part2(_input: Vec<&str>) -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = "vbgyor";
        let order = order_lists(input);
        let result = part1(order);
        assert_eq!(result, 30);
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