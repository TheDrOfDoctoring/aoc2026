pub mod template;
// Use this file to add helper functions and additional modules.


impl<I: Iterator> Grouping for I {}
pub trait Grouping: Iterator {
    fn group(self) -> Vec<Vec<Self::Item>>
    where 
        Self: Sized,
        Self::Item: Eq
    {
        let mut s = self;
        let mut v: Vec<Vec<Self::Item>> = vec![];
        while let Some(n) = s.next() {
            let opt: Option<usize> = exists(&v, &n);
            match opt {
                Some(x) => v.get_mut(x).unwrap().push(n),
                None    => v.push(vec![n])
            };
        }

        return v;
    }
}




fn exists <T: Eq> (vecs: &Vec<Vec<T>>, x: &T) -> Option<usize> {
    vecs.iter().position(|v| v.first() == Some(x))
}