use util::direction::Direction;
use util::Solution;

pub fn solve(input: &str) -> Solution {
    let mut red_tiles = input
        .lines()
        .map(|line| {
            let (x, y) = line.split_once(',').unwrap();
            let x = x.parse::<u32>().unwrap();
            let y = y.parse::<u32>().unwrap();
            (x, y)
        })
        .collect::<Vec<_>>();
    red_tiles.reverse();

    let mut part1 = 0;
    let mut total_max_x = 0;
    let mut total_max_y = 0;
    let mut rectangles = Vec::new();
    for (i, &(x0, y0)) in red_tiles.iter().enumerate() {
        for &(x1, y1) in red_tiles.iter().skip(i + 1) {
            let min_x = u32::min(x0, x1);
            let max_x = u32::max(x0, x1);
            let min_y = u32::min(y0, y1);
            let max_y = u32::max(y0, y1);

            total_max_x = u32::max(total_max_x, max_x);
            total_max_y = u32::max(total_max_y, max_y);

            let size = min_x.abs_diff(max_x + 1) as u64 * min_y.abs_diff(max_y + 1) as u64;
            rectangles.push((size, (x0, y0), (x1, y1)));
            part1 = u64::max(part1, size);
        }
    }
    rectangles.sort();

    let mut part2 = 0;
    'outer: for &(size, (x0, y0), (x1, y1)) in rectangles.iter().rev() {
        let min_x = u32::min(x0, x1);
        let min_y = u32::min(y0, y1);

        let max_x = u32::max(x0, x1);
        let max_y = u32::max(y0, y1);

        let corners = [
            (min_x, min_y),
            (min_x, max_y),
            (max_x, max_y),
            (max_x, min_y),
        ];
        let output = sutherland_hodgman(red_tiles.clone(), &corners);

        let mut dir = None;
        for i in 0..output.len() {
            let (curr_x, curr_y) = output[i];
            let (next_x, next_y) = output[(i + 1) % output.len()];

            let offset_x = (next_x as i32 - curr_x as i32).signum();
            let offset_y = (next_y as i32 - curr_y as i32).signum();

            let new_dir = match (offset_x, offset_y) {
                (0, 0) => continue,
                (0, -1) => Direction::Up,
                (1, 0) => Direction::Right,
                (0, 1) => Direction::Down,
                (-1, 0) => Direction::Left,
                _ => panic!("invalid line"),
            };

            if let Some(dir) = dir {
                if new_dir != dir && new_dir != dir.left() {
                    continue 'outer;
                }
            }
            dir = Some(new_dir);
        }

        part2 = size;
        break;
    }

    Solution::from((part1, part2))
}

// This implementation of Sutherland-Hodgman does not support diagonal lines.
fn sutherland_hodgman(polygon: Vec<(u32, u32)>, clip: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut output = polygon;
    let mut input = Vec::new();

    for i in 0..clip.len() {
        let from = clip[i];
        let to = clip[(i + 1) % clip.len()];

        std::mem::swap(&mut output, &mut input);
        output.clear();

        for j in 0..input.len() {
            let prev = input[j];
            let cur = input[(j + 1) % input.len()];

            let intersection = intersecting_point(from, to, prev, cur);
            if left_of_line(from, to, cur) {
                if !left_of_line(from, to, prev) {
                    output.push(intersection.unwrap());
                }
                output.push(cur);
            } else if left_of_line(from, to, prev) {
                output.push(intersection.unwrap());
            }
        }
    }

    output
}

fn intersecting_point(
    (from_x, from_y): (u32, u32),
    (to_x, _to_y): (u32, u32),
    (prev_x, prev_y): (u32, u32),
    (cur_x, cur_y): (u32, u32),
) -> Option<(u32, u32)> {
    let line0_vertical = from_x.abs_diff(to_x) == 0;
    let line1_vertical = prev_x.abs_diff(cur_x) == 0;

    if line0_vertical == line1_vertical
        && ((line0_vertical && from_x != cur_x) || (!line0_vertical && from_y != cur_y))
    {
        None
    } else if line0_vertical {
        Some((from_x, prev_y))
    } else {
        Some((prev_x, from_y))
    }
}

fn left_of_line((a_x, a_y): (u32, u32), (b_x, b_y): (u32, u32), (p_x, p_y): (u32, u32)) -> bool {
    let ab_x = b_x as i64 - a_x as i64;
    let ab_y = b_y as i64 - a_y as i64;

    let ap_x = p_x as i64 - a_x as i64;
    let ap_y = p_y as i64 - a_y as i64;

    (ab_x * ap_y) - (ab_y * ap_x) <= 0
}
