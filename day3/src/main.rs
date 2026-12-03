fn part1(grid: &[Vec<char>]) -> usize {
    let mut count = 0;
    for (r_idx, r) in grid.iter().enumerate() {
        for (c_idx, tile) in r.iter().enumerate() {
            if tile == &'.' {
                continue;
            }
            for col_candidate_idx in c_idx + 1..grid[0].len() {
                if grid[r_idx][col_candidate_idx] == '.' {
                    continue;
                }
                if let Some(row) = grid.get(r_idx + (col_candidate_idx - c_idx))
                    && row[c_idx] == '#'
                    && row[col_candidate_idx] == '#'
                {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(grid: &[Vec<char>]) -> usize {
    let tree_positions: Vec<(isize, isize)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r_idx, r)| {
            r.iter()
                .enumerate()
                .filter(|(_, c)| c == &&'#')
                .map(|(c_idx, _)| (r_idx as isize, c_idx as isize))
                .collect::<Vec<_>>()
        })
        .collect();
    let mut count = 0;
    for tree_pos in &tree_positions {
        for tree_pos2 in &tree_positions {
            let diff1 = tree_pos.0 - tree_pos2.0;
            let diff2 = tree_pos.1 - tree_pos2.1;
            // count only rotated and don't double count
            if diff1 <= 0 || diff2 <= 0 || tree_pos == tree_pos2 {
                continue;
            }
            if tree_positions.contains(&(tree_pos2.0 + diff2, tree_pos2.1 - diff1))
                && tree_positions.contains(&(tree_pos.0 + diff2, tree_pos.1 - diff1))
            {
                count += 1;
            }
        }
    }
    count + part1(grid)
}

fn main() {
    let input = include_str!("../input.txt");
    let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    println!("{}", part1(&grid));
    println!("{}", part2(&grid));
}
