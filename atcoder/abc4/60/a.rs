fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    let ints = getline().trim().split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    let [n, mut m] = ints[..] else { panic!() };
    let mut ans = 0;
    while m > 0 {
        let r = n % m;
        m = r;
        ans += 1;
    }
    println!("{ans}");
}
