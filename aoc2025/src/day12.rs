use util::grid::Grid;
use util::Solution;

pub fn solve(input: &str) -> Solution {
    let mut part1 = 0;

    let sections = input.split("\n\n").collect::<Vec<_>>();
    let presents = sections
        .iter()
        .take(sections.len() - 1)
        .map(|section| {
            let (_, shape) = section.split_once(':').unwrap();
            let shape = shape.trim();

            let height = shape.lines().count() as u32;
            let width = shape.lines().next().unwrap().chars().count() as u32;
            let mut grid = Grid::new(width, height);

            for (y, line) in shape.lines().enumerate() {
                for (x, c) in line.chars().enumerate() {
                    grid.set(x as u32, y as u32, c == '#');
                }
            }

            grid
        })
        .collect::<Vec<_>>();
    let mut spaces = sections
        .last()
        .unwrap()
        .lines()
        .map(|line| {
            let (dim, presents) = line.split_once(':').unwrap();
            let (x, y) = dim.split_once('x').unwrap();
            let x = x.parse::<u32>().unwrap();
            let y = y.parse::<u32>().unwrap();

            let presents = presents
                .split_ascii_whitespace()
                .map(|idx| idx.parse::<usize>().unwrap())
                .collect::<Vec<_>>();
            (x, y, presents)
        })
        .collect::<Vec<_>>();

    for (width, height, present_indices) in spaces.iter_mut() {
        let needed_tiles = present_indices
            .iter()
            .enumerate()
            .fold(0, |accum, (i, &count)| {
                let grid = &presents[i];

                let mut tiles = 0;
                for y in 0..grid.height() {
                    for x in 0..grid.width() {
                        if let Some(true) = grid.get_at(x, y) {
                            tiles += 1;
                        }
                    }
                }

                accum + (tiles * count)
            });

        if needed_tiles as u32 <= (*width * *height) {
            part1 += 1;
        }
        continue;
    }

    Solution::from(part1)
}
