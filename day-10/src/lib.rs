//! Day 10: The Angle Brackets
//!
//! Part 1 is generics: one function, or one struct, that works for any kind
//! of gift. Part 2 is lifetimes: reading a letter without copying it.
//!
//! Replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-10
//! ```

// --- Part 1: generics -------------------------------------------------------

/// Anything the Workshop can wrap and deliver. The same as Day 9, without
/// the extras.
pub trait Wrappable {
    /// What it is, like `a teddy`.
    fn name(&self) -> String;

    /// How heavy it is, in kilograms.
    fn weight_kg(&self) -> u32;

    /// How wide it is, in centimetres.
    fn width_cm(&self) -> u32;
}

/// A pair of socks.
pub struct Socks;

/// A teddy bear.
pub struct Teddy;

/// A book, with its title. Books aren't all the same weight, so today each
/// one has its own.
pub struct Book {
    pub title: String,
    pub weight_kg: u32,
}

impl Wrappable for Socks {
    fn name(&self) -> String {
        "a pair of socks".to_string()
    }

    fn weight_kg(&self) -> u32 {
        1
    }

    fn width_cm(&self) -> u32 {
        10
    }
}

impl Wrappable for Teddy {
    fn name(&self) -> String {
        "a teddy".to_string()
    }

    fn weight_kg(&self) -> u32 {
        2
    }

    fn width_cm(&self) -> u32 {
        30
    }
}

impl Wrappable for Book {
    fn name(&self) -> String {
        format!("a book called {}", self.title)
    }

    fn weight_kg(&self) -> u32 {
        self.weight_kg
    }

    fn width_cm(&self) -> u32 {
        25
    }
}

/// How heavy are all these gifts together?
pub fn total_weight<T: Wrappable>(gifts: &[T]) -> u32 {
    gifts.iter().map(|x| x.weight_kg()).sum()
}

/// The heaviest gift, or `None` if there aren't any.
pub fn heaviest<T: Wrappable>(gifts: &[T]) -> Option<&T> {
    gifts.iter().max_by_key(|gift| gift.weight_kg())
}

/// The name of every gift.
///
/// `&[impl Wrappable]` is a shorter way of writing the same thing as
/// `total_weight`'s `<T: Wrappable>` and `&[T]`.
pub fn names(gifts: &[impl Wrappable]) -> Vec<String> {
    gifts.iter().map(|x| x.name()).collect()
}

/// A sack that holds one kind of gift: a `Sack<Book>` only holds books.
pub struct Sack<T> {
    pub label: String,
    pub gifts: Vec<T>,
}

/// These methods work for a sack of anything.
impl<T> Sack<T> {
    /// An empty sack. (Already written for you.)
    pub fn new(label: &str) -> Sack<T> {
        Sack {
            label: label.to_string(),
            gifts: Vec::new(),
        }
    }

    /// Put a gift in the sack. (Already written for you.)
    pub fn add(&mut self, gift: T) {
        self.gifts.push(gift);
    }
}

/// These methods only work for a sack of things that are `Wrappable`.
impl<T: Wrappable> Sack<T> {
    /// How heavy is the sack?
    pub fn weight(&self) -> u32 {
        self.gifts.iter().map(|x| x.weight_kg()).sum()
    }
}

// --- Part 2: lifetimes ------------------------------------------------------

/// A child's name and town, borrowed from their letter rather than copied.
///
/// `'a` says: this `SignOff` points into some text, and it can't outlive
/// that text.
#[derive(Debug, PartialEq)]
pub struct SignOff<'a> {
    pub name: &'a str,
    pub town: &'a str,
}

/// The last line of the letter that isn't blank, trimmed. `None` if the
/// letter is empty.
///
/// There's one `&str` in and one `&str` out, so Rust knows the answer is
/// borrowed from `letter`, and you don't need to write a lifetime.
pub fn sign_off_line(letter: &str) -> Option<&str> {
    letter
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(str::trim)
}

/// The child's name and town, from the sign-off at the end of the letter.
///
/// - The sign-off might start with `Love,`, or it might not.
/// - The name and town are either side of the last ` from `.
/// - `None` if there's no sign-off, no ` from `, or the name or town is
///   empty.
pub fn sign_off<'a>(letter: &'a str) -> Option<SignOff<'a>> {
    let sign_off_line = sign_off_line(letter)?;

    let step1 = match sign_off_line.rsplit_once("Love,") {
        None => sign_off_line,
        Some((_, b)) => b.trim(),
    };

    match step1.rsplit_once(" from ") {
        Some((name, town)) => Some(SignOff {
            name: name.trim(),
            town: town.trim(),
        }),
        None => None,
    }
}

/// The town from the letter, or `unknown` if there isn't one.
pub fn town_or<'a>(letter: &'a str, unknown: &'a str) -> &'a str {
    if let Some(sign_off_line) = sign_off(letter) {
        sign_off_line.town
    } else {
        unknown
    }
}
