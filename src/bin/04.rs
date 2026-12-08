advent_of_code::solution!(4);

fn matches(input: impl Iterator<Item = char>, target: &str) -> bool {
    input
        .zip(target.chars())
        .all(|(i, t)| i == t || i == '?' || t == '?')
}

fn cycle_matches(input: &str, target: &str, size: usize) -> bool {
    let mut ins: Vec<char> = input.chars().collect();
    for (i, c) in target.chars().enumerate() {
        if c == '?' {
            continue;
        }
        let x = i % size;
        let v = &mut ins[x];
        if *v == '?' {
            *v = c;
        }
    }
    matches(ins.into_iter().cycle(), target)
}

fn find_instructions_for_line(line: &str) -> u64 {
    let mut instruction = String::new();
    let mut size: u64 = 1;
    let chars = line.chars();
    for c in chars {
        instruction.push(c);
        if cycle_matches(instruction.as_str(), line, size as usize) {
            return size;
        }
        size += 1;
    }
    size
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.lines().map(find_instructions_for_line).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let pruned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    Some(find_instructions_for_line(&pruned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
