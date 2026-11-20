fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

#[allow(unused)]
trait Bisect<T> {
    fn lower_bound(&self, val: &T) -> usize;
    fn upper_bound(&self, val: &T) -> usize;
}

impl<T: Ord> Bisect<T> for [T] {
    fn lower_bound(&self, val: &T) -> usize {
        let mut pass = self.len() + 1;
        let mut fail = 0;
        while pass - fail > 1 {
            let mid = (pass + fail) / 2;
            if &self[mid - 1] >= val {
                pass = mid;
            } else {
                fail = mid;
            }
        }
        pass - 1
    }
    fn upper_bound(&self, val: &T) -> usize {
        let mut pass = self.len() + 1;
        let mut fail = 0;
        while pass - fail > 1 {
            let mid = (pass + fail) / 2;
            if &self[mid - 1] > val {
                pass = mid;
            } else {
                fail = mid;
            }
        }
        pass - 1
    }
}

fn calc(x: &[i64]) -> (Vec<i64>, Vec<usize>) {
    let mut coo = x.to_vec();
    coo.sort(); coo.dedup();
    let m = coo.len();
    let mut acc = vec![0; m + 1];
    for &x in x {
        let idx = coo.binary_search(&x).unwrap();
        acc[idx + 1] += 1;
    }
    for i in 0..m {
        acc[i + 1] += acc[i];
    }
    (coo, acc)
}

fn main() {
    let ints = getline().trim().split_whitespace()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    let [_h, _w, n, q] = ints[..] else { panic!() };
    let mut rows = vec![];
    let mut cols = vec![];
    for _ in 0..n {
        let ints = getline().trim().split_whitespace()
            .map(|x| x.parse::<i64>().unwrap())
            .collect::<Vec<_>>();
        rows.push(ints[0]);
        cols.push(ints[1]);
    }
    let (rcoo, racc) = calc(&rows);
    let (ccoo, cacc) = calc(&cols);
    for _ in 0..q {
        let ints = getline().trim().split_whitespace()
            .map(|x| x.parse::<i64>().unwrap())
            .collect::<Vec<_>>();
        let (coo, acc) = if ints[0] == 1 { (&rcoo, &racc) } else { (&ccoo, &cacc) };
        let lo = coo.lower_bound(&ints[1]);
        let hi = coo.upper_bound(&ints[2]);
        println!("{}", acc[hi] - acc[lo]);
    }
}
