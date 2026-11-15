fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

// Run-length compression
fn rlc<T: Copy + PartialEq>(a: &[T]) -> Vec<(T, usize)> {
    let mut res = vec![];
    if a.is_empty() {
        return res;
    }
    let mut cur = a[0];
    let mut cnt = 1;
    for &v in &a[1..] {
        if cur == v {
            cnt += 1;
        } else {
            res.push((cur, cnt));
            cur = v;
            cnt = 1;
        }
    }
    res.push((cur, cnt));
    res
}

fn main() {
    getline();
    let a = getline().trim().split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    let cls = rlc(&a);
    let mut pos = 0;
    let mut ans = 1;
    let mut hm = std::collections::HashMap::new();
    for (val, len) in cls {
        ans += pos as i64;
        pos += len;
        if let Some(&val) = hm.get(&val) {
            ans -= val;
        }
        *hm.entry(val).or_insert(0) += len as i64;
    }
    println!("{ans}");
}
