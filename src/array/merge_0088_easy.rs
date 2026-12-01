pub fn merge(nums1: &mut Vec<i32>, m: i32, nums2: &mut Vec<i32>, n: i32) {

    let mut i = m as usize;
    let mut j = n as usize;
    let mut k = (m + n) as usize;
    // right to left approach, at each step copy the biggest value between the two arrays
    while i > 0 && j > 0 {
        if nums1[i-1] > nums2[j-1] { // nums1 has the current biggest value 
            nums1[k-1] = nums1[i-1];
            i -= 1;
        } else { // nums2 has the current biggest value
            nums1[k-1] = nums2[j-1];
            j -= 1;
        }
        k -= 1; // always update the pointer to the next cell
    }
    if i == 0 { // it means that nums1 has no more elements, copy the remaining ones
                  // in the opposite case, the elements are already in place 
        nums1[..(k as usize)].copy_from_slice(&nums2[..(k as usize)]);
    }
}


#[cfg(test)] // only compiled when running `cargo test`
mod tests {
    use super::*; // imports `remove_element` from the file above

    #[test]
    fn example_1() {
        let solution = vec![1,2,4,5,6,7];
        let mut nums1 = vec![4, 5, 6, 7, 0, 0];
        let mut nums2 = vec![1,2];
        let m = 4;
        let n = 2;
        merge(&mut nums1, m, &mut nums2, n);
        assert_eq!(&solution, &nums1);
    }

    #[test]
    fn example_2() {
        let solution = vec![-10,0,1,2,3,5];
        let mut nums1 = vec![-10, 0, 3, 5, 0, 0];
        let mut nums2 = vec![1,2];
        let m = 4;
        let n = 2;
        merge(&mut nums1, m, &mut nums2, n);
        assert_eq!(&solution, &nums1);
    }

    #[test]
    fn example_3() {
        let solution = vec![-2];
        let mut nums1 = vec![0];
        let mut nums2 = vec![-2];
        let m = 0;
        let n = 1;
        merge(&mut nums1, m, &mut nums2, n);
        assert_eq!(&solution, &nums1);
    }

    #[test]
    fn example_4() {
        let solution = vec![-1];
        let mut nums1 = vec![-1];
        let mut nums2 = vec![];
        let m = 1;
        let n = 0;
        merge(&mut nums1, m, &mut nums2, n);
        assert_eq!(&solution, &nums1);
    }
}