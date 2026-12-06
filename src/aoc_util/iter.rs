//! # Iter utility
//!
//! A collection of functions for various types of iteration.

/// Generates combinations of size `r` from elements in `arr`.
pub fn combinations<T: Clone>(arr: &[T], r: usize) -> Vec<Vec<T>> {
    let mut result = Vec::new();
    let mut current = Vec::with_capacity(r);

    fn backtrack<T: Clone>(
        arr: &[T],
        r: usize,
        start: usize,
        current: &mut Vec<T>,
        result: &mut Vec<Vec<T>>,
    ) {
        if current.len() == r {
            result.push(current.clone());
            return;
        }

        for i in start..arr.len() {
            current.push(arr[i].clone());
            backtrack(arr, r, i + 1, current, result);
            current.pop();
        }
    }

    backtrack(arr, r, 0, &mut current, &mut result);
    result
}

pub fn permutations<T: Clone>(arr: &[T]) -> Vec<Vec<T>> {
    let mut result = Vec::new();
    let mut current = arr.to_vec();
    permute_helper(&mut current, 0, &mut result);
    result
}

fn permute_helper<T: Clone>(arr: &mut [T], start: usize, result: &mut Vec<Vec<T>>) {
    if start == arr.len() {
        result.push(arr.to_vec());
        return;
    }
    for i in start..arr.len() {
        arr.swap(start, i);
        permute_helper(arr, start + 1, result);
        arr.swap(start, i); // Backtrack
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_combinations() {
        let mut c = combinations(&[1, 2, 3], 2).into_iter();
        assert_eq!(c.next(), Some(vec![1, 2]));
        assert_eq!(c.next(), Some(vec![1, 3]));
        assert_eq!(c.next(), Some(vec![2, 3]));
        assert_eq!(c.next(), None);
    }
}
