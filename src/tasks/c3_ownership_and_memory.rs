// This chapter is dedicated to the ownership, borrowing and slices

// OWNERSHIP
// ================================================================================================

// ----- 1 --------------------------------------
// Write a function `longest_owned(s1: String, s2: String) -> String` that returns the longer of
// two strings. Check that both original strings are moved into the function, and only the returned
// can still be used.
//
// You can implement the function and use it right inside the `string_ownership` function.
#[allow(dead_code)]
pub fn string_ownership() {
    let s1 = String::from("hiiii");
    let s2 = String::from("hallo hallo hallo");

    let res = longest_owned(s1, s2);
    // println!("{}", s1); // banned by compiler!
    // println!("{}", s2); // banned by compiler!
    println!("{}", res);
}

pub fn longest_owned(s1: String, s2: String) -> String {
    if s1.len() >= s2.len() { s1 } else { s2 }
}

// BORROWING
// ================================================================================================

// ----- 2 --------------------------------------
// Write a function `print_length(s: ???)` that takes some string and prints its length without
// taking ownership. First use it with some random (censored) string, and then print this string to
// show that it was not moved and still available.
//
// You can implement the function and use it right inside the `simple_borrowing` function.
#[allow(dead_code)]
pub fn simple_borrowing() {
    let s = String::from("never kys");
    print_length(&s);
    println!("{}", s);
}

pub fn print_length(s: &str) {
    println!("{}", s.len());
}

// ----- 3 --------------------------------------
// Implement a function `append_and_return_length(string: ???, suffix: ???) -> usize` that borrows
// some string, appends a suffix to it, and returns the new length. Then call it multiple times
// to check that the string was borrowed, not moved.
//
// You can implement the function and use it right inside the `hard_borrowing` function.
#[allow(dead_code)]
pub fn hard_borrowing() {
    let mut s = String::from("str");
    println!("{}", append_and_return_length(&mut s, " len 9"));
    println!("{}", append_and_return_length(&mut s, " actually no len 28"));
    println!("{}", s);
}

pub fn append_and_return_length(string: &mut String, suffix: &str) -> usize {
    string.push_str(suffix);
    string.len()
}

// SLICES
// ================================================================================================

// ----- 4 --------------------------------------
// Write a function last_word(s: &str) -> &str that returns the last word from a string slice.
// Assume words are separated by spaces.
pub fn last_word(slice: &str) -> &str {
    let bytes = slice.as_bytes();
    let mut end = slice.len();
    while end > 0 && bytes[end - 1] == b' ' {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && bytes[start - 1] != b' ' {
        start -= 1;
    }

    &slice[start..end]
}

// ----- 5 --------------------------------------
// Write a function longest_word(sentence: &str) -> &str that returns the longest word in a
// sentence (string slice). If several words have the same maximum length, return the last one.
pub fn longest_word(sentence: &str) -> &str {
    let bytes = sentence.as_bytes();
    let mut best_start = 0;
    let mut best_len = 0;

    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        let start = i;

        while i < bytes.len() && bytes[i] != b' ' {
            i += 1;
        }

        let word_len = i - start;
        if word_len >= best_len {
            best_start = start;
            best_len = word_len;
        }
    }

    &sentence[best_start..best_start + best_len]
}
