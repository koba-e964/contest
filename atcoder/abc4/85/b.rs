fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    let ints = getline().trim().split_whitespace()
        .map(|x| x.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    let [n, m] = ints[..] else { panic!() };
    let mut s = vec![];
    for _ in 0..n {
        s.push(getline().trim().chars().collect::<Vec<_>>());
    }
    for i in 0..n {
        if (0..m).all(|j| s[i][j] == 'x') {
            println!("Faucet {}", i + 1);
        }
    }
    for i in 0..m {
        if (0..n).all(|j| s[j][i] == 'x') {
            println!("Drain {}", i + 1);
        }
    }
}
