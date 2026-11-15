include!("rlc.rs");

fn main() {
    assert_eq!(rlc(&[1, 2, 3, 1]), vec![(1, 1), (2, 1), (3, 1), (1, 1)]);
    assert_eq!(rlc(&[1, 1, 1, 1, 1]), vec![(1, 5)]);
    assert_eq!(rlc(&[1, 1, 2, 1, 1]), vec![(1, 2), (2, 1), (1, 2)]);
}
