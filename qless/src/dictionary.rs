use std::fmt::Display;

use arrayvec::ArrayVec;

use crate::counts::{Count, Letter};

#[derive(Debug, Clone)]
pub struct Word {
    pub letters: ArrayVec<Letter, 12>,
    count: Count,
}
impl Word {
    pub fn from_string(word: &str) -> Option<Word> {
        let letters: Vec<_> = word.chars().map(Letter::from_char).collect();
        // if word == "GROUCH" {
        //     Word::from_letters2(letters)
        // } else {
        //     Word::from_letters(letters)
        // }
        Word::from_letters(letters)
    }
    pub fn from_letters(letters: Vec<Letter>) -> Option<Word> {
        Count::from_letters(letters.clone().iter().copied()).map(|count| Word {
            letters: ArrayVec::from_iter(letters.iter().copied()),
            count,
        })
    }
    pub fn convert_to_string(&self) -> String {
        let mut s = String::new();
        for letter in &self.letters {
            s.push(letter.char());
        }
        s
    }
    // pub fn from_letters2(letters: Vec<Letter>) -> Option<Word> {
    //     let mut count = Count::empty();
    //     for letter in &letters {
    //         println!("GROUCH {letter:?}");

    //         if !count.add_letter(*letter) {
    //             println!("FAIL");
    //             return None;
    //         }
    //         println!("GRCH {:#066b}", count.counts);
    //         println!("GROUCH Y {}", count.get(Letter(19)));
    //     }
    //     Some(Word {
    //         letters: ArrayVec::from_iter(letters.iter().copied()),
    //         count,
    //     })
    // }
    pub fn get_count(&self) -> Count {
        self.count
    }
}
impl Ord for Word {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.letters.cmp(&other.letters)
    }
}
impl PartialOrd for Word {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Word {
    fn eq(&self, other: &Self) -> bool {
        self.letters == other.letters
    }
}
impl Eq for Word {}

impl Display for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for letter in &self.letters {
            write!(f, "{}", letter.char())?
        }
        Ok(())
    }
}

pub struct Dictionary {
    pub words: Vec<Word>,
}
impl Dictionary {
    pub fn from_string(text: &str, count: Count) -> Dictionary {
        let mut words: Vec<_> = text
            .split('\n')
            .filter(|s| (3..=12).contains(&s.len()))
            .filter_map(Word::from_string)
            .filter(|w| count.covers(&w.get_count()))
            .collect();
        words.sort();
        Dictionary { words }
    }
    pub fn from_file(filename: &str, count: Count) -> Dictionary {
        Dictionary::from_string(&std::fs::read_to_string(filename).unwrap(), count)
    }
    pub fn contains(&self, word: &Word) -> bool {
        self.words.binary_search(word).is_ok()
    }
}
