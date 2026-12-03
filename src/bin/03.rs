use std::collections::{HashMap};

advent_of_code::solution!(3);
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Position {
    x: usize,
    y: usize,
}
struct Positions {
    rows: HashMap<usize, Vec<Position>>,
    columns: HashMap<usize, Vec<Position>>, 
}

impl Positions {

    fn get_row(&self, i: usize) -> &[Position] {
        return self.rows.get(&i).map_or(&[], |v| v.as_slice());
    }
    fn get_column(&self, i: usize) -> &[Position] {
        return self.columns.get(&i).map_or(&[], |v| v.as_slice());
    }

    fn has_position(&self, x: usize, y: usize) -> bool{
        return self.get_row(y).iter().any(|p| p.x == x);
    }
}

fn parse(input: &str) -> Positions {
    let lines = input.lines();
    let mut size = 0;
    let mut positions = Vec::new();
    for (y, row) in lines.enumerate() {
        size += 1;
        for(x, c) in row.chars().enumerate() {
            if c == '#' {
                positions.push(Position {
                    x: x,
                    y: y,
                });
            }
        }
    }
    let mut rows = HashMap::new();
    let mut columns = HashMap::new();
    for i in 0..size {
        let row: Vec<Position> = positions.iter().filter(|pos| pos.y == i).copied().collect();
        let column: Vec<Position> = positions.iter().filter(|pos| pos.x == i).copied().collect();
        rows.insert(i, row);
        columns.insert(i, column);
    }
    return Positions {
        rows: rows,
        columns: columns
    };
    
}


fn is_matching(column: &[Position], y1: usize, y2: usize) -> bool {
    return column.iter().any(|pos| pos.y == y1) && column.iter().any(|pos| pos.y == y2);
}

pub fn part_one(input: &str) -> Option<u64> {
    let positions: Positions = parse(input);
    let mut squares = 0;
    for i in 0..positions.rows.len() {
        let row = positions.get_row(i);
        for pos in row {
            let column = positions.get_column(pos.x);
            for col in column {
                if col.y > pos.y {
                    let dist = col.y - pos.y;
                    let next_x = pos.x + dist;
                    let next_column = positions.get_column(next_x);
                    if !next_column.is_empty() && is_matching(next_column, pos.y, col.y) {
                        squares += 1;
                    }
                }
            }
        }
    }

    Some(squares)
}

// its soo slow, O(n^2).

pub fn part_two(input: &str) -> Option<u64> {
    let positions: Positions = parse(input);
    let all: Vec<Position> = positions.rows.values().flatten().copied().collect();
    let mut squares = 0;
    for i in 0..positions.rows.len() {
        let row = positions.get_row(i);
        for pos in row {
            for pos2 in &all {
                if pos2.y > pos.y && pos2.x <= pos.x && pos != pos2 {
                    let horizontal = (pos2.x as i32 - pos.x as i32).abs();
                    let vertical = (pos2.y as i32 - pos.y as i32).abs();
                    let new_x = pos.x + vertical as usize;
                    let new_y = pos.y + horizontal as usize;
                    if positions.has_position(new_x, new_y) {
                        let possible_x = new_x - horizontal as usize;
                        let possible_y = new_y + vertical as usize;
                        if positions.has_position(possible_x, possible_y) {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }
    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(6));
    }
}
