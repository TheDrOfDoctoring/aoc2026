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
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub struct Mat33(pub [[i64; 3]; 3]);

pub fn mul_row_col_3(row: [i64; 3], col: [i64; 3]) -> i64{
    let mut sum: i64 = 0;
    for i in 0..3 {
        sum += row[i] * col[i]; 
    }
    sum
}

pub fn identity_33() -> Mat33 {
    Mat33([[1,0,0], [0,1,0], [0,0,1]])
}

impl Mat33 {

    pub fn column(&self, index: usize) -> [i64; 3] {
        [self.0[0][index], self.0[1][index], self.0[2][index]]
    }


    pub fn multiply(&self, other: Mat33) -> Mat33 {
        let mut data: [[i64; 3]; 3] = [[0,0,0], [0,0,0], [0,0,0]];
        for x in 0..3 {
            for y in 0..3 {
                data[x][y] = mul_row_col_3(self.0[x], other.column(y));
            }
        }
        Mat33(data)
    }

    pub fn multiply_vector(&self, vec: [i64; 3]) -> [i64; 3] {
        [self.0[0][0] * vec[0] + self.0[0][1] * vec[1] + self.0[0][2] * vec[2], 
         self.0[1][0] * vec[0] + self.0[1][1] * vec[1] + self.0[1][2] * vec[2],
         self.0[2][0] * vec[0] + self.0[2][1] * vec[1] + self.0[2][2] * vec[2]
        ]
    }

    pub fn translate(&self, x: i64, y: i64) -> Mat33 {
        let mut data = self.0;
        data[0][2] += x;
        data[1][2] += y;
        Mat33(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mat33_multiply() {
        let mat1 = Mat33([ [1,0,0], [0,1,0], [0,0,1]]);
        let mat2 = Mat33([ [3,0,0], [0,2,0], [0,0,1]]);
        let result = mat1.multiply(mat2);

        assert_eq!(result, Mat33([ [3,0,0], [0,2,0], [0,0,1] ]));


        let mat3 = Mat33([ [3,6,5], [2,2,7], [1,8,4]]);
        let mat4 = Mat33([ [4,7,9], [4,2,7], [3,5,6]]);
        let result1 = mat3.multiply(mat4);

        assert_eq!(result1, Mat33([ [51,58,99], [37,53,74], [48,43,89] ]));
    }
        #[test]
    fn test_mat33_vec_multiply() {
        let mat1 = Mat33([ [1,0,0], [0,1,0], [0,0,1]]);
        let vec1 = [1,2,3];
        let result = mat1.multiply_vector(vec1);

        assert_eq!(result, [1,2,3]);


        let mat2 = Mat33([ [3,6,5], [2,2,7], [1,8,4]]);
        let vec2 = [4,7,8];
        let result1 = mat2.multiply_vector(vec2);

        assert_eq!(result1, [94, 78, 92]);
    }

}