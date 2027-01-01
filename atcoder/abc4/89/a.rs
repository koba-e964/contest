fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    let d = getline().trim().parse::<i32>().unwrap();
    println!("{}", 24 - d);
}
