//Given a sorted array of distinct integers and a target value, return the index if the target is found. If not, return the index where it would be if it were inserted in order.

//You must write an algorithm with O(log n) runtime complexity.

// Note: super classic binary search

pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 { 
   // AT each step you mantain a sub array (start with i = 0 and j = nums.len() - 1) and check the middle element
   // update the indices accordingly

   let mut i = 0;
   let mut j = nums.len(); 

   while i < j {
        let k =  (i + j) / 2; // round off to the smallest integer
        if nums[k] == target {
            return k as i32;
        } else if nums[k] < target { // it means the target is in the right side of the subarray
            i = k + 1; // we know that it is nums[k], we skip it to avoid infinite loop due to flooring
        } else { // the opposite is true
            j = k;
        }
   }

   i as i32 //this is the position to insert the target
}

#[cfg(test)] // only compiled when running `cargo test`

mod tests {

    use super::*;

    #[test]
    fn example_1() {
        let nums = vec![1,3,5,6];
        let target = 5;

        let solution = 2;
        let result = search_insert(nums, target);
        assert_eq!(solution, result);
    }

    #[test]
    fn example_2() {
        let nums = vec![1,2];
        let target = 2;

        let solution = 1;
        let result = search_insert(nums, target);
        assert_eq!(solution, result);
    }

    #[test]
    fn example_3() {
        let nums = vec![1,3,5,6];
        let target = 7;

        let solution = 4;
        let result = search_insert(nums, target);
        assert_eq!(solution, result);
    }

    #[test]
    fn example_4() {
        let nums = vec![1,3,5,6];
        let target = 0;

        let solution = 0;
        let result = search_insert(nums, target);
        assert_eq!(solution, result);
    }

    #[test]
    fn example_5() {
        let nums = vec![1];
        let target = 0;

        let solution = 0;
        let result = search_insert(nums, target);
        assert_eq!(solution, result);
    }

    #[test]
    fn example_6() {
        let nums = vec![1];
        let target = 2;

        let solution = 1;
        let result = search_insert(nums, target);
        assert_eq!(solution, result);
    }
}