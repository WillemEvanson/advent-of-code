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

        let mut buttons = buttons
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

        {
            let mut presses = 1;
            let mut next = Vec::new();
            let mut current = vec![vec![false; to_hit.len()]];
            'outer: while !current.is_empty() {
                while let Some(state) = current.pop() {
                    for activations in buttons.iter() {
                        let mut updated = state.clone();
                        for &activation in activations.iter() {
                            updated[activation] = !updated[activation];
                        }

                        if updated == to_hit {
                            part1 += presses;
                            break 'outer;
                        }

                        next.push(updated);
                    }
                }
                std::mem::swap(&mut current, &mut next);
                presses += 1;
            }
        }

        let target_joltage = remainder[..remainder.len() - 1]
            .split(',')
            .map(|num| num.parse::<u16>().unwrap())
            .collect::<Vec<u16>>();

        let mut joltage_affecters = vec![0; target_joltage.len()];
        for button in buttons.iter() {
            for &activation in button {
                joltage_affecters[activation] += 1;
            }
        }

        let min_ref = *joltage_affecters.iter().min().unwrap();
        buttons.sort_by_key(|vec| {
            let mut score = 0;
            for &activation in vec.iter() {
                if joltage_affecters[activation] == min_ref {
                    score += 1;
                }
            }
            score * 100 + vec.len()
        });
        buttons.reverse();

        let max_buttons = *target_joltage.iter().max().unwrap();

        let mut best = u64::MAX;
        let mut stack = vec![(vec![0; buttons.len()], 0, max_buttons)];
        while let Some((buttons_pressed, idx, idx_max)) = stack.pop() {
            let mut presses = 0;
            let mut joltage = vec![0; target_joltage.len()];
            for (i, &count) in buttons_pressed.iter().enumerate() {
                for &activation in buttons[i].iter() {
                    joltage[activation] += count;
                }
                presses += count as u64;
            }

            if presses >= best || lower_bound(&buttons_pressed, &buttons, &target_joltage) >= best {
                continue;
            }

            let mut too_big = false;
            let mut found = true;
            for i in 0..target_joltage.len() {
                if joltage[i] != target_joltage[i] {
                    found = false;

                    if joltage[i] > target_joltage[i] {
                        too_big = true;
                        break;
                    }
                }
            }

            if found {
                best = u64::min(best, presses);
                continue;
            }

            if too_big {
                continue;
            }

            // Branch
            if buttons_pressed[idx] >= idx_max {
                if idx + 1 == buttons.len() {
                    continue;
                }

                // Check that after moving on, we can get a proper solution. This may not be
                // possible if the remaining buttons don't increment a necessary joltage.
                let mut needed = Vec::new();
                for i in 0..target_joltage.len() {
                    if joltage[i] != target_joltage[i] {
                        needed.push(i);
                    }
                }

                for button in buttons.iter().skip(idx + 1) {
                    for &activation in button.iter() {
                        if let Some(i) = needed.iter().position(|idx| *idx == activation) {
                            needed.remove(i);
                        }
                    }
                }

                if !needed.is_empty() {
                    needed.clear();
                    continue;
                }

                let start = 0;
                let end = max_buttons;
                let range = end - start;
                let middle = start + range / 2;

                let mut buttons_pressed2 = buttons_pressed.clone();
                buttons_pressed2[idx + 1] = middle + 1;
                if lower_bound(&buttons_pressed2, &buttons, &target_joltage) < best {
                    stack.push((buttons_pressed2, idx + 1, end));
                }

                stack.push((buttons_pressed, idx + 1, middle));
            } else {
                let start = buttons_pressed[idx];
                let end = idx_max;
                let range = end - start;
                let middle = start + range / 2;

                let mut buttons_pressed2 = buttons_pressed.clone();
                buttons_pressed2[idx] = middle + 1;
                if lower_bound(&buttons_pressed2, &buttons, &target_joltage) < best {
                    stack.push((buttons_pressed2, idx, end));
                }

                stack.push((buttons_pressed, idx, middle));
            }
        }

        part2 += best;
    }

    Solution::from((part1, part2))
}

fn lower_bound(buttons_pressed: &[u16], buttons: &[Vec<usize>], target_joltage: &[u16]) -> u64 {
    let mut presses = 0;
    let mut joltage = vec![0; target_joltage.len()];
    for (i, &count) in buttons_pressed.iter().enumerate() {
        for &activation in buttons[i].iter() {
            joltage[activation] += count;
        }
        presses += count as u64;
    }

    // Really basic lower bound
    let mut remaining = 0;
    for i in 0..target_joltage.len() {
        remaining = u64::max(
            remaining,
            (target_joltage[i].saturating_sub(joltage[i])) as u64,
        );
    }

    presses + remaining
}
