use std::{collections::HashMap, sync::LazyLock};

advent_of_code::solution!(2);

static WAYPOINTS: LazyLock<&'static str> = LazyLock::new(|| "roygbv");

pub fn part_one(input: &str) -> Option<u64> {
    let points_iter = input.trim().chars();
    let mut waypoints = WAYPOINTS.chars().cycle();
    let _current_waypoint = waypoints.next().unwrap();
    let mut moves = 0;
    for next_waypoint in points_iter {
        let index = waypoints
            .position(|waypoint| waypoint == next_waypoint)
            .unwrap();
        moves += index + 1;
    }
    moves.try_into().ok()
}

pub fn part_two(input: &str) -> Option<u64> {
    let points_iter = input.trim().chars();
    let mut map_iter = WAYPOINTS.chars().cycle();
    let mut rev_map = WAYPOINTS.chars().rev().cycle();

    let mut reorder_bag: HashMap<char, usize> = HashMap::new();
    for char in points_iter.clone() {
        reorder_bag
            .entry(char)
            .and_modify(|amount| *amount += 1)
            .or_insert(1);
    }

    let mut current_waypoint = map_iter.next().unwrap();
    let mut points = Vec::new();

    while !reorder_bag.is_empty() {
        let mut rev_map = (&mut rev_map).skip_while(|point| *point != current_waypoint);

        let next_waypoint = loop {
            let next = rev_map.next().unwrap();
            if let Some(value) = reorder_bag.get_mut(&next)
                && *value != 0
            {
                *value -= 1;
                if *value == 0 {
                    reorder_bag.remove(&next);
                }
                break next;
            }
        };

        points.push(next_waypoint);
        current_waypoint = next_waypoint;
    }
    let mut waypoints = WAYPOINTS.chars().cycle();
    let _current_waypoint = waypoints.next().unwrap();
    let mut moves = 0;
    for next_waypoint in points.iter() {
        let index = waypoints
            .position(|waypoint| waypoint == *next_waypoint)
            .unwrap();
        moves += index + 1;
    }
    moves.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(23));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(103));
    }
}
