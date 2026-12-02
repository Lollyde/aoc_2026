advent_of_code::solution!(2);

fn parse(input: &str) -> Vec<u64> {
    input.chars().map(|c| {
        match c {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => 9
        }
    }).filter(|n| *n != 9)
    .collect()
}
pub fn part_one(input: &str) -> Option<u64> {
    let mut current = 0;
    let mut result= 0;
    for next in parse(input).iter() {
        if *next > current {
            result += next - current;
        } else {
            result += (next + 6) - current;
        }
        current = *next;
    }
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let program = parse(input);
    let len = program.len() as u64;
    Some(6*len - 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }
}
