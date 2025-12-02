use crate::util;

const DAY: &str = "02";

pub fn solve(use_example_input: bool) {
    let input = util::get_string_from_input(DAY, use_example_input);

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i32 {
    let ranges = input_to_ranges(input);

    ranges.iter().map(|r| r.count_invalids()).sum()
}

fn part2(input: &str) -> i32 {
    0
}

struct Range {
    start: i32,
    end: i32,
}

impl Range {
    fn count_invalids(&self) -> i32 {
        let mut id_sum = 0;

        for num in self.start..(self.end + 1) {
            if self.is_invalid(num) {
                println!("Invalid number found: {}", num);
                id_sum += num;
            }
        }

        id_sum
    }

    fn is_invalid(&self, num: i32) -> bool {
        let num_str = num.to_string();

        if num_str.len() % 2 != 0 {
            return false;
        }

        let (first_half, second_half) = num_str.split_at(num_str.len() / 2);

        first_half == second_half
    }
}

fn input_to_ranges(input: &str) -> Vec<Range> {
    input
        .lines()
        .next()
        .map(|line| {
            line.split(',')
                .map(|part| {
                    let mut bounds = part.split('-');
                    let start = bounds
                        .next()
                        .unwrap()
                        .parse::<i32>()
                        .expect("Invalid number");
                    let end = bounds
                        .next()
                        .unwrap()
                        .parse::<i32>()
                        .expect("Invalid number");
                    Range { start, end }
                })
                .collect()
        })
        .unwrap()
}
