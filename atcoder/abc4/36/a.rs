fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    let n = getline().trim().parse::<usize>().unwrap();
    let mut s = getline().trim().to_string();
    while s.len() < n {
        s = "o".to_string() + &s;
    }
    println!("{s}");
}
