use std::collections::{HashMap, HashSet};

use glam::{IVec2, UVec2, Vec2};
use itertools::Itertools;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let map: Vec<Vec<_>> = input
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();
    let mut points: Vec<UVec2> = Vec::new();
    for (line_index, line) in map.iter().enumerate() {
        for (char_index, char) in line.iter().enumerate() {
            if *char == '#' {
                let vector = UVec2::new(char_index as u32, line_index as u32);
                points.push(vector);
            }
        }
    }
    let set: HashSet<&UVec2> = points.iter().collect();
    let mut total = 0;
    // dbg!(&points);
    for (y_index, chunk) in &points.iter().chunk_by(|tree| tree.y) {
        for [a, b] in chunk.array_combinations() {
            let distance = b.x - a.x;
            let new_y = a.y + distance;
            let is_square =
                set.contains(&UVec2::new(a.x, new_y)) && set.contains(&UVec2::new(b.x, new_y));
            if is_square {
                total += 1;
            }
            // dbg!(a, b);
        }

        // dbg!(y_index);
    }
    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let map: Vec<Vec<_>> = input
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();
    let mut points: Vec<IVec2> = Vec::new();
    for (line_index, line) in map.iter().enumerate() {
        for (char_index, char) in line.iter().enumerate() {
            if *char == '#' {
                let vector = IVec2::new(char_index as i32, line_index as i32);
                points.push(vector);
            }
        }
    }
    let set: HashSet<&IVec2> = points.iter().collect();
    let mut total = 0;
    // dbg!(&points);
    for [a, b] in points.iter().array_combinations() {
        if !(a.x < b.x && a.y <= b.y) {
            continue;
        }
        let distance = b - a;
        let distance_rotated = IVec2::new(-distance.y, distance.x);
        let is_square =
            set.contains(&(a + distance_rotated)) && set.contains(&(b + distance_rotated));
        if is_square {
            total += 1;
        }
        // dbg!(a, b);
    }
    Some(total as u64)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(
        "#...#
    .....
    .....
    .....
    #...#
    .#..#
    .....
    .....
    .#..#
    .....
    .....
    .....
    .##..
    .##..
    .....
    #.###
    .##.#
    ##.##
    .#.#.
    .##.#
    ",
        4
    )]
    #[case(
        "#..#
.##.
.##.
#..#
",
        2
    )]
    #[case(
        "#...#
    .....
    ..#.#
    .....
    #.#.#
    ",
        2
    )]
    #[case(
        "#...#..
    .......
    ..#...#
    .......
    #...#..
    .......
    ..#...#",
        2
    )]
    #[case(
        ".##..
    .##.#
    .....
    #.##.
    ..##.
    ",
        2
    )]
    #[case(
        "#.#.#
    .....
    #.#.#
    .....
    #.#.#
    ",
        5
    )]
    #[case(
        "#####
    #####
    #####
    #####
    #####
    ",
        30
    )]
    fn test_part_one(#[case] input: impl AsRef<str>, #[case] expected: u64) {
        let result = part_one(input.as_ref());
        // let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(expected));
    }

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#
",
        1
    )]
    #[case(
        ".#...
....#
.....
#....
...#.
",
        1
    )]
    #[case(
        "..#..
.....
#...#
.....
..#..
",
        1
    )]
    #[case(
        "....#..
.......
#......
.......
......#
.......
..#....
",
        1
    )]
    #[case(
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
        6
    )]
    #[case(
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
        6
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#
",
        5
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######
",
        196
    )]
    fn test_part_two(#[case] input: impl AsRef<str>, #[case] expected: u64) {
        let result = part_two(input.as_ref());
        assert_eq!(result, Some(expected));
    }
}
