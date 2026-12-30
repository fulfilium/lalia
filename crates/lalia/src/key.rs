//! Who a person is in a talk, and what a camera reads off their phone.

use std::fmt;

use prodrome::event::{Actor, Hash};
use prodrome::literal::ProdromeError;
use prodrome::sign::PublicKey;

/// The public half of the key of a person's device. The device signs, and nothing here can read the other half.
#[derive(Clone, Debug)]
pub struct Key {
    public: PublicKey,
    actor: Actor,
}

impl Key {
    /// The key that `text` names, or nothing.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let public = PublicKey::new(text).ok()?;
        let actor = Actor::new(format!("k{}", public.as_str())).ok()?;
        Some(Self { public, actor })
    }

    #[must_use]
    pub fn public(&self) -> &PublicKey {
        &self.public
    }

    /// The name that this person writes under. It tells nothing but the key, and the two people's names differ with no
    /// agreement.
    #[must_use]
    pub fn actor(&self) -> &Actor {
        &self.actor
    }
}

/// What only a camera in front of a phone's answer has read. The phone draws it, so it is known to nobody else. It has no
/// text in `Debug`, because who knows it can say that they were there.
#[derive(Clone, PartialEq, Eq)]
pub struct Shown(Hash);

impl Shown {
    pub fn new(text: &str) -> Result<Self, ProdromeError> {
        Hash::new(text.to_owned()).map(Self)
    }

    /// What the owner of `taker` signs to say that their camera read this. It holds for no other taker, so nobody can
    /// use it again, and it does not give away what was shown.
    #[must_use]
    pub fn read_by(&self, taker: &PublicKey) -> Hash {
        Hash::of_bytes(format!("read {self} {}", taker.as_str()).as_bytes())
    }
}

/// For the code and the device alone.
impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.to_hex())
    }
}

impl fmt::Debug for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Shown")
    }
}
