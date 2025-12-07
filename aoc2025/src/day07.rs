use std::collections::{HashMap, HashSet};

use util::grid::Grid;
use util::Solution;

pub fn solve(input: &str) -> Solution {
    let mut grid = Grid::new(
        input.lines().next().unwrap().len() as u32,
        input.lines().count() as u32,
    );
    let mut start_x = 0;
    let mut start_y = 0;
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            let kind = match c {
                '.' => false,
                '^' => true,
                'S' => {
                    start_x = x as u32;
                    start_y = y as u32;
                    false
                }
                _ => panic!(),
            };
            grid.set(x as u32, y as u32, kind);
        }
    }

    let mut part1 = 0;
    let mut next = Vec::new();
    let mut current = vec![(start_x, start_y)];
    let mut visited = HashSet::new();
    while !current.is_empty() {
        for &(x, y) in current.iter() {
            if !visited.insert((x, y)) {
                continue;
            }

            match grid.get_at(x, y) {
                Some(true) => {
                    if x > 0 {
                        next.push((x - 1, y));
                    }
                    next.push((x + 1, y));
                    part1 += 1;
                }
                Some(false) => next.push((x, y + 1)),
                None => (),
            }
        }
        current.clear();
        std::mem::swap(&mut current, &mut next);
    }

    let mut to_visit = (0..grid.width())
        .map(|x| (x, grid.height() - 1, 1))
        .collect::<Vec<_>>();

    let mut part2 = 0;
    let mut nodes: HashMap<(u32, u32), Node> = HashMap::new();
    while let Some((x, mut y, timelines)) = to_visit.pop() {
        part2 = u64::max(part2, timelines);

        while y > 0 {
            if let Some(true) = grid.get_at(x, y) {
                break;
            }

            if let Some(true) = grid.get_at_offset(x, y, -1, 0) {
                let node = nodes.entry((x - 1, y)).or_default();
                node.right = Some(timelines);
                if x - 1 == 0 {
                    node.left = Some(0);
                }

                if let Some(left) = node.left {
                    to_visit.push((x - 1, y - 1, left + timelines));
                }
            }
            if let Some(true) = grid.get_at_offset(x, y, 1, 0) {
                let node = nodes.entry((x + 1, y)).or_default();
                node.left = Some(timelines);
                if x + 1 == grid.width() - 1 {
                    node.right = Some(0);
                }

                if let Some(right) = node.right {
                    to_visit.push((x + 1, y - 1, timelines + right));
                }
            }

            y -= 1;
        }
    }

    Solution::from((part1, part2))
}

#[derive(Default, Debug)]
struct Node {
    left: Option<u64>,
    right: Option<u64>,
}
