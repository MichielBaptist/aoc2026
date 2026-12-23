use std::collections::VecDeque;

pub fn day_6(inp: &str) {
    timed_part!(1, part_1(inp));
}

const SIZE: usize = 41;
const N: usize = SIZE * SIZE;

type Graph = [[usize; 4]; N];

fn make_graph(inp: &str) -> (Graph, [usize; N]) {
    let mut graph: Graph = [[0; 4]; N];
    let mut count = [0; N];

    let str = std::fs::read_to_string(inp).unwrap();
    str.lines()
        .map(|l| l.split_once('-').unwrap())
        .map(|(i, c)| (i, c.split(',')))
        .for_each(|(i, cs)| {
            let key = i.parse::<usize>().unwrap();
            let kidx = key - 1;
            cs.for_each(|c| {
                let connection = c.parse::<usize>().unwrap();
                let cidx = connection - 1;

                // key -> connection inserts
                graph[kidx][count[kidx]] = cidx;
                count[kidx] += 1;

                graph[cidx][count[cidx]] = kidx;
                count[cidx] += 1;
            });
        });

    (graph, count)
}

fn compute_distance(g: &Graph, count: &[usize; N], di: &mut [usize], i: usize) {
    // bfs
    let mut visited = [false; N];
    let mut queue = VecDeque::new();
    queue.push_back((i, 0));

    while let Some((next, depth)) = queue.pop_front() {
        // ignore already visited
        if visited[next] {
            continue;
        }

        // set depth
        di[next] = depth;

        // add neigbours
        let n_neighbours = count[next];
        let neighbours = &g[next];

        for n in 0..n_neighbours {
            queue.push_back((neighbours[n], depth + 1));
        }

        // mark visited
        visited[next] = true;
    }
}

fn next_candidate(cs: &[bool; N], priority: &Vec<usize>) -> Option<usize> {
    // rules:
    // 1. prefer low cound nodes (100% certain to eliminate)
    // 2. prefer high lower bounds ??

    priority.iter().find(|&&i| cs[i]).map(|e| *e)

    // cs.iter().position(|&b| b)
}

fn part_1(inp: &str) -> usize {
    let (graph, count) = make_graph(inp);

    // Strategy:
    // Keep a lower bound for each node i:
    // the maximum distance from i to any node j (distance
    // is defined as the minimum distance from i to j).
    //
    // Keep track of a "distance matrix", then when
    // we compute the distance from node i to all other
    // nodes we update the lower bounds:
    // 1. L(j) = max(L(j), d(j, i), e(i) - d(j, i))
    //    - L(j)           current lower bound
    //    - d(j, i)        newly computed distance (see def of e(j))
    //    - e(i) - d(j, i) by definition of e(.)
    //
    // We can use the lower as follows
    // 1. We can ignore any candidate j where: L(j) > U(p) for some p
    // 2. We can ignore any candidate j where: L(j) > SIZE
    let mut lb = [usize::MIN; N]; // lower bound
    let mut di = vec![0; N * N];
    let mut candidates = [true; N];
    let mut found_idx = 0;

    // get count sorted
    let mut sorted = (0..N).collect::<Vec<usize>>();
    sorted.sort_by_key(|i| count[*i]);

    while let Some(idx) = next_candidate(&candidates, &sorted) {
        // println!(
        //     "Trying candidate: {idx}. Available: {} ",
        //     candidates.iter().map(|b| *b as usize).sum::<usize>()
        // );
        // for i in 0..N {
        //     if !candidates[i] {
        //         continue;
        //     }
        //     println!("[{i:<4}] {:<5} {:<4} {:<4}", candidates[i], lb[i], ub[i]);
        // }

        // update distance matrix
        let mut row = &mut di[idx * N..];
        compute_distance(&graph, &count, &mut row, idx);

        // compute max of new distances
        let new_distances = &di[idx * N..(idx + 1) * N];
        let e = new_distances.iter().max().unwrap();

        if *e == SIZE - 1 {
            found_idx = idx;
            break;
        }

        // update lower bound
        for i in 0..N {
            lb[i] = *[lb[i], new_distances[i], e - new_distances[i]]
                .iter()
                .max()
                .unwrap();
        }

        for (i, l) in lb.iter().enumerate() {
            candidates[i] = candidates[i] && (*l <= SIZE - 1);
        }
    }

    // Note: since during parsing I'm cheating a bit
    // and using the id - 1, when we find the index
    // we need to add 1 to it
    found_idx + 1
}
