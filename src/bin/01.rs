use advent_of_code::Grouping;

advent_of_code::solution!(1);


fn to_ids(input: &str) -> Vec<i32> {
    input.lines()
         .flat_map(|line: &str| line.trim().parse::<i32>().ok())
         .collect()
}

fn to_sorted(input: &str) -> Vec<Vec<i32>> {
    let mut vec = to_ids(input).into_iter().group();
    vec.sort_by_key(Vec::len);
    return vec;
}

pub fn part_one(input: &str) -> Option<u64> {

    let n: i32 = to_sorted(input).iter()
                                 .rev()
                                 .take(3)
                                 .map(|x| x.first().unwrap_or(&1))
                                 .product();
    return Some(n.try_into().unwrap());
}

pub fn part_two(input: &str) -> Option<u64> {
    let n: i32 = to_sorted(input).iter()
                                 .take(3)
                                 .map(|x| x.first().unwrap_or(&1))
                                 .product();
    return Some(n.try_into().unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
