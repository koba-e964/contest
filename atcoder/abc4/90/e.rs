fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    let ints = getline().trim().split_whitespace()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    let k = ints[1];
    let a = getline().trim().split_whitespace()
        .map(|x| x.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    let n = a.len();
    let mut diff = vec![0; n + 1];
    diff[0] = a[0];
    for i in 1..n {
        diff[i] = a[i] - a[i - 1];
    }
    diff[n] = -a[n - 1];

    let mut pos = 0;
    let mut ans = 0;
    for i in 1..n + 1 {
        while pos + k < i {
            let r = diff[pos];
            diff[pos] = 0;
            diff[pos + k] += r;
            ans += r;
            pos += 1;
        }
        while diff[i] < 0 {
            let r = diff[pos].min(-diff[i]);
            diff[pos] -= r;
            diff[i] += r;
            ans += r;
            if diff[pos] == 0 {
                pos += 1;
            }
        }
    }

    println!("{ans}");
}
