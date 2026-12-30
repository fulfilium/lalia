//! What a page starts with, read once.

use prodrome_json::{At, FromJson, Refused};
use prosopon::{Facts as _, Thing};
use prosopon_store::run::Run;

use crate::device::Held;
use crate::key::{Key, Shown};
use crate::meeting::{Broken, Link, Seat, Shared};

pub struct Flags {
    /// The address that a link of this program starts with.
    pub address: String,
    /// The link that this page was opened with, when there was one.
    pub link: Option<Result<Link, Broken>>,
    pub device: Device,
    /// The name of this load of the page. The page draws it and does not keep it.
    pub run: Run,
}

/// What the device holds.
pub enum Device {
    /// No talk, and what a first one is made of.
    Empty(Fresh),
    /// The seat, and all that the device holds. The talk drops what is not of it.
    Talk(Box<Seat>, Vec<Thing>),
}

/// What a first talk is made of: the device's key, and what the page draws once from the browser's own randomness.
#[derive(Clone)]
pub struct Fresh {
    pub key: Key,
    pub shared: Shared,
    pub shown: Shown,
}

#[derive(FromJson)]
struct Wire {
    address: String,
    /// The part after `#`, empty when there is none.
    link: String,
    /// The public half of the key that the device signs with.
    key: String,
    fresh: FreshWire,
    device: prosopon::Device,
    run: Run,
}

#[derive(FromJson)]
struct FreshWire {
    shared: String,
    shown: String,
}

/// A refusal names the field and never its text, which may be a secret.
fn bad(field: &str) -> Refused {
    Refused::message(&format!("the page's {field} cannot be read"))
}

impl FromJson for Flags {
    fn read(at: At<'_>) -> Result<Self, Refused> {
        let wire = Wire::read(at)?;
        let key = Key::read(&wire.key).ok_or_else(|| bad("key"))?;
        let things = wire.device.things();
        let held = Held::of(things);
        let device = match held.seat {
            None => {
                let FreshWire { shared, shown } = wire.fresh;
                Device::Empty(Fresh {
                    key,
                    shared: Shared::read(shared).ok_or_else(|| bad("shared secret"))?,
                    shown: Shown::new(&shown).map_err(|_| bad("shown value"))?,
                })
            }
            Some(seat) => {
                let seat = seat.read(key).ok_or_else(|| bad("seat"))?;
                Device::Talk(Box::new(seat), things.to_vec())
            }
        };
        Ok(Self {
            address: wire.address,
            link: (!wire.link.is_empty()).then(|| Link::read(&wire.link)),
            device,
            run: wire.run,
        })
    }
}
