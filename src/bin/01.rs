advent_of_code::solution!(1);

#[derive(Debug)]
struct ID {
    id: u64,
    count: usize
}

fn parse(input: &str) -> Option<Vec<u64>> {
    input.split('\n').rev().skip(1).map(|e| e.parse().ok()).collect()
}

fn process (mut input: Vec<u64>) -> Vec<ID> {
    input.sort();
    let mut result: Vec<ID> = Vec::new();
    let mut data = input.iter();
    let mut current = data.next().unwrap();
    let mut count = 1;
    for next in data {
        if next == current {
            count = count + 1;
        } else {
            result.push(ID{id: *current, count: count});
            count = 1;
            current = next;
        }
    }
    result.push(ID{id: *current, count: count});
    //dbg!(&result);
    result.sort_by(|left, right| left.count.cmp(&right.count));
    result
}

pub fn part_one(input: &str) -> Option<u64> {
    let result = process(parse(input).unwrap());
    dbg!(&result);
    let mut result: Vec<ID> = result.into_iter().rev().take(3).collect();
    dbg!(&result);
    Some(result.iter().fold(1u64, |e, n| e * n.id))
}

pub fn part_two(input: &str) -> Option<u64> {
    let result = process(parse(input).unwrap());

    Some(result.iter().take(3).fold(1u64, |e, n| e * n.id))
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
