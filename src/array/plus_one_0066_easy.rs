
//You are given a large integer represented as an integer array digits, where each digits[i] is the ith digit of the integer. The digits are ordered from most significant to least significant in left-to-right order. The large integer does not contain any leading 0's.
//Increment the large integer by one and return the resulting array of digits.

pub fn plus_one(digits: Vec<i32>) -> Vec<i32> {

    let mut result = Vec::from(digits);


    //basically I have to check at each step if it overflows ...

    let mut plus = 1;
    let mut i  = result.len();
    while i > 0  && plus == 1 {
        if (result[i - 1] + plus) == 10 {
            result[i - 1] = 0;
        } else {
            result[i - 1] += plus;
            plus = 0;
        }
        i-= 1;
    }
    
    if plus == 1 { // it means that digits were all 9's, expand the vector
        result.insert(0, 1);
    }
    
    result
}


#[cfg(test)] // only compiled when running `cargo test`

mod tests {

    use super::*;

    #[test]
    fn example_1() {
        let digits = vec![1,2,3];
        let solution = vec![1,2,4];
        let result = plus_one(digits);

        assert_eq!(solution, result);
    }


    #[test]
    fn example_2() {
        let digits = vec![4,3,2,1];
        let solution = vec![4,3,2,2];
        let result = plus_one(digits);

        assert_eq!(solution, result);
    }

    #[test]
    fn example_3() {
        let digits = vec![9,9,9,9];
        let solution = vec![1,0,0,0,0];
        let result = plus_one(digits);

        assert_eq!(solution, result);
    }

    #[test]
    fn example_4() {
        let digits = vec![9];
        let solution = vec![1,0];
        let result = plus_one(digits);

        assert_eq!(solution, result);
    }
}