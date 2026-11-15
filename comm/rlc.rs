// Run-length compression
// Verified by:
// - https://atcoder.jp/contests/abc484/submissions/80878335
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
