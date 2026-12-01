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

