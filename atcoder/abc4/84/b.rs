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
    if a.iter().all(|&x| x != 9) {
        println!("-1");
    } else {
        println!("{}", a.iter().min().unwrap());
    }
}
