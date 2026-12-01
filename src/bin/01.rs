use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut ids: Vec<u64> = input
        .lines()
        .map(|string| string.parse::<u64>().expect("Should be ok"))
        .collect();
    ids.sort();
    let ids = the_fold(ids);
    let top_three = ids
        .iter()
        .sorted_by(|(_, count_a), (_, count_b)| Ord::cmp(count_b, count_a))
        .take(3);
    let combined = top_three.map(|(id, _)| id).fold(1, |acc, x| x * acc);
    Some(combined)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut ids: Vec<u64> = input
        .lines()
        .map(|string| string.parse::<u64>().expect("Should be ok"))
        .collect();
    ids.sort();
    let ids = the_fold(ids);
    let top_three = ids
        .iter()
        .sorted_by(|(_, count_a), (_, count_b)| Ord::cmp(count_a, count_b))
        .take(3);
    let combined = top_three.map(|(id, _)| id).fold(1, |acc, x| x * acc);
    Some(combined)
}

fn the_fold(ids: Vec<u64>) -> HashMap<u64, usize> {
    let map: HashMap<u64, usize> = ids.into_iter().fold(HashMap::new(), |mut map, id| {
        map.entry(id).and_modify(|acc| *acc += 1).or_insert(1);
        map
    });
    map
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
