use std::collections::HashSet;

use wasm_bindgen::prelude::*;

use crate::{
    counts,
    dictionary::{self, Word},
    solutions,
};

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator.
// #[cfg(feature = "gg-alloc")]
// #[global_allocator]
// static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[wasm_bindgen]
extern "C" {
    pub fn alert(s: &str);
}

// #[wasm_bindgen]
// pub fn greet() {
//     alert("Hello, wasm-game-of-life!");
// }

#[wasm_bindgen]
pub fn get_words(text: &str, letters: &str) -> Option<Vec<String>> {
    let mut count = counts::Count::empty();
    for c in letters.chars() {
        // for c in "TTTLLLZVHNEE".chars() {
        if !count.add_letter(counts::Letter::from_char(c)) {
            return None;
        };
    }
    // let dict = dictionary::Dictionary::from_file("words-corncob-in-scrabble.txt", count);
    let dict = dictionary::Dictionary::from_string(text, count);
    Some(
        dict.words
            .into_iter()
            .map(|w| w.convert_to_string())
            .collect(),
    )
}

#[wasm_bindgen]
pub fn get_solutions(
    letters: &str,
    dict_text: &str,
    start: &str,
    found: Vec<String>,
) -> Vec<String> {
    let mut count = counts::Count::empty();
    for c in letters.chars() {
        count.add_letter(counts::Letter::from_char(c));
    }
    let dict = dictionary::Dictionary::from_string(dict_text, count);

    let solution = solutions::Solution::new(count);
    let word = Word::from_string(start).unwrap();

    let mut starting_set = HashSet::new();
    for w in found {
        starting_set.insert(w);
    }
    let mut results = starting_set.clone();
    if let Some(child) = solution.add_start(&word) {
        search(&dict, child, &mut results);
    }

    results
        .into_iter()
        .filter(|w| !starting_set.contains(w))
        .collect()
}

fn search(
    dict: &dictionary::Dictionary,
    solution: solutions::Solution,
    results: &mut HashSet<String>,
) {
    for word in &dict.words {
        let locations = solution.locations(word);

        for loc in locations {
            let Some(loc) = loc else {
                continue;
            };
            let Some(child) = solution.add_word(word, loc) else {
                continue;
            };
            if !child.check(dict) {
                continue;
            }
            if child.done() {
                if child.check(dict) {
                    // child.display();
                    // println!("===================================");
                    results.insert(child.serialize());
                }
            } else {
                // tot += search(dict, child);
                // println!("NOT DONE CHILD");
                // child.display();
                search(dict, child, results);
            }
        }
    }
}
