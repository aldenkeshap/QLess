use crate::connection;

const _ORDER: &str = "EARIOTNSLCUDPMHGBFYWKVXZJQ";

const THREE: &str = "BDLNORT";
const TWO: &str = "ACEFGHIKMPSWY";
const ONE: &str = "JUVXZQ";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Letter(pub u8);
impl Letter {
    pub fn from_char(c: char) -> Letter {
        if let Some(i) = THREE.find(c) {
            Letter(i as u8)
        } else if let Some(i) = TWO.find(c) {
            Letter(7 + i as u8)
        } else if let Some(i) = ONE.find(c) {
            Letter(20 + i as u8)
        } else {
            connection::alert(&format!("CHAR? {c:?}/{}", c as u32));
            panic!("CHAR? {c:?}/{}", c as u32);
        }
    }
    pub fn char(&self) -> char {
        // char::from_u32((self.0 + 65).into()).unwrap()
        // ORDER.chars().nth(self.0 as usize).unwrap()
        match self.0 {
            0..7 => THREE.chars().nth(self.0 as usize).unwrap(),
            7..20 => TWO.chars().nth(self.0 as usize - 7).unwrap(),
            20.. => ONE.chars().nth(self.0 as usize - 20).unwrap(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Count {
    pub counts: u64,
}

impl Count {
    pub fn empty() -> Count {
        Count { counts: 0 }
    }
    fn mask(l: Letter) -> u64 {
        let i = l.0;
        match i {
            0..7 => 0b111 << (3 * i),
            7..20 => 0b11 << (2 * i + 7),
            20.. => 0b1 << (i + 27),
        }
    }
    fn mask_single(l: Letter) -> u64 {
        let i = l.0;
        match i {
            0..7 => 0b1 << (3 * i),
            7..20 => 0b1 << (2 * i + 7),
            20.. => 0b1 << (i + 27),
        }
    }
    pub fn add_letter(&mut self, letter: Letter) -> bool {
        let mask = Count::mask(letter);
        let section = self.counts & mask;
        let bonus = section << 1;
        let new = bonus | Count::mask_single(letter);
        // if letter.0 == 19 || letter.0 == 21 {
        //     println!("LETTER {:?}", letter);
        //     println!("SELF {:#066b}", self.counts);
        //     println!("MASK {:#066b}", mask);
        //     println!("SEC  {:#066b}", section);
        //     println!("BON  {:#066b}", bonus);
        //     println!("NEW  {:#066b}", new);
        //     println!("CHK  {:#066b}", bonus & !mask);
        //     println!("END  {:#066b}", self.counts | (new & mask));
        //     // unreachable!();
        // }
        self.counts |= new & mask;
        (bonus & !mask) == 0
    }
    pub fn from_letters(letters: impl std::iter::IntoIterator<Item = Letter>) -> Option<Count> {
        let mut count = Count::empty();
        for letter in letters {
            if !count.add_letter(letter) {
                return None;
            }
        }
        Some(count)
    }
    pub fn get(&self, letter: Letter) -> u8 {
        (self.counts & Count::mask(letter)).count_ones() as u8
    }
    pub fn covers(&self, other: &Count) -> bool {
        (self.counts | other.counts) == self.counts
    }
    pub fn total(&self) -> u8 {
        self.counts.count_ones() as u8
    }
    pub fn union(&self, other: &Count) -> Count {
        Count {
            counts: self.counts | other.counts,
        }
    }
}
