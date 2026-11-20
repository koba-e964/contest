fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

fn main() {
    let mut s = vec![];
    for _ in 0..5 {
        s.push(getline().trim().chars().collect::<Vec<_>>());
    }
    let mut ma = 0;
    let pat = [
        (0, 0, 1, 1),
        (0, 4, 1, -1),
        (0, 0, 0, 1),
        (1, 0, 0, 1),
        (2, 0, 0, 1),
        (3, 0, 0, 1),
        (4, 0, 0, 1),
        (0, 0, 1, 0),
        (0, 1, 1, 0),
        (0, 2, 1, 0),
        (0, 3, 1, 0),
        (0, 4, 1, 0),
    ];
    for (x, y, dx, dy) in pat {
        let mut tmp = 0;
        for i in 0..5 {
            let nx = x + dx * i;
            let ny = y + dy * i;
            if s[nx as usize][ny as usize] == 'o' {
                tmp += 1;
            }
        }
        ma = ma.max(tmp);
    }
    println!("{}", 5 - ma);
}
