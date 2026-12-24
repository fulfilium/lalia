//! A person's key.

use std::fmt;
use std::rc::Rc;

use prodrome::event::{Actor, Hash};
use prodrome::exchange;
use prodrome::literal::ProdromeError;
use prodrome::sign::{PublicKey, Secret, Signed};

use crate::letter::Letter;

/// A person's secret key. It has no `Debug`, so nothing prints it.
#[derive(Clone)]
pub struct Key {
    secret: Rc<Secret>,
    public: PublicKey,
    actor: Actor,
}

impl Key {
    /// The key whose seed is `text`, or nothing: a refusal must not hold the text.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let secret = Rc::new(Secret::new(text).ok()?);
        let public = secret.public();
        let actor = Actor::new(format!("k{}", public.as_str())).ok()?;
        Some(Self {
            secret,
            public,
            actor,
        })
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

    #[must_use]
    pub fn sign(&self, object: &Hash) -> Signed {
        self.secret.sign(object)
    }

    /// `letter` for the owner of `reader` alone, with its report signed.
    #[must_use]
    pub fn write_to(&self, reader: &PublicKey, letter: exchange::Letter) -> Letter {
        letter.sign(&self.secret, reader)
    }

    /// What this person's phone shows in the code of its answer and tells in no letter. The key makes it, so nothing more
    /// is kept.
    #[must_use]
    pub fn shown(&self, genesis: &Hash) -> Shown {
        let (text, genesis) = (self.text(), genesis.to_hex());
        Shown(Hash::of_bytes(format!("shown {genesis} {text}").as_bytes()))
    }

    /// The text that [`Key::read`] takes, for the device.
    pub(crate) fn text(&self) -> String {
        self.secret.expose_seed()
    }
}

/// What only a camera in front of a phone's answer has read. It has no text in `Debug`, because who knows it can say
/// that they were there.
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

/// For the code alone.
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
