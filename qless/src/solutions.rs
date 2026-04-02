use std::cmp::{max, min};

use crate::{
    counts::{Count, Letter},
    dictionary::{Dictionary, Word},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Right,
    Down,
}
impl Direction {
    fn flip(&self) -> Direction {
        match self {
            Direction::Right => Self::Down,
            Direction::Down => Self::Right,
        }
    }
    fn x(&self) -> i8 {
        match self {
            Direction::Right => 1,
            Direction::Down => 0,
        }
    }
    fn y(&self) -> i8 {
        match self {
            Direction::Right => 0,
            Direction::Down => 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub word: Word,
    location: Location,
}
impl Entry {
    fn start(word: Word) -> Entry {
        Entry {
            word,
            location: Location {
                x: 0,
                y: 0,
                direction: Direction::Right,
            },
        }
    }
    fn add_locations(&self, word: &Word, list: &mut Vec<Option<Location>>, existing: &[Location]) {
        for (i, old_letter) in self.word.letters.iter().enumerate() {
            if word.get_count().get(*old_letter) == 0 {
                continue;
            }
            for (j, new_letter) in word.letters.iter().enumerate() {
                if old_letter != new_letter {
                    continue;
                }

                let (letter_x, letter_y) = match self.location.direction {
                    Direction::Right => (self.location.x + i as i8, self.location.y),
                    Direction::Down => (self.location.x, self.location.y + i as i8),
                };

                let (start_x, start_y) = match self.location.direction {
                    Direction::Right => (letter_x, letter_y - j as i8),
                    Direction::Down => (letter_x - j as i8, letter_y),
                };

                let loc = Location {
                    x: start_x,
                    y: start_y,
                    direction: self.location.direction.flip(),
                };
                if !existing.contains(&loc) && !list.contains(&Some(loc)) {
                    list.push(Some(loc));
                } else {
                    list.push(None);
                }
            }
        }
    }
    fn get_letter(&self, x: i8, y: i8) -> Option<Letter> {
        let len = self.word.letters.len() as i8;
        let (same_row, index) = match self.location.direction {
            Direction::Right => (y == self.location.y, x - self.location.x),
            Direction::Down => (x == self.location.x, y - self.location.y),
        };
        if same_row && (0..len).contains(&index) {
            Some(self.word.letters[index as usize])
        } else {
            None
        }
    }
    fn letter_locations(&self) -> impl Iterator<Item = (i8, i8)> {
        let len = self.word.letters.len() as i8;
        let right = self.location.direction == Direction::Right;
        (0..len).map(move |i| {
            if right {
                (i + self.location.x, self.location.y)
            } else {
                (self.location.x, i + self.location.y)
            }
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    x: i8,
    y: i8,
    direction: Direction,
}

#[derive(Clone, Debug)]
pub struct Solution {
    pub entries: Vec<Entry>,
    current_locations: Vec<Location>,
    pub end_count: Count,
    pub curr_count: Count,
}
impl Solution {
    // fn new_start(word: Word) -> Solution {
    //     Solution {
    //         words: vec![Entry::start(word)],
    //     }
    // }
    // fn add_word()
    pub fn new(count: Count) -> Solution {
        Solution {
            entries: vec![],
            current_locations: vec![],
            end_count: count,
            curr_count: Count::empty(),
        }
    }

    pub fn add_start(&self, word: &Word) -> Option<Solution> {
        let count = word.get_count();
        // println!("AS C {:#066b}", count.counts);
        if !self.end_count.covers(&count) {
            return None;
        }
        let mut child = self.clone();
        child.place_start(word.clone());
        Some(child)
    }
    fn place_start(&mut self, word: Word) {
        self.curr_count = word.get_count();
        self.push_entry(Entry::start(word));
    }

    fn push_entry(&mut self, entry: Entry) {
        self.current_locations.push(entry.location);
        self.entries.push(entry);
    }

    pub fn add_word(&self, word: &Word, location: Location) -> Option<Solution> {
        // if !self.end_count.covers(&word.get_count()) {
        //     return None;
        // }
        // println!("    AW START Y {}", self.curr_count.get(Letter(19)));
        let min_count = self.curr_count.union(&word.get_count());
        if !self.end_count.covers(&min_count) {
            // println!("    AW END COUNT");
            return None;
        }

        let l: i8 = word.letters.len() as i8;
        let (past_end_x, past_end_y) = match location.direction {
            Direction::Right => (location.x + l, location.y),
            Direction::Down => (location.x, location.y + l),
        };
        if self.get_letter(past_end_x, past_end_y).is_some() {
            // println!("    AW PAST END");
            return None;
        }

        let (past_start_x, past_start_y) = match location.direction {
            Direction::Right => (location.x - 1, location.y),
            Direction::Down => (location.x, location.y - 1),
        };
        if self.get_letter(past_start_x, past_start_y).is_some() {
            // println!("    AW PAST START");
            return None;
        }

        let mut x = location.x;
        let mut y = location.y;
        let mut count = self.curr_count;
        for new_letter in &word.letters {
            // println!("    AW LETTER {new_letter:?}");
            // println!("    AW LETTER Y {}", self.curr_count.get(Letter(19)));
            if let Some(old_letter) = self.get_letter(x, y) {
                if old_letter != *new_letter {
                    // println!(
                    //     "    AW CONFLICT {x}/{y} | {} | {}",
                    //     old_letter.to_char(),
                    //     new_letter.to_char()
                    // );
                    return None;
                }
            } else if !count.add_letter(*new_letter) {
                // println!("    AW ADD LETTER");
                return None;
            }

            x += location.direction.x();
            y += location.direction.y();

            if !self.end_count.covers(&count) {
                // println!("    AW MIDDLE END COUNT");
                return None;
            }
        }

        let mut child = self.clone();
        child.curr_count = count;
        child.push_entry(Entry {
            word: word.clone(),
            location,
        });
        Some(child)
    }

    pub fn done(&self) -> bool {
        self.curr_count.total() == self.end_count.total()
    }

    pub fn locations(&self, new_word: &Word) -> Vec<Option<Location>> {
        if !self.end_count.covers(&new_word.get_count()) {
            return vec![];
        }
        // let current_starts: Vec<_> = self.entries.iter().map(|e| (e.location)).collect();
        let mut locations = vec![];
        for entry in &self.entries {
            entry.add_locations(new_word, &mut locations, &self.current_locations);
        }

        locations
    }

    fn get_letter(&self, x: i8, y: i8) -> Option<Letter> {
        for entry in &self.entries {
            if let Some(l) = entry.get_letter(x, y) {
                return Some(l);
            }
        }
        None
    }
    // fn add_word(&self, word)
    pub fn display(&self) {
        for y in -10..=10 {
            for x in -10..=10 {
                let c = self.get_letter(x, y).map(|l| l.char()).unwrap_or(' ');
                print!("{c}");
            }
            println!();
        }
    }

    pub fn serialize(&self) -> String {
        let mut left = 10;
        let mut right = -10;
        let mut top = 10;
        let mut bottom = -10;
        for y in -12..=12 {
            for x in -12..=12 {
                if self.get_letter(x, y).is_some() {
                    left = min(left, x);
                    right = max(right, x);
                    top = min(top, y);
                    bottom = max(bottom, y);
                }
            }
        }

        let mut s = String::new();
        for y in top..=bottom {
            for x in left..=right {
                let c = self.get_letter(x, y).map(|l| l.char()).unwrap_or(' ');
                s.push(c);
            }
            s.push('/');
        }

        s
    }

    pub fn check(&self, dict: &Dictionary) -> bool {
        for entry in &self.entries {
            for (x, y) in entry.letter_locations() {
                if self.get_letter(x - 1, y).is_none()
                    && !self.check_loc(
                        Location {
                            x,
                            y,
                            direction: Direction::Right,
                        },
                        dict,
                    )
                {
                    return false;
                }
                if self.get_letter(x, y - 1).is_none()
                    && !self.check_loc(
                        Location {
                            x,
                            y,
                            direction: Direction::Down,
                        },
                        dict,
                    )
                {
                    return false;
                }
            }
        }
        true
    }

    pub fn check_loc(&self, loc: Location, dict: &Dictionary) -> bool {
        let mut letters = vec![];
        let mut x = loc.x;
        let mut y = loc.y;
        while let Some(l) = self.get_letter(x, y) {
            letters.push(l);

            x += loc.direction.x();
            y += loc.direction.y();
        }

        if letters.len() == 1 {
            true
        } else if let Some(word) = &Word::from_letters(letters) {
            dict.contains(word)
        } else {
            false
        }
    }
}
