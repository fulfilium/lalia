//! What a page starts with, read once.

use std::collections::BTreeSet;

use chrono::FixedOffset;
use prodrome::event::Hash;
use prodrome_json::{At, FromJson, Refused};

use crate::key::Key;
use crate::meeting::{Broken, Kept, Link, Seat, Shared};

pub struct Flags {
    /// The address that a link of this program starts with.
    pub address: String,
    /// The link that this page was opened with, when there was one.
    pub link: Option<Result<Link, Broken>>,
    /// Where the person's clock stands.
    pub zone: FixedOffset,
    pub device: Device,
}

/// What the device holds.
pub enum Device {
    /// No talk, and what a first one is made of.
    Empty(Fresh),
    Talk(Box<Seat>, Store),
}

/// Drawn once by the page from the browser's own randomness, for one talk.
#[derive(Clone)]
pub struct Fresh {
    pub key: Key,
    pub shared: Shared,
}

/// The part of a talk that a device holds, or that a program beside this one just added to it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Store {
    pub prints: Vec<String>,
    pub reached: BTreeSet<Hash>,
}

#[derive(FromJson)]
struct Wire {
    address: String,
    /// The part after `#`, empty when there is none.
    link: String,
    /// In minutes east of UTC.
    zone: i32,
    fresh: Fresh,
    seat: Option<Kept>,
    store: Store,
}

#[derive(FromJson)]
struct FreshWire {
    secret: String,
    shared: String,
}

#[derive(FromJson)]
struct StoreWire {
    prints: Vec<String>,
    reached: Vec<String>,
}

/// A refusal names the field and never its text, which may be a secret.
fn bad(field: &str) -> Refused {
    Refused::message(&format!("the page's {field} cannot be read"))
}

impl FromJson for Fresh {
    fn read(at: At<'_>) -> Result<Self, Refused> {
        let FreshWire { secret, shared } = FreshWire::read(at)?;
        Ok(Self {
            key: Key::read(secret).ok_or_else(|| bad("secret"))?,
            shared: Shared::read(shared).ok_or_else(|| bad("shared secret"))?,
        })
    }
}

impl FromJson for Store {
    fn read(at: At<'_>) -> Result<Self, Refused> {
        let StoreWire { prints, reached } = StoreWire::read(at)?;
        let reached = reached.into_iter().map(|name| Hash::new(name).ok());
        Ok(Self {
            prints,
            reached: reached.collect::<Option<_>>().ok_or_else(|| bad("names"))?,
        })
    }
}

impl FromJson for Flags {
    fn read(at: At<'_>) -> Result<Self, Refused> {
        let wire = Wire::read(at)?;
        let zone = wire.zone.checked_mul(60).and_then(FixedOffset::east_opt);
        let device = match wire.seat {
            None => Device::Empty(wire.fresh),
            Some(seat) => {
                let seat = seat.read().ok_or_else(|| bad("seat"))?;
                Device::Talk(Box::new(seat), wire.store)
            }
        };
        Ok(Self {
            address: wire.address,
            link: (!wire.link.is_empty()).then(|| Link::read(&wire.link)),
            zone: zone.ok_or_else(|| bad("zone"))?,
            device,
        })
    }
}
