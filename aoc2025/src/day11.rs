use std::collections::HashMap;

use util::Solution;

fn add<'a>(graph: &mut Vec<Vec<u32>>, map: &mut HashMap<&'a str, u32>, name: &'a str) -> u32 {
    if let Some(i) = map.get(name) {
        *i
    } else {
        let i = map.len() as u32;
        graph.push(Vec::new());
        map.insert(name, i);
        i
    }
}

pub fn solve(input: &str) -> Solution {
    let mut part1 = 0;

    let mut graph = Vec::new();
    let mut map = HashMap::new();
    input.lines().for_each(|line| {
        let (from, rest) = line.split_once(": ").unwrap();
        let to = rest
            .split_ascii_whitespace()
            .map(|name| add(&mut graph, &mut map, name))
            .collect::<Vec<_>>();

        let from = add(&mut graph, &mut map, from);
        graph[from as usize] = to;
    });

    let you_node = *map.get("you").unwrap();
    let out_node = *map.get("out").unwrap();
    let svr_node = *map.get("svr").unwrap();
    let fft_node = *map.get("fft").unwrap();
    let dac_node = *map.get("dac").unwrap();

    let mut stack = vec![you_node];
    while let Some(current) = stack.pop() {
        if current == out_node {
            part1 += 1;
            continue;
        }

        for &output in graph[current as usize].iter() {
            stack.push(output);
        }
    }

    let mut mem = HashMap::new();
    let part2 = visit(
        &mut mem, &graph, svr_node, false, false, fft_node, dac_node, out_node,
    );

    Solution::from((part1, part2))
}

fn visit(
    mem: &mut HashMap<(u32, bool, bool), u64>,
    graph: &[Vec<u32>],
    current: u32,
    mut fft: bool,
    mut dac: bool,
    fft_node: u32,
    dac_node: u32,
    out_node: u32,
) -> u64 {
    if current == out_node {
        if fft && dac {
            return 1;
        }
        return 0;
    }

    if let Some(x) = mem.get(&(current, fft, dac)) {
        return *x;
    }

    fft |= current == fft_node;
    dac |= current == dac_node;

    let mut valid_paths = 0;
    for &output in graph[current as usize].iter() {
        valid_paths += visit(mem, graph, output, fft, dac, fft_node, dac_node, out_node);
    }
    mem.insert((current, fft, dac), valid_paths);

    valid_paths
}
