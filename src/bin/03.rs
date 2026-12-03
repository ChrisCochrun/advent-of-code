advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let map: Vec<Vec<_>> = input.lines().map(|line| line.chars().collect()).collect();
    dbg!(&map);
    for (line_index, line) in map.iter().enumerate() {
        for (char_index, char) in line.iter().enumerate() {
            if *char == '#' {
                let rest_of_line = line.split_at(char_index).1;
            }
        }
    }
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        1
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

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
