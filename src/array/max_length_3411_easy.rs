pub fn gcd(mut a:i32, mut b:i32) -> i32{
    while b != 0 {
        let temp = a % b;
        a = b;
        b = temp;
    }
    a
}

pub fn lcm(a:i32, b:i32) -> i32 {
    let gcd = gcd(a, b);
    let temp = a / gcd;
    a * b
}

pub fn max_length(nums: Vec<i32>) -> i32 {

}

#[cfg(test)] // only compiled when running `cargo test`
mod tests {
    use super::*; // imports `remove_element` from the file above

    #[test]
    fn example_1() {
        let mut nums = vec![3, 2, 2, 3];
        let k = max_length(nums);
        assert_eq!(k, 2);
    }
}