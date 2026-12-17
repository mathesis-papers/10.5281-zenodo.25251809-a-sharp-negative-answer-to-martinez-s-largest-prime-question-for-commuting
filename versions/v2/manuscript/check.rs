// Permutations act on 0,1,2. The second factor acts by z -> sign*z+b modulo q.
type Perm = [usize; 3];
type Affine = (i32, i32);
type Element = (Perm, Affine);
const ID: Element = ([0, 1, 2], (1, 0));

fn multiply((p, (e, b)): Element, (r, (f, c)): Element, q: i32) -> Element {
    (r.map(|i| p[i]), (e * f, (e * c + b).rem_euclid(q)))
}

fn order(x: Element, q: i32) -> i32 {
    let mut y = ID;
    for n in 1..=12 * q {
        y = multiply(y, x, q);
        if y == ID {
            return n;
        }
    }
    panic!("Order exceeds group size")
}

fn main() {
    let perms = [
        [0, 1, 2],
        [1, 0, 2],
        [2, 1, 0],
        [0, 2, 1],
        [1, 2, 0],
        [2, 0, 1],
    ];
    println!("q factor order pi_elements commuting");
    for q in (5..=97).filter(|&q| (2..q).all(|d| q % d != 0)) {
        let x = ([1, 0, 2], (1, 1));
        assert_eq!(order(x, q), 2 * q);
        for (factor, signs) in [("cyclic", &[1][..]), ("dihedral", &[1, -1][..])] {
            let (mut total, mut fixed) = (0, 0);
            for p in perms {
                for &s in signs {
                    for b in 0..q {
                        let y = (p, (s, b));
                        let mut n = order(y, q);
                        for d in [2, q] {
                            while n % d == 0 {
                                n /= d
                            }
                        }
                        if n == 1 {
                            total += 1;
                            if multiply(y, x, q) == multiply(x, y, q) {
                                fixed += 1
                            }
                        }
                    }
                }
            }
            assert_eq!(total, 4 * q * signs.len() as i32);
            assert_eq!(fixed, 2 * q);
            assert!(fixed * q > total);
            println!("{q} {factor} {} {total} {fixed}", 2 * q);
        }
    }
}
