//! Day 11: All Elves on Deck
//!
//! Part 1 is threads: lots of elves working at once, sharing one tally with
//! `Arc` and `Mutex`. Part 2 is a little async, with tokio.
//!
//! Before you start, add tokio (see the Day 11 README):
//!
//! ```text
//! cargo add -p day-11 tokio --features full,test-util
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-11
//! ```

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tokio::time::sleep;
// --- Part 1: threads, Arc and Mutex -----------------------------------------

/// Some elves each wrap some presents, all at the same time, and add one to
/// the shared count for every present they wrap. Each elf gets their own
/// thread. Once they've all finished, give back how many got wrapped.
pub fn wrap_count(elves: usize, presents_each: u32) -> u32 {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..elves {
        let counter = counter.clone();
        let handle = thread::spawn(move || {
            let mut value = counter.lock().unwrap();
            *value += presents_each;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    counter.lock().unwrap().clone()
}

/// The town from a letter's sign-off, like Day 10's `town_or`, but as a
/// `String`, so it can be sent from one thread to another.
/// (Already written for you.)
pub fn town_from_letter(letter: &str) -> String {
    letter
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| line.rsplit_once(" from "))
        .map(|(_, town)| town.trim().to_string())
        .filter(|town| !town.is_empty())
        .unwrap_or_else(|| "Unknown".to_string())
}

/// Share the letters out between some elves, and have them all count how
/// many letters came from each town, on the same tally. Each elf gets their
/// own pile and their own thread. Once they've all finished, give back the
/// tally.
pub fn count_towns(letters: &[String], elves: usize) -> BTreeMap<String, usize> {
    let tally = BTreeMap::new();
    if letters.is_empty() || elves == 0 {
        return tally;
    }

    let letters_iter = Mutex::new(letters.iter());
    let tally_mutex = Mutex::new(tally);

    thread::scope(|scope| {
        for _ in 0..elves {
            scope.spawn(|| {
                loop {
                    let town = letters_iter
                        .lock()
                        .unwrap()
                        .next()
                        .map(|letter| town_from_letter(letter));

                    let Some(town) = town else {
                        break;
                    };

                    let mut map = tally_mutex.lock().unwrap();
                    *map.entry(town).or_insert(0) += 1;
                }
            });
        }
    });

    tally_mutex.into_inner().unwrap()
}

pub fn count_towns_v2(letters: &[String], elves: usize) -> BTreeMap<String, usize> {
    let tally = BTreeMap::new();
    if letters.is_empty() || elves == 0 {
        return tally;
    }

    let tally_mutex = Mutex::new(tally);
    let update_town_count = {
        |letters: &[String]| {
            for letter in letters {
                let town = town_from_letter(letter);
                let mut map = tally_mutex.lock().unwrap();
                *map.entry(town).or_insert(0) += 1;
            }
        }
    };

    let chunk_size = letters.len() / elves;
    if chunk_size == 0 {
        update_town_count(letters);
    } else {
        let letter_chunks = Mutex::new(letters.chunks(chunk_size));
        thread::scope(|s| {
            for _ in 0..elves {
                s.spawn(|| {
                    let chunk = letter_chunks.lock().unwrap().next();
                    if let Some(letters) = chunk {
                        update_town_count(letters);
                    }
                });
            }
        });
    }

    tally_mutex.into_inner().unwrap()
}

// --- Part 2: a little async -------------------------------------------------

/// Wrap a gift. The glue takes `seconds` to dry, so wait that long with
/// tokio's clock, then give back `<gift>, wrapped`.
pub async fn wrap(gift: &str, seconds: u64) -> String {
    sleep(Duration::from_secs(seconds)).await;
    format!("{gift}, wrapped")
}

/// Wrap two gifts at the same time.
pub async fn wrap_two(first: &str, second: &str, seconds: u64) -> (String, String) {
    tokio::join!(wrap(first, seconds), wrap(second, seconds))
}

/// Wrap every gift at the same time. Give them back in the same order they
/// came in.
pub async fn wrap_all(gifts: Vec<String>, seconds: u64) -> Vec<String> {
    let handles: Vec<_> = gifts
        .into_iter()
        .map(|g| tokio::spawn(async move { wrap(&g, seconds).await }))
        .collect();

    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        results.push(handle.await.unwrap());
    }
    results
}
