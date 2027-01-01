fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

const INF: i32 = 1 << 28;

fn calc(g: &[Vec<(usize, usize)>], bits: usize) -> i32 {
    let mut que = std::collections::VecDeque::new();
    let n = g.len();
    let mut dist = vec![INF; n];
    que.push_back((0, 0));
    while let Some((d, v)) = que.pop_front() {
        if dist[v] <= d {
            continue;
        }
        dist[v] = d;
        for &(w, c) in &g[v] {
            if (bits & 1 << c) != 0 {
                que.push_back((d + 1, w));
            }
        }
    }
    dist[n - 1]
}

fn main() {
    let ints = getline().trim().split_whitespace()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    let [n, m, y] = ints[..] else { panic!() };
    let p = getline().trim().split_whitespace()
        .map(|x| x.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    let mut g = vec![vec![]; n];
    for _ in 0..m {
        let ints = getline().trim().split_whitespace()
            .map(|x| x.parse::<usize>().unwrap() - 1)
            .collect::<Vec<_>>();
        g[ints[0]].push((ints[1], ints[2]));
        g[ints[1]].push((ints[0], ints[2]));
    }
    let mut ans = INF;
    for bits in 0..1 << 8 {
        let mut cost = 0;
        for i in 0..8 {
            if (bits & 1 << i) != 0 {
                cost += p[i];
            }
        }
        if cost <= y as i64 {
            ans = ans.min(calc(&g, bits));
        }
    }
    println!("{}", if ans == INF { -1 } else { ans });
}
