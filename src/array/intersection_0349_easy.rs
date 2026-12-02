use std::collections::HashSet;

pub fn intersection(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
    let mut seen = HashSet::new();
    let mut result:Vec<i32> = Vec::new();
    for v in &nums1 {
        seen.insert(v);
    }

    for v in &nums2 {
        if seen.remove(&v) {
            result.push(*v);
        }
    }

    result
}

#[cfg(test)] // only compiled when running `cargo test`

mod tests {

    use super::*;

    #[test]
    fn example_1() {
        let nums1 = vec![1,2,2,1];
        let nums2 = vec![2,2];

        let solution = vec![2];
        let mut result = intersection(nums1, nums2);
        result.sort();

        assert_eq!(&solution, &result);
    }

    #[test]
    fn example_2() {
        let nums1 = vec![4,9,5];
        let nums2 = vec![9,4,9,8,4];

        let solution = vec![4,9];
        let mut result = intersection(nums1, nums2);
        result.sort();

        assert_eq!(&solution, &result);
    }

    #[test]
    fn example_3() {
        let nums1 = vec![4];
        let nums2 = vec![5];

        let solution:Vec<i32> = vec![];
        let mut result = intersection(nums1, nums2);
        result.sort();

        assert_eq!(&solution, &result);
    }   


}