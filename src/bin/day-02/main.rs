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

fn part1(input: Vec<&str>) -> i32 {
    let mut total = 0;

    let order = vec!["r", "o", "y", "g", "b", "v", "r", "o", "y", "g", "b", "v"];
    let mut start = "r";


    for i in 1..input.len()-1 {
        let looking_for = input[i];

        if looking_for == start {
            total += 6;
        } else {
            let mut looking_for_pos: i32 = order.iter().position(|&x| x == looking_for).unwrap_or(0).try_into().unwrap_or(0);
            let current: i32 = order.iter().position(|&x| x == start).unwrap_or(0).try_into().unwrap_or(0);
            if (looking_for_pos - current) < 0 {
                looking_for_pos += 6;
            }
            total += looking_for_pos - current;
            start = looking_for;
        }
    }

    total
}

fn part2(mut input:Vec<&str>) -> i32 {
    let mut total = 0;

    let order = vec!["r", "o", "y", "g", "b", "v"];
    let mut start = "r";
    let mut looking_for = start;
    let mut max_distance = 6;
    input.remove(0);
    input.remove(input.len()-1);

    while input.len() > 0 {
        max_distance = 6;
        while (!input.contains(&looking_for)){
            let pos_in_order: i32 = order.iter().position(|&x| x == looking_for).unwrap_or(0).try_into().unwrap_or(0);
            let mut next_pos = pos_in_order - 1;
            if (pos_in_order - 1) < 0 {
                next_pos = order.len() as i32 - 1;
            }
            looking_for = order[next_pos as usize];
            max_distance -= 1;
        }
        input.remove(input.iter().position(|&x| x== looking_for).unwrap());
        total += max_distance;
    }

    total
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
        let input = "rybryb";
        let order = order_lists(input);
        let result = part2(order);
        assert_eq!(result, 32);
    }
}