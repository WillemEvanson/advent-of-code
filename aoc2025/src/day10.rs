use std::collections::HashMap;

use util::bit_set::BitSet;
use util::Solution;

pub fn solve(input: &str) -> Solution {
    let mut part1 = 0;
    let mut part2 = 0;
    for line in input.lines() {
        let (indicators, rest) = line.split_once(' ').unwrap();
        let (buttons, remainder) = rest.split_once('{').unwrap();

        let to_hit = indicators[1..indicators.len() - 1]
            .chars()
            .map(|c| c == '#')
            .collect::<Vec<_>>();

        let buttons = buttons
            .trim()
            .split(' ')
            .map(|button| {
                let button = &button[1..button.len() - 1];
                button
                    .split(',')
                    .map(|num| num.parse::<usize>().unwrap())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        let mut button_combos = Vec::new();
        let mut stack = vec![(
            0,
            0,
            BitSet::new(to_hit.len() as u32),
            vec![0u16; to_hit.len()],
        )];
        while let Some((idx, pressed, lights, joltages)) = stack.pop() {
            if idx == buttons.len() {
                button_combos.push((pressed, lights, joltages));
                continue;
            }

            let mut new_lights = lights.clone();
            let mut new_joltages = joltages.clone();
            for &activation in buttons[idx].iter() {
                new_lights.toggle(activation as u32);
                new_joltages[activation] += 1;
            }

            stack.push((idx + 1, pressed + 1, new_lights, new_joltages));
            stack.push((idx + 1, pressed, lights, joltages));
        }
        button_combos.sort_by_key(|(pressed, _, _)| u16::MAX - *pressed);
        button_combos.remove(button_combos.len() - 1);

        // Part 1
        for (pressed, lights, _) in button_combos.iter().rev() {
            if lights
                .iter()
                .zip(to_hit.iter())
                .all(|(on, target)| on == *target)
            {
                part1 += *pressed as u64;
                break;
            }
        }

        // Part 2
        let target_joltages = remainder[..remainder.len() - 1]
            .split(',')
            .map(|num| num.parse::<u16>().unwrap())
            .collect::<Vec<u16>>();

        let mut button_map: HashMap<BitSet, Vec<(u16, Vec<u16>)>> = HashMap::new();
        for (pressed, lights, joltages) in button_combos {
            button_map
                .entry(lights)
                .or_default()
                .push((pressed, joltages));
        }

        let mut best = u64::MAX;
        let mut cache = HashMap::new();
        let mut stack = vec![(0, target_joltages.clone(), 0)];
        while let Some((presses, joltages, depth)) = stack.pop() {
            if presses as u64 >= best {
                continue;
            }

            let min_presses = 2u16.pow(depth) * *joltages.iter().max().unwrap();
            if (presses + min_presses) as u64 >= best {
                continue;
            }

            if !cache.contains_key(&joltages) {
                cache.insert(joltages.clone(), presses);
            } else {
                let cost = cache.get_mut(&joltages).unwrap();
                if presses >= *cost {
                    continue;
                }
                *cost = presses;
            }

            if joltages.iter().all(|val| *val == 0) {
                best = u64::min(best, presses as u64);
                continue;
            }

            let mut need_toggled = BitSet::new(target_joltages.len() as u32);
            for i in 0..joltages.len() {
                if joltages[i] % 2 != 0 {
                    need_toggled.set(i as u32);
                }
            }

            if let Some(diffs) = button_map.get(&need_toggled) {
                'combos: for (pressed, joltage_diffs) in diffs {
                    let mut new_joltages = joltages.clone();
                    for i in 0..new_joltages.len() {
                        if let Some(new) = new_joltages[i].checked_sub(joltage_diffs[i]) {
                            new_joltages[i] = new / 2;
                        } else {
                            continue 'combos;
                        }
                    }

                    stack.push((presses + 2u16.pow(depth) * pressed, new_joltages, depth + 1));
                }
            }

            // The joltage values aren't even, so we can't divide them by two.
            if need_toggled.count() != 0 {
                continue;
            }

            // We know that the joltages are even. We can now divide by two and repeat.
            let mut new_joltages = joltages;
            for joltage in new_joltages.iter_mut() {
                *joltage /= 2;
            }

            stack.push((presses, new_joltages, depth + 1));
        }
        part2 += best;
    }

    Solution::from((part1, part2))
}
