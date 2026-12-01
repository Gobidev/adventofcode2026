use std::collections::HashMap;

fn part1(counts: &[(&usize, &usize)]) -> usize {
    counts.iter().rev().take(3).map(|(n, _)| **n).product()
}

fn part2(counts: &[(&usize, &usize)]) -> usize {
    counts.iter().take(3).map(|(n, _)| **n).product()
}

fn main() {
    let input = include_str!("../input.txt");
    let nums: Vec<usize> = input.lines().map(|l| l.parse().unwrap()).collect();
    let counts = nums
        .iter()
        .map(|num| (*num, nums.iter().filter(|n| n == &num).count()))
        .collect::<HashMap<usize, usize>>();
    let mut counts: Vec<_> = counts.iter().collect();
    counts.sort_unstable_by_key(|(_, v1)| *v1);

    println!("{}", part1(&counts));
    println!("{}", part2(&counts));
}
