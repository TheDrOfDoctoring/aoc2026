pub mod template;
// Use this file to add helper functions and additional modules.

impl<I: Iterator> Grouping for I {}
pub trait Grouping: Iterator {
    fn group(self) -> Vec<Vec<Self::Item>>
    where
        Self: Sized,
        Self::Item: Eq,
    {
        let s = self;
        let mut v: Vec<Vec<Self::Item>> = vec![];
        for n in s {
            let opt: Option<usize> = exists(&v, &n);
            match opt {
                Some(x) => v.get_mut(x).unwrap().push(n),
                None => v.push(vec![n]),
            };
        }

        v
    }
}

fn exists<T: Eq>(vecs: &[Vec<T>], x: &T) -> Option<usize> {
    vecs.iter().position(|v| v.first() == Some(x))
}

pub fn digits(input: i64) -> i64 {
    if input == 0 {
        return 1;
    }
    (input.ilog10() + 1) as i64
}

pub fn nthdigit(mut input: i64, n: i64) -> i64 {
    for _ in 1..=n {
        input /= 10;
    }
    input % 10
}

pub fn to_octal(input: i64) -> i64 {
    let mut div = input / 8;
    let mut rem = input % 8;
    let mut total = 0;
    let mut i = 0;
    total += rem * 10_i64.pow(i);
    while div != 0 {
        rem = div % 8;
        div /= 8;
        i += 1;
        total += rem * 10_i64.pow(i);
    }
    total
}

pub fn replace(a: i64, b: i64, input: i64) -> i64 {
    if input == 0 {
        if a == 0 {
            return b;
        } else {
            return 0;
        }
    }
    let mut x = 0;
    let digits = digits(input);
    for i in 0..=digits {
        let n = nthdigit(input, i);
        if n == 0 && i == digits {
            return x;
        }
        if n == a {
            x += b * (10_i64.pow(i as u32));
        } else {
            x += n * (10_i64.pow(i as u32));
        }
    }
    x
}
