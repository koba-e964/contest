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
    let n = getline().trim().parse::<usize>().unwrap();
    let a = getline().trim().split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    let b = getline().trim().split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    let mut lo = 0;
    let mut hi = n;
    while lo < hi && a[lo] == b[lo] {
        lo += 1;
    }
    while lo < hi && a[hi - 1] == b[hi - 1] {
        hi -= 1;
    }
    if lo == hi {
        println!("Yes");
        return;
    }
    let mut al = a[lo..hi].to_vec();
    al.rotate_left(1);
    let mut ar = a[lo..hi].to_vec();
    ar.rotate_right(1);
    let view = &b[lo..hi];
    println!("{}", yn(a == *view || al == *view || ar == *view));
}
