fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    let s = getline().trim().chars().collect::<Vec<_>>();
    let t = getline().trim().chars().collect::<Vec<_>>();
    let u = getline().trim().chars().collect::<Vec<_>>();
    for i in 0..2 {
        for j in 0..2 {
            if u[0] == s[i] && u[1] == t[j] {
                println!("Yes");
                return;
            }
        }
    }
    println!("No");
}
