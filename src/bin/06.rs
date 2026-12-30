use std::{collections::HashMap, iter::once, fmt};

use advent_of_code::{Mat33, identity_33};
use itertools::Itertools;

advent_of_code::solution!(6);

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Coordinate(i64, i64);

impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

fn apply_to_coord(mat: Mat33, coord: Coordinate) -> Coordinate {
    let result = mat.multiply_vector([coord.0, coord.1, 1]);
    Coordinate(result[0], result[1])
}

fn flip_vertical(x: i64) -> Mat33 {
    Mat33([[-1, 0, 2 * x], [0, 1, 0], [0,0,1]])
}

fn rotate_90_ccw(x: i64, y: i64) -> Mat33 {
    Mat33([[0, -1, x + y], [1, 0, y - x], [0,0,1]])
}

fn flip_horizontal(y: i64) -> Mat33 {
    Mat33([[1,0,0], [0, -1, 2*y], [0,0,1]])
}

fn parse_line(input: &str) -> Option<(i64, Vec<i64>)> {
    let (left, right) = input.split_once('-')?;

    let n = left.parse().ok();
    let r = right
        .split(',')
        .map(str::parse)
        .collect::<Result<Vec<_>, _>>() // hi sequence
        .ok();
    // cute but stupid
    n.zip(r)
}
fn parse(input: &str) -> HashMap<i64, Vec<i64>> {
    let m: HashMap<i64, Vec<i64>> = input.lines().flat_map(parse_line).collect();
    m.iter()
        .flat_map(|(&n, l)| l.iter().copied().chain(once(n)))
        .unique()
        .map(|n| {
            (
                n,
                m.get(&n)
                    .into_iter()
                    .flatten()
                    .copied()
                    .chain(m.iter().filter(|(_, l)| l.contains(&n)).map(|(&i, _)| i))
                    .collect(),
            )
        })
        .collect()
    // My name is Ozymonadias, look on my iterators, ye Mighty, and despair!
}

fn column_from(border_points: &Vec<i64>, perimeter_point: i64, map: &HashMap<i64, Vec<i64>>) -> impl Iterator<Item = i64> {
    let mut column: Vec<i64> = vec![perimeter_point];
    let mut prev_adj: [i64; 2] = map.get(&perimeter_point).and_then(|l| l.iter().filter(|n| border_points.contains(n)).copied().collect_array()).unwrap_or_default();
    let mut prev: i64 = perimeter_point;
    let mut next: i64 = *map.get(&perimeter_point).and_then(|l| l.iter().find(|n| !border_points.contains(n))).unwrap();

    while !(border_points.contains(&next)) {
        column.push(next);
        let adjacent: Vec<i64> = map.get(&next).map(|l| l.iter().filter(|n| **n != prev).copied().collect()).unwrap_or_default(); 
        prev_adj = map.get(&prev_adj[0]).unwrap_or(&Vec::new()).iter()
            .chain(map.get(&prev_adj[1]).unwrap_or(&Vec::new()))
            .filter(|n| adjacent.contains(n))
            .copied().collect_array().unwrap();

        prev = next;
        next = *adjacent
            .iter()
            .find(|n| !prev_adj.contains(n))
            .unwrap_or(&next);

        if next == prev {
            break;
        }
    }
    column.push(next);
    column.into_iter().unique()
}


fn solve(length: i64, map: HashMap<i64, Vec<i64>>) -> Option<u64> {
    
    let (&corner, adj) = map.iter().find(|(_, x)| x.len() == 2).unwrap();
    let borders: Vec<i64> = map.iter().filter(|(_, x)| x.len() <= 3).map(|(n, _)| *n).collect();
    if let Some(middle_point) = rows_from_corner(length, &map, corner, adj, &borders).0.into_iter().nth((length / 2) as usize) {
        return column_from(&borders, middle_point, &map).nth((length / 2) as usize).map(|x| x as u64);
    }
    None
}

fn build_grid_relative_to(point: i64, coord: &Coordinate, row: Vec<i64>, map: &HashMap<i64, Vec<i64>>, borders: &Vec<i64>) -> HashMap<i64, Coordinate> {
    let mut relative_map: HashMap<i64, Coordinate> = HashMap::new();
    let mut i: usize = 0;
    let corners: Vec<i64> =  map.iter().filter(|(_, x)| x.len() == 2).map(|(n, _)| *n).collect();
    let mut start_height: Option<i64> = None;
    let mut column_x: i64 = 0;
    fn column_for(i: usize, row: &Vec<i64>, map: &HashMap<i64, Vec<i64>>, corners: &Vec<i64>, borders: &Vec<i64>) -> Vec<i64> {
        if corners.contains(&row[i]) {
            let rows = rows_from_corner(row.len() as i64, map, row[i], map.get(&row[i]).unwrap(), borders);
            if rows.0 == *row || rows.0.iter().eq(row.iter().rev()) {
                rows.1  
            } else {
                rows.0
            }
        } else {
            column_from(borders, row[i], map).collect_vec()
        }
    }

    while i < row.len() {
        if let Some(h) = start_height {
            for (j, p) in column_for(i, &row, map, &corners, borders).iter().enumerate() {
                let x = column_x + (i as i64);
                relative_map.insert(*p, Coordinate (x, (j as i64) + h));
            }
            i += 1;
        } else {
            start_height = column_for(i, &row, map, &corners, borders).into_iter().position(|x| x == point).map(|x| x as i64);
            if let Some(j) = start_height {
                column_x = coord.0 - (i as i64);

                i = 0;
                start_height = Some(coord.1 - j);
                continue
            }
            i += 1;
        }
    }
    relative_map.insert(point, *coord);
    relative_map
}

