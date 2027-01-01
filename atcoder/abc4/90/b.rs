fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    getline();
    let a = getline().trim().split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    let mut b = getline().trim().split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    let mut ma = 0;
    let n = a.len();
    for _ in 0..n {
        ma = ma.max((0..n).filter(|&i| a[i] == b[i]).count());
        b.rotate_right(1);
    }
    println!("{ma}");
}
