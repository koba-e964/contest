fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    getline();
    let a = getline().trim().chars().collect::<Vec<_>>();
    let b = getline().trim().chars().collect::<Vec<_>>();
    let n = a.len();
    let mut dp = [0; 3];
    for i in 0..n {
        let mut ep = [0; 3];
        let ban = if a[i] == '#' { 2 } else { 0 } | if b[i] == '#' { 1 } else { 0 };
        for b in 0usize..3 {
            if (ban & b) != 0 {
                continue;
            }
            for c in 0..3 {
                if (b & c) != 0 {
                    continue;
                }
                ep[b] = ep[b].max(dp[c] + b.count_ones());
            }
        }
        dp = ep;
    }
    println!("{}", dp.iter().max().unwrap());
}
