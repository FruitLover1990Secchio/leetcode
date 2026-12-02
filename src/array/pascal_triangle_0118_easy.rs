//You are given an integer numRows.
//Return the first numRows of Pascal's triangle.
//In Pascal's triangle, each number is the sum of the two numbers directly above it and the first and last number on each row must be equal to 1

pub fn generate(num_rows: i32) -> Vec<Vec<i32>> {
    let mut pascal_triangle:Vec<Vec<i32>> = Vec::new();
    pascal_triangle.push(vec![1]);
    if num_rows == 1 {
        return pascal_triangle;
    }

    pascal_triangle.push(vec![1,1]);

    if num_rows == 2 {
        return pascal_triangle;
    }

    // keep track of the last completed row, stop when 
    let mut n = 1 as usize;
    while n < (num_rows - 1) as usize  {
        let mut i = 1; // start from the second element of the array, since the first one is one
        let mut new_row = vec![1];
        while i <= n {
            new_row.push(pascal_triangle[n][i - 1] + pascal_triangle[n][i]);
            i += 1;
        }
        new_row.push(1); // one more 1 to the right
        pascal_triangle.push(new_row);
        n += 1;
    }

    pascal_triangle
}

#[cfg(test)] // only compiled when running `cargo test`

mod tests {

    use super::*;

    #[test]
    fn example_1() {
        let num_rows = 5;
        let solution:Vec<Vec<i32>> = vec![vec![1],vec![1,1],vec![1,2,1],vec![1,3,3,1],vec![1,4,6,4,1]];

        let result = generate(num_rows);
        assert_eq!(solution, result);
    }

    #[test]
    fn example_2() {
        let num_rows = 2;
        let solution = vec![vec![1],vec![1,1]];

        let result = generate(num_rows);
        assert_eq!(solution, result);
    }

}