fn getline() -> String {
    let mut ret = String::new();
    std::io::stdin().read_line(&mut ret).unwrap();
    ret
}

/// Verified by https://atcoder.jp/contests/abc198/submissions/21774342
mod mod_int {
    use std::ops::*;
    pub trait Mod: Copy { fn m() -> i64; }
    #[derive(Copy, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
    pub struct ModInt<M> { pub x: i64, phantom: ::std::marker::PhantomData<M> }
    impl<M: Mod> ModInt<M> {
        // x >= 0
        pub fn new(x: i64) -> Self { ModInt::new_internal(x % M::m()) }
        fn new_internal(x: i64) -> Self {
            ModInt { x: x, phantom: ::std::marker::PhantomData }
        }
        pub fn pow(self, mut e: i64) -> Self {
            debug_assert!(e >= 0);
            let mut sum = ModInt::new_internal(1);
            let mut cur = self;
            while e > 0 {
                if e % 2 != 0 { sum *= cur; }
                cur *= cur;
                e /= 2;
            }
            sum
        }
        #[allow(dead_code)]
        pub fn inv(self) -> Self { self.pow(M::m() - 2) }
    }
    impl<M: Mod> Default for ModInt<M> {
        fn default() -> Self { Self::new_internal(0) }
    }
    impl<M: Mod, T: Into<ModInt<M>>> Add<T> for ModInt<M> {
        type Output = Self;
        fn add(self, other: T) -> Self {
            let other = other.into();
            let mut sum = self.x + other.x;
            if sum >= M::m() { sum -= M::m(); }
            ModInt::new_internal(sum)
        }
    }
    impl<M: Mod, T: Into<ModInt<M>>> Sub<T> for ModInt<M> {
        type Output = Self;
        fn sub(self, other: T) -> Self {
            let other = other.into();
            let mut sum = self.x - other.x;
            if sum < 0 { sum += M::m(); }
            ModInt::new_internal(sum)
        }
    }
    impl<M: Mod, T: Into<ModInt<M>>> Mul<T> for ModInt<M> {
        type Output = Self;
        fn mul(self, other: T) -> Self { ModInt::new(self.x * other.into().x % M::m()) }
    }
    impl<M: Mod, T: Into<ModInt<M>>> AddAssign<T> for ModInt<M> {
        fn add_assign(&mut self, other: T) { *self = *self + other; }
    }
    impl<M: Mod, T: Into<ModInt<M>>> SubAssign<T> for ModInt<M> {
        fn sub_assign(&mut self, other: T) { *self = *self - other; }
    }
    impl<M: Mod, T: Into<ModInt<M>>> MulAssign<T> for ModInt<M> {
        fn mul_assign(&mut self, other: T) { *self = *self * other; }
    }
    impl<M: Mod> Neg for ModInt<M> {
        type Output = Self;
        fn neg(self) -> Self { ModInt::new(0) - self }
    }
    impl<M> ::std::fmt::Display for ModInt<M> {
        fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
            self.x.fmt(f)
        }
    }
    impl<M: Mod> ::std::fmt::Debug for ModInt<M> {
        fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
            let (mut a, mut b, _) = red(self.x, M::m());
            if b < 0 {
                a = -a;
                b = -b;
            }
            write!(f, "{}/{}", a, b)
        }
    }
    impl<M: Mod> From<i64> for ModInt<M> {
        fn from(x: i64) -> Self { Self::new(x) }
    }
    // Finds the simplest fraction x/y congruent to r mod p.
    // The return value (x, y, z) satisfies x = y * r + z * p.
    fn red(r: i64, p: i64) -> (i64, i64, i64) {
        if r.abs() <= 10000 {
            return (r, 1, 0);
        }
        let mut nxt_r = p % r;
        let mut q = p / r;
        if 2 * nxt_r >= r {
            nxt_r -= r;
            q += 1;
        }
        if 2 * nxt_r <= -r {
            nxt_r += r;
            q -= 1;
        }
        let (x, z, y) = red(nxt_r, r);
        (x, y - q * z, z)
    }
} // mod mod_int

macro_rules! define_mod {
    ($struct_name: ident, $modulo: expr) => {
        #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $struct_name {}
        impl mod_int::Mod for $struct_name { fn m() -> i64 { $modulo } }
    }
}
const MOD: i64 = 998_244_353;
define_mod!(P, MOD);
type MInt = mod_int::ModInt<P>;

fn construct_dfa(nfa: &[Vec<Vec<usize>>]) -> Vec<[u32; 2]> {
    assert_eq!(nfa[0].len(), 2);
    let n = nfa.len();
    let mut ans = vec![[0; 2]; 1 << n];
    for bits in 0..1 << n {
        for c in 0..2 {
            let mut to = 0;
            for i in 0..n {
                if (bits & 1 << i) != 0 {
                    for &w in &nfa[i][c] {
                        to |= 1 << w;
                    }
                }
            }
            ans[bits][c] = to;
        }
    }
    ans
}

// 終状態の列挙を間違えた。{0} ではなく {0,1}。
fn main() {
    let s = getline().trim().chars().collect::<Vec<_>>();
    let x = getline().trim().chars().collect::<Vec<_>>();
    let y = getline().trim().chars().collect::<Vec<_>>();
    let m = x.len() + y.len();
    let mut nfa = vec![vec![vec![]; 2]; m];
    for i in 0..x.len() {
        let from = if i == 0 { 0 } else { 2 + i - 1 };
        let to = if i == x.len() - 1 { 0 } else { 2 + i - 1 + 1 };
        if x[i] != '0' {
            nfa[from][1].push(to);
        }
        if x[i] != '1' {
            nfa[from][0].push(to);
        }
        if i == 0 {
            let from = 1;
            if x[i] != '0' {
                nfa[from][1].push(to);
            }
            if x[i] != '1' {
                nfa[from][0].push(to);
            }
        }
    }
    for i in 0..y.len() {
        let from = if i == 0 { 0 } else { 2 + x.len() - 1 + i - 1 };
        let to = if i == y.len() - 1 { 1 } else { 2 + x.len() - 1 + i - 1 + 1 };
        if y[i] != '0' {
            nfa[from][1].push(to);
        }
        if y[i] != '1' {
            nfa[from][0].push(to);
        }
    }
    let dfa = construct_dfa(&nfa);
    let m = dfa.len();
    let mut dp = vec![MInt::new(0); m];
    dp[1] += 1;
    for c in s {
        let mut ep = vec![MInt::new(0); m];
        for i in 0..m {
            if c != '1' {
                ep[dfa[i][0] as usize] += dp[i];
            }
            if c != '0' {
                ep[dfa[i][1] as usize] += dp[i];
            }
        }
        dp = ep;
    }
    let mut ans = MInt::new(0);
    for x in 0..m {
        if (x & 3) != 0 {
            ans += dp[x];
        }
    }
    println!("{ans}");
}
