fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    getline();
    for c in getline().trim().chars() {
        print!("{} ",
            match c {
                'A' => "Alpha",
                'B' => "Bravo",
                'C' => "Charlie",
                _ => panic!(),
            }
        );
    }
}
