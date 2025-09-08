use std::ops::Add;

pub fn add<T, R>(left: T, right: T) -> R
where
    T: Into<R>,
    R: Add<Output = R>,
{
    left.into() + right.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add::<u8, u16>(2, 2);
        assert_eq!(result, 4);
    }
}
