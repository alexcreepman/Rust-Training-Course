// This chapter is dedicated to some collections: vectors, strings and hash maps

use std::collections::{HashMap, HashSet};

// VECTORS
// ================================================================================================

// ----- 1 --------------------------------------
// Write a function `second_largest(vec: &[i32]) -> Option<i32>` that returns the second largest
// element in the array. If the array has fewer than 2 elements, return `None`.

pub fn second_largest(vec: &[i32]) -> Option<i32> {
    if vec.len() < 2 {
        return None;
    }

    let mut largest = i32::MIN;
    let mut second = i32::MIN;

    for &num in vec {
        if num > largest {
            second = largest;
            largest = num;
        } else if num > second && num != largest {
            second = num;
        }
    }

    if second == i32::MIN { None } else { Some(second) }
}

// ----- 2 --------------------------------------
// Write a function `longest_increasing_subsequence(vec: &[i32]) -> Vec<i32>`` that finds the
// longest strictly increasing subsequence (not necessarily contiguous) in the array.
//
// For the simplicity, assume that there is only one longest increasing subsequence.

pub fn longest_increasing_subsequence(seq: &[i32]) -> Vec<i32> {
    if seq.is_empty() {
        return vec![];
    }

    let n = seq.len();
    let mut dp = vec![1i32; n];
    let mut prev = vec![-1i32; n];

    for i in 1..n {
        for j in 0..i {
            if seq[j] < seq[i] && dp[j] + 1 > dp[i] {
                dp[i] = dp[j] + 1;
                prev[i] = j as i32;
            }
        }
    }

    let mut idx = 0;
    for i in 1..n {
        if dp[i] > dp[idx] {
            idx = i;
        }
    }

    let mut result = vec![];
    let mut i = idx as i32;
    while i != -1 {
        result.push(seq[i as usize]);
        i = prev[i as usize];
    }
    result.reverse();
    result
}

// STRINGS
// ================================================================================================

// ----- 3 --------------------------------------
// Write a function `reverse_words(sentence: &str) -> String` that reverses the order of words in a
// sentence but does not reverse the characters inside each word.

pub fn reverse_words(sentence: &str) -> String {
    sentence.split_whitespace().rev().collect::<Vec<&str>>().join(" ")
}

// ----- 4 --------------------------------------
// Write a function `normalize_and_capitalize(sentence: &str) -> String` that:
// - Trims extra spaces at the beginning and end.
// - Converts multiple spaces between words into a single space.
// - Makes the first letter of every word uppercase, and every other letter lowercase, for example
//   "пРеВеД МеДвЕд -> Превед Медвед"

pub fn normalize_and_capitalize(sentence: &str) -> String {
    sentence
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            let first = chars.next().unwrap();
            first.to_uppercase().to_string() + &chars.as_str().to_lowercase()
        })
        .collect::<Vec<String>>()
        .join(" ")
}

// HASH SET
// ================================================================================================

// ----- 5 --------------------------------------
// Write a function `unique_chars(s: &str) -> bool` that returns true if a string has all unique
// characters (ignoring case), and false otherwise.

pub fn unique_chars(s: &str) -> bool {
    let mut used = HashSet::new();
    s.to_lowercase().chars().all(|c| used.insert(c))
}

// HASH MAP
// ================================================================================================

// ----- 6 --------------------------------------
// Write a function `top_k_frequent(nums: Vec<i32>, k: usize) -> Vec<i32>` that returns the `k` most
// frequent numbers in the vector. If `k` is greater than the total number of unique elements in the
// vector, return all of them.

pub fn top_k_frequent(nums: Vec<i32>, k: usize) -> Vec<i32> {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| std::cmp::Reverse(count));

    pairs.into_iter().take(k).map(|(num, _)| num).collect()
}