fn build_grid(points: [(i64, Coordinate); 3], map: HashMap<i64, Vec<i64>>) -> HashMap<i64, Coordinate> {
    let (&corner, adj) = map.iter().find(|(_, x)| x.len() == 2).unwrap();
    let borders: Vec<i64> = map.iter().filter(|(_, x)| x.len() <= 3).map(|(n, _)| *n).collect();
    let row = rows_from_corner(grid_length(&map), &map, corner, adj, &borders).0;
    let (ps, origin) = (build_grid_relative_to(points[0].0, &points[0].1, row.clone(), &map, &borders), points[0].1);
    let transforms: Vec<Mat33> = vec![
        identity_33(),
        flip_horizontal(origin.1),
        flip_vertical(origin.0),
        rotate_90_ccw(origin.0, origin.1), rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1))),
        flip_horizontal(origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1)))),flip_horizontal(origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1))),flip_horizontal(origin.1).multiply(rotate_90_ccw(origin.0, origin.1)),
        rotate_90_ccw(origin.0, origin.1).multiply(flip_horizontal(origin.1)),rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(flip_horizontal(origin.1))),rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(flip_horizontal(origin.1)))),
        flip_vertical(origin.0).multiply(rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1)))),flip_vertical(origin.0).multiply(rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1))),flip_vertical(origin.0).multiply(rotate_90_ccw(origin.0, origin.1)),
        rotate_90_ccw(origin.0, origin.1).multiply(flip_vertical(origin.0)),rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(flip_vertical(origin.0))),rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(rotate_90_ccw(origin.0, origin.1).multiply(flip_vertical(origin.0)))),
    ];
    let transform = transforms.iter().find(|transform| check_transform(**transform, *ps.get(&2).unwrap(), points[1].1) && check_transform(**transform, *ps.get(&3).unwrap(), points[2].1));
    ps.into_iter().map(|(k, v)| (k, apply_to_coord(*transform.unwrap_or(&identity_33()), v))).collect()
}

fn check_transform(mat: Mat33, relative: Coordinate, correct: Coordinate) -> bool {
    apply_to_coord(mat, relative) == correct
}

fn grid_length(map: &HashMap<i64, Vec<i64>>) -> i64 {
    let perm: usize = map
        .iter()
        .filter(|(_, x)| x.len() == 3)
        .map(|(n, _)| n)
        .copied()
        .count();
    ((perm / 4) + 2) as i64
}

fn rows_from_corner(length: i64, map: &HashMap<i64, Vec<i64>>, corner: i64, adj: &[i64], borders: &[i64]) -> (Vec<i64>, Vec<i64>) {
    let mut row_1: Vec<i64> = vec![corner];
    let mut row_2: Vec<i64> = vec![corner];
    let push_row = |row: &mut Vec<i64>, mut current: i64, mut prev: i64| -> () {
        let mut i = 0;
        while i < (length - 1) {
            row.push(current);
            let next: &[i64] = map.get(&current).map(Vec::as_slice).unwrap_or(&[]);
            let temp = current;
            current = *next
                .iter()
                .find(|x| **x != prev && borders.contains(x))
                .unwrap_or(&current);
            prev = temp;
            i += 1;
        }
    };
    push_row(&mut row_1, adj[0], corner);
    push_row(&mut row_2, adj[1], corner);
    (row_1, row_2)
}

pub fn part_one(input: &str) -> Option<u64> {
    let map = parse(input);

    solve(grid_length(&map), map)
}

pub fn part_two(input: &str) -> Option<Coordinate> {
    build_grid([(1, Coordinate(47,30)), (2, Coordinate(29,59)), (3, Coordinate(56, 35))],parse(input)).get(&2026).copied()
}

pub fn part_two_t(input: &str) -> Option<Coordinate> {
    build_grid([(1, Coordinate(11,20)), (2, Coordinate(10,22)), (3, Coordinate(12, 20))],  parse(input)).get(&7).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two_t(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(Coordinate(12, 22)));
    }
}
