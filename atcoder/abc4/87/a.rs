fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    let ints = getline().trim().split_whitespace()
        .map(|x| x.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    let [a, b] = ints[..] else { panic!() };
    println!("{}", if a * 254 > b * 100 {
        "A"
    } else {
        "B"
    });
}
