fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn yn(a: bool) -> &'static str {
    if a {
        "Yes"
    } else {
        "No"
    }
}

fn main() {
    const INF: i32 = 1 << 28;
    let n = getline().trim().parse::<usize>().unwrap();
    let a = getline().trim().split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    let b = getline().trim().split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    let mut dp = vec![[INF; 3]; n + 1];
    dp[0][1] = 0;
    for i in 0..n + 1 {
        for x in 0..3 {
            let me = dp[i][x];
            if i + x == 0 || i + x > n + 1 {
                continue;
            }
            let j = i + x - 1;
            if i < n && j < n && a[i] == b[j] {
                dp[i + 1][x] = dp[i + 1][x].min(me);
            }
            if i < n && x > 0 {
                dp[i + 1][x - 1] = dp[i + 1][x - 1].min(me + 1);
            }
            if j < n && x < 2 {
                dp[i][x + 1] = dp[i][x + 1].min(me + 1);
            }
        }
    }
    let mut tmpa = a.clone();
    let mut tmpb = b.clone();
    tmpa.sort();
    tmpb.sort();
    println!("{}", yn(dp[n][1] <= 2 && tmpa == tmpb));
}
