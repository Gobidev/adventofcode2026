const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn distance(cur: char, next: char) -> usize {
    let p1 = ORDER.iter().position(|c| c == &cur).unwrap();
    let p2 = ORDER.iter().position(|c| c == &next).unwrap();
    if p2 > p1 {
        p2 - p1
    } else {
        ORDER.len() - (p1 - p2)
    }
}

fn part1(input: &str) -> usize {
    input
        .chars()
        .fold((0, 'r'), |(dis, pos), next| {
            (dis + distance(pos, next), next)
        })
        .0
}

fn part2(input: &str) -> usize {
    let mut total_distance = 0;
    let mut instructions: Vec<_> = input.chars().collect();
    let mut cur = 'r';
    while !instructions.is_empty() {
        let max = instructions
            .iter().enumerate()
            .map(|(idx, i)| ((idx, i), distance(cur, *i)))
            .max_by(|(_, d1), (_, d2)| d1.cmp(d2))
            .unwrap();
        total_distance += max.1;
        cur = *max.0.1;
        instructions.remove(max.0.0);
    }
    total_distance
}

fn main() {
    let input = include_str!("../input.txt").trim();
    println!("{}", part1(input));
    println!("{}", part2(input));
}
