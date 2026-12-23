//! A person's key.

use std::rc::Rc;

use prodrome::event::{Actor, Hash};
use prodrome::sign::{PublicKey, Secret, Signed};

/// A person's secret key, with the text that the device keeps of it. It has no `Debug`, so nothing prints it.
#[derive(Clone)]
pub struct Key {
    text: String,
    secret: Rc<Secret>,
    public: PublicKey,
    actor: Actor,
}

impl Key {
    /// The key whose seed is `text`, or nothing: a refusal must not hold the text.
    #[must_use]
    pub fn read(text: String) -> Option<Self> {
        let secret = Rc::new(Secret::new(&text).ok()?);
        let public = secret.public();
        let actor = Actor::new(format!("k{}", public.as_str())).ok()?;
        Some(Self {
            text,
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

    pub(crate) fn text(&self) -> &str {
        &self.text
    }
}
