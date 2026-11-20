fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    let s = getline().trim().to_ascii_lowercase().to_string();
    println!("Of{s}");
}
