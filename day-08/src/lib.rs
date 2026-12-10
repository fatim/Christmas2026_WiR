//! Day 8: Counting Chimneys
//!
//! Today the reference book and the chimney record go into `HashMap`s, so
//! looking someone up is quick, and the town report goes into a `BTreeMap`,
//! so the towns always come out in order.
//!
//! csv, serde and serde_json are already added for you. Replace each
//! `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-08
//! ```

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

/// The kinds of gift the Workshop makes. The same as Day 4.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum GiftKind {
    Teddy,
    Socks,
    Book,
}

/// One gift: what kind it is, how heavy it is, and how wide it is. The
/// same as Day 5.
#[derive(Debug, Clone, PartialEq)]
pub struct Gift {
    pub kind: GiftKind,
    pub weight_kg: u32,
    pub width_cm: u32,
}

impl Gift {
    /// Make a gift. (Already written for you.)
    pub fn new(kind: GiftKind, weight_kg: u32, width_cm: u32) -> Gift {
        Gift {
            kind,
            weight_kg,
            width_cm,
        }
    }
}

/// How a child has behaved this year. The same as Day 2.
#[derive(Debug, Clone, PartialEq)]
pub enum Behaviour {
    Nice,
    Naughty,
    Complicated { reason: String },
}

/// One child on the list. The same as Day 2.
#[derive(Debug, Clone, PartialEq)]
pub struct Child {
    pub name: String,
    pub town: String,
    pub behaviour: Behaviour,
}

/// One wrapped present, and the child it's for. The same as Day 5.
#[derive(Debug, Clone, PartialEq)]
pub struct Present {
    pub child: Child,
    pub gift: Gift,
}

impl Present {
    /// Wrap a gift for a child. (Already written for you.)
    pub fn new(child: Child, gift: Gift) -> Present {
        Present { child, gift }
    }

    /// How heavy this present is, in kilograms. (Already written for you:
    /// it's the one you wrote on Day 4.)
    pub fn weight(&self) -> u32 {
        self.gift.weight_kg
    }

    /// How wide this present is, in centimetres. (Already written for you:
    /// it's the one you wrote on Day 5.)
    pub fn width(&self) -> u32 {
        self.gift.width_cm
    }
}

/// One row of `data/santa_reference_book_of_addresses.csv`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AddressEntry {
    pub name: String,
    pub town: String,
    pub address: String,
}

/// One row of `data/chimney_record.csv`. An empty width means no chimney.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ChimneyEntry {
    pub address: String,
    pub chimney_width_cm: Option<u32>,
}

/// How a present gets into a home.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Route {
    Chimney,
    FrontDoor,
}

/// One planned delivery. New today: the child's `town`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Delivery {
    pub child: String,
    pub town: String,
    pub gift: GiftKind,
    pub address: String,
    pub route: Route,
}

/// How many presents are going to one town, and how.
///
/// `Default` gives you a `TownCount` with every number set to `0`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TownCount {
    pub chimneys: usize,
    pub front_doors: usize,
    pub needs_checking: usize,
}

/// The reference book: (name, town) → address.
///
/// A `type` like this is a shorter name for a longer type.
pub type AddressBook = HashMap<(String, String), String>;

/// The chimney record: address → chimney width, if there is a chimney.
pub type ChimneyRecord = HashMap<String, Option<u32>>;

/// Read the reference book into a `HashMap`, keyed by (name, town).
///
/// Read the rows the same way as on Day 5. Each row is a `Result`, and
/// you know `?` now.
pub fn load_address_book(data: &str) -> Result<AddressBook, csv::Error> {
    csv::Reader::from_reader(data.as_bytes())
        .deserialize::<AddressEntry>()
        .map(|entry| entry.map(|e| ((e.name, e.town), e.address)))
        .collect()
}

/// Read the chimney record into a `HashMap`, keyed by address.
pub fn load_chimneys(data: &str) -> Result<ChimneyRecord, csv::Error> {
    csv::Reader::from_reader(data.as_bytes())
        .deserialize::<ChimneyEntry>()
        .map(|entry| entry.map(|e| (e.address, e.chimney_width_cm)))
        .collect()
}

/// Look up a child's address in the book.
pub fn find_address(book: &AddressBook, name: &str, town: &str) -> Option<String> {
    book.get(&(name.to_owned(), town.to_owned())).cloned()
}

/// How wide is the chimney at this address? `None` if there's no chimney,
/// or if the address isn't in the record at all.
pub fn chimney_width(chimneys: &ChimneyRecord, address: &str) -> Option<u32> {
    chimneys.get(address).cloned().flatten()
}

/// Can this present go down the chimney? The same as Day 5: down the
/// chimney if there is one and the present fits, otherwise the front door.
pub fn route(present: &Present, chimney_width: Option<u32>) -> Route {
    match chimney_width {
        Some(width) if present.width() <= width => Route::Chimney,
        _ => Route::FrontDoor,
    }
}

/// Plan the delivery of one present, or `None` if the child isn't in the
/// book. Don't forget the new `town` field.
pub fn plan_delivery(
    present: &Present,
    book: &AddressBook,
    chimneys: &ChimneyRecord,
) -> Option<Delivery> {
    let address = find_address(book, &present.child.name, &present.child.town)?;
    let chimney_width = chimney_width(chimneys, &address);

    Some(Delivery {
        child: present.child.name.clone(),
        town: present.child.town.clone(),
        gift: present.gift.kind.clone(),
        address,
        route: route(present, chimney_width),
    })
}

/// How many presents are going to each town?
pub fn count_by_town(presents: &[Present]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for present in presents {
        *counts.entry(present.child.town.clone()).or_insert(0) += 1;
    }
    counts
}

/// For each town: how many presents go down the chimney, how many go
/// through the front door, and how many children need checking (because
/// `plan_delivery` gave back `None`).
pub fn town_report(
    presents: &[Present],
    book: &AddressBook,
    chimneys: &ChimneyRecord,
) -> BTreeMap<String, TownCount> {
    let mut report = BTreeMap::new();
    for present in presents {
        let town_count = report
            .entry(present.child.town.clone())
            .or_insert(TownCount::default());

        match plan_delivery(present, book, chimneys) {
            Some(delivery) => match delivery.route {
                Route::Chimney => town_count.chimneys += 1,
                Route::FrontDoor => town_count.front_doors += 1,
            },
            None => town_count.needs_checking += 1,
        }
    }
    report
}

/// Save the report as JSON.
pub fn report_json(report: &BTreeMap<String, TownCount>) -> String {
    serde_json::to_string(&report).unwrap()
}
