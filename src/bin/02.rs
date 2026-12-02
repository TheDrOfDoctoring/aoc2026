use advent_of_code::Grouping;

advent_of_code::solution!(2);

// r -> o -> y -> g -> b -> v -> r
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Waypoint {
    R = 1,
    O = 2,
    Y = 3,
    G = 4,
    B = 5,
    V = 6,
}

fn to_waypoint(c: char) -> Option<Waypoint> {
    match c {
        'r' => Some(Waypoint::R),  
        'o' => Some(Waypoint::O),
        'y' => Some(Waypoint::Y),  
        'g' => Some(Waypoint::G),  
        'b' => Some(Waypoint::B),  
        'v' => Some(Waypoint::V),    
        _   => None
    }
}

impl Waypoint {

    fn position(&self) -> i8 {
        *self as i8
    }

    fn distance_to(&self, target: Waypoint) -> i64 {
        let val = target.position() - &self.position();
        if val > 0 {
            return val.into();
        } else {
            return (6 + val).into();
        }
    }
}


pub fn part_one(input: &str) -> Option<u64> {
    Some(input.chars()
              .flat_map(to_waypoint)
              .fold(
                (0, Waypoint::R), 
                |(n, current), waypoint| (n+current.distance_to(waypoint), waypoint)
              ).0 as u64)
}

fn to_waypoint_vec(input: impl IntoIterator<Item = Waypoint>) -> Vec<Vec<Waypoint>> {
    input.into_iter().group()
}
fn remove_largest_remaining(from: Waypoint, remaining: &mut Vec<Vec<Waypoint>>) -> (i8, Waypoint) {

    let mut largest = 0;
    for elem in remaining.iter() {
        let m = elem.first().map(|w| from.distance_to(*w)).unwrap_or(0);
        if m > largest {
            largest = m;
        }
    }
    let mut waypoint = Waypoint::R;
    for elem in remaining {
        let m = elem.first().map(|w| from.distance_to(*w)).unwrap_or(0);
        if m == largest {
            waypoint = elem.pop().unwrap_or(Waypoint::R);
        }
    }
    return (largest as i8, waypoint);
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut waypoints = to_waypoint_vec(input.chars().flat_map(to_waypoint));
    let mut current_waypoint = Waypoint::R;
    let mut current_distance: u64 = 0;

    while waypoints.iter().any(|x| !x.is_empty()) {
        let (distance, new) = remove_largest_remaining(current_waypoint, &mut waypoints);
        current_waypoint = new;


        current_distance = current_distance + (distance as u64);
    }
    Some(current_distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(33));
    }
}
