use util::union_find::UnionFind;
use util::Solution;

pub fn solve(input: &str) -> Solution {
    let boxes = input
        .lines()
        .map(|line| {
            let (x, rest) = line.split_once(',').unwrap();
            let (y, z) = rest.split_once(',').unwrap();
            let x = x.parse::<u64>().unwrap();
            let y = y.parse::<u64>().unwrap();
            let z = z.parse::<u64>().unwrap();
            (x, y, z)
        })
        .collect::<Vec<_>>();

    let mut distances = Vec::new();
    for (i, &(x0, y0, z0)) in boxes.iter().enumerate() {
        for (j, &(x1, y1, z1)) in boxes.iter().enumerate().skip(i + 1) {
            let distance = x0.abs_diff(x1).pow(2) + y0.abs_diff(y1).pow(2) + z0.abs_diff(z1).pow(2);
            distances.push((distance, i, j));
        }
    }
    distances.sort_unstable();

    let mut union_find = UnionFind::new(boxes.len() as u32);
    for &(_, i, j) in distances.iter().take(1000) {
        union_find.merge(i as u32, j as u32);
    }

    let mut arrays = vec![0; boxes.len()];
    for i in 0..boxes.len() {
        let j = union_find.find(i as u32);
        arrays[j as usize] += 1;
    }
    arrays.sort_unstable();
    arrays.reverse();
    let part1 = arrays[0..3].iter().product::<u64>();

    let mut part2 = 0;
    let mut counts = vec![1; boxes.len()];
    let mut union_find = UnionFind::new(boxes.len() as u32);
    for &(_, i, j) in distances.iter() {
        let k = union_find.find(i as u32);
        let l = union_find.find(j as u32);

        if k != l {
            union_find.merge(i as u32, j as u32);

            let new = union_find.find(i as u32);
            if k == new {
                counts[k as usize] += counts[l as usize];
            } else {
                counts[l as usize] += counts[k as usize];
            }

            if counts[new as usize] == boxes.len() {
                part2 = boxes[i].0 * boxes[j].0;
                break;
            }
        }
    }

    Solution::from((part1, part2))
}
