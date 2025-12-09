use util::grid::Grid;
use util::Solution;

pub fn solve(input: &str) -> Solution {
    let mut part1 = 0;
    let mut part2 = 0;

    let red_tiles = input
        .lines()
        .map(|line| {
            let (x, y) = line.split_once(',').unwrap();
            let x = x.parse::<u64>().unwrap();
            let y = y.parse::<u64>().unwrap();
            (x, y)
        })
        .collect::<Vec<_>>();

    let mut total_max_x = 0;
    let mut total_max_y = 0;
    let mut rectangles = Vec::new();
    for (i, &(x0, y0)) in red_tiles.iter().enumerate() {
        for &(x1, y1) in red_tiles.iter().skip(i + 1) {
            let min_x = u64::min(x0, x1);
            let max_x = u64::max(x0, x1);
            let min_y = u64::min(y0, y1);
            let max_y = u64::max(y0, y1);

            total_max_x = u64::max(total_max_x, max_x);
            total_max_y = u64::max(total_max_y, max_y);

            let size = min_x.abs_diff(max_x + 1) * min_y.abs_diff(max_y + 1);
            rectangles.push((size, (x0, y0), (x1, y1)));
            part1 = u64::max(part1, size);
        }
    }
    rectangles.sort();

    let mut grid = Grid::new(total_max_x as u32 + 1, total_max_y as u32 + 1);
    for prev_i in 0..red_tiles.len() {
        let i = (prev_i + 1) % red_tiles.len();

        let (x0, y0) = red_tiles[prev_i];
        let (x1, y1) = red_tiles[i];

        let min_x = u64::min(x0, x1);
        let max_x = u64::max(x0, x1);
        let min_y = u64::min(y0, y1);
        let max_y = u64::max(y0, y1);

        for x in min_x..=max_x {
            grid.set(x as u32, y0 as u32, true);
        }
        for y in min_y..=max_y {
            grid.set(x0 as u32, y as u32, true);
        }
    }

    'outer: for &(size, (x0, y0), (x1, y1)) in rectangles.iter().rev() {
        let dir_x = (x1.cast_signed() - x0.cast_signed()).signum();
        let dir_y = (y1.cast_signed() - y0.cast_signed()).signum();

        // Go from x0 to x1, then y0 to y1.
        let mut x = x0;
        let mut on_wall = true;
        while x != x1 {
            if let Some(false) = grid.get_at_offset(x as u32, y0 as u32, dir_x as i32, 0) {
                if !on_wall {
                    x = x.wrapping_add_signed(dir_x);
                    continue;
                }

                // Check if we are going towards the other point, before we are supposed to.
                // This means that we go out of the rectangles.
                if let Some(true) = grid.get_at_offset(x as u32, y0 as u32, 0, dir_y as i32) {
                    if x != x0 {
                        continue 'outer;
                    }
                }
                on_wall = false;
            }

            if let Some(true) = grid.get_at_offset(x as u32, y0 as u32, dir_x as i32, 0) {
                if !on_wall {
                    on_wall = true;
                }
            }

            x = x.wrapping_add_signed(dir_x);
        }

        let mut y = y0;
        let mut on_wall = true;
        while y != y1 {
            if let Some(false) = grid.get_at_offset(x1 as u32, y as u32, 0, dir_y as i32) {
                if !on_wall {
                    y = y.wrapping_add_signed(dir_y);
                    continue;
                }

                // Check if we are going towards the other point, before we are supposed to.
                // This means that we go out of the rectangles.
                if let Some(true) = grid.get_at_offset(x1 as u32, y as u32, dir_x as i32, 0) {
                    continue 'outer;
                }
                on_wall = false;
            }

            if let Some(true) = grid.get_at_offset(x1 as u32, y as u32, 0, dir_y as i32) {
                if !on_wall {
                    on_wall = true;
                }
            }

            y = y.wrapping_add_signed(dir_y);
        }

        // Go from y0 to y1, then x0 to x1.
        let mut y = y0;
        let mut on_wall = true;
        while y != y1 {
            if let Some(false) = grid.get_at_offset(x0 as u32, y as u32, 0, dir_y as i32) {
                if !on_wall {
                    y = y.wrapping_add_signed(dir_y);
                    continue;
                }

                // Check if we are going towards the other point, before we are supposed to.
                // This means that we go out of the rectangles.
                if let Some(true) = grid.get_at_offset(x0 as u32, y as u32, dir_x as i32, 0) {
                    if y != y0 {
                        continue 'outer;
                    }
                }
                on_wall = false;
            }

            if let Some(true) = grid.get_at_offset(x0 as u32, y as u32, 0, dir_y as i32) {
                if !on_wall {
                    on_wall = true;
                }
            }

            y = y.wrapping_add_signed(dir_y);
        }

        let mut x = x0;
        let mut on_wall = true;
        while x != x1 {
            if let Some(false) = grid.get_at_offset(x as u32, y1 as u32, dir_x as i32, 0) {
                if !on_wall {
                    x = x.wrapping_add_signed(dir_x);
                    continue;
                }

                // Check if we are going towards the other point, before we are supposed to.
                // This means that we go out of the rectangles.
                if let Some(true) = grid.get_at_offset(x as u32, y1 as u32, 0, dir_y as i32) {
                    continue 'outer;
                }
                on_wall = false;
            }

            if let Some(true) = grid.get_at_offset(x as u32, y1 as u32, dir_x as i32, 0) {
                if !on_wall {
                    on_wall = true;
                }
            }

            x = x.wrapping_add_signed(dir_x);
        }
        part2 = size;
        break;
    }

    Solution::from((part1, part2))
}
