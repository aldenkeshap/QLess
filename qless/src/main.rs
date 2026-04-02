use qless::{counts, dictionary, solutions};

fn search(dict: &dictionary::Dictionary, solution: solutions::Solution) -> u32 {
    let mut tot = 0;
    for word in &dict.words {
        // for word in &[
        //     Word::from_str("GLYPH").unwrap(),
        //     Word::from_str("JOB").unwrap(),
        // ] {
        let locations = solution.locations(word);
        if locations.len() > 100 {
            println!("WORD {:?} - {}", word.letters, locations.len());
            solution.display();
        }
        // if !locations.is_empty() {
        //     println!("WORD {word} | LOCS {}", locations.len());
        // }

        for loc in locations {
            // println!("  LOC {loc:?}");
            let Some(loc) = loc else {
                continue;
            };
            let Some(child) = solution.add_word(word, loc) else {
                // println!("    NO ADD WORD");
                continue;
            };
            // child.display();
            if !child.check(dict) {
                // println!("    CHECK FAILED");
                continue;
            }
            if word.letters.len() > 10 {
                print!("EC {:?}", child.end_count);
                print!("WC {:?}", word.get_count());
                todo!();
            }
            if child.done() {
                // let debug = child
                //     .entries
                //     .iter()
                //     .any(|e| e.word == Word::from_str("BURLY"));
                if child.check(dict) {
                    child.display();
                    println!("===================================");
                    tot += 1;
                }
                // if debug {
                //     println!("%%%DEBGUG%%%");
                //     println!("SOL {child:#?}");
                // }

                // todo!();
            } else {
                tot += search(dict, child);
                // println!("NOT DONE CHILD");
                // child.display();
            }
        }
    }
    tot
}

fn main() {
    let mut count = counts::Count::empty();
    // for c in "FXNYWEGTWBUC".chars() {
    // for c in "RATEAREAMEAT".chars() {
    // for c in "LPLLTSNTORTE".chars() {
    // for c in "NNNEACCVDMPG".chars() {
    // for c in "JNKTUFTAVDMH".chars() {
    // for c in "TGTONZBGAMWA".chars() {
    // JNKTUFTAVDMH
    for c in "TTTLLLZVHNEE".chars() {
        count.add_letter(counts::Letter::from_char(c));
    }
    // let dict = dictionary::Dictionary::from_file("words-corncob-in-scrabble.txt", count);
    let dict = dictionary::Dictionary::from_file("words-scrabble.txt", count);
    //
    // let dict = dictionary::Dictionary::from_file("words-scrabble.txt", count);
    // let words: Vec<_> = dict.words.into_iter().map(|w| format!("{w}")).collect();
    // println!("DICT {:#?}", words);
    // unreachable!();
    println!("DICT LEN {}", dict.words.len());
    // let dict = dictionary::Dictionary::from_file("test.txt");

    // let letters = counts::Count::from_letters(letters)

    // for c in "CHURLHPJBYGO".chars() {

    let solution = solutions::Solution::new(count);
    // let grouch = dictionary::Word::from_str("GROUCH").unwrap();
    // let top = dictionary::Word::from_str("CLOCK");

    let mut tot = 0;
    let mut first = counts::Letter(0);
    for word in &dict.words {
        // for word in &[grouch] {
        if word.letters[0] != first {
            // eprintln!("NEW LETTER {first:?}");
            first = word.letters[0];
        }
        // for word in &[cat] {
        let Some(child) = solution.add_start(word) else {
            continue;
        };
        // child.display();
        // let locations = child.locations(&top);
        // // println!("LOCS {locations:#?}");
        // for loc in locations {
        //     let c2 = child.add_word(&top, loc);
        //     println!("LOC {loc:#?}");
        //     println!("RES {:?}", c2.is_some());
        //     if let Some(s) = c2 {
        //         s.display();
        //         println!("DONE? {}", s.done());
        //     }
        // }
        tot += search(&dict, child);
        // if tot > 1000 {
        //     break;
        // }
    }
    println!("TOTAL {tot}");
}
