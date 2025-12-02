use crate::util;

const DAY: &str = "01";

pub fn solve(use_example_input: bool) {
    let input = util::get_string_from_input(DAY, use_example_input);

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i32 {
    let (directions, values): (Vec<&str>, Vec<i32>) = input
        .lines()
        .map(|line| {
            let (dir, val) = line.split_at(1);
            (dir, val.parse::<i32>().unwrap())
        })
        .unzip();

    let mut position = 50;
    let mut count = 0;

    for (dir, val) in directions.iter().zip(values) {
        match *dir {
            "L" => position -= val,
            "R" => position += val,
            _ => panic!("Unknown direction: {}", dir),
        }

        position = (position + 100) % 100;

        if position == 0 {
            count += 1;
        }
    }

    count
}

fn part2(input: &str) -> i32 {
    let (directions, values): (Vec<&str>, Vec<i32>) = input
        .lines()
        .map(|line| {
            let (dir, val) = line.split_at(1);
            (dir, val.parse::<i32>().unwrap())
        })
        .unzip();

    let mut position = 50;
    let mut count = 0;

    for (dir, val) in directions.iter().zip(values) {
        match *dir {
            "L" => {
                let crosses = ((position - 1) as i32).div_euclid(100)
                    - ((position - val - 1) as i32).div_euclid(100);
                count += crosses;
                position = ((position - val) % 100 + 100) % 100;
            }
            "R" => {
                let crosses =
                    ((position + val) as i32).div_euclid(100) - (position as i32).div_euclid(100);
                count += crosses;
                position = (position + val) % 100;
            }
            _ => panic!("Unknown direction: {}", dir),
        }
    }

    count
}
