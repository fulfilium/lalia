//! How two people meet: what each program holds of its own authority, and what passes between the two phones.

use std::fmt;

use prodrome::event::Hash;
use prodrome::genesis::{Genesis, mk_genesis};
use prodrome::sign::PublicKey;
use prodrome_json::FromJson;
use serde::Serialize;

use crate::key::Key;
use crate::talk::Talk;

/// Whom a person writes with. No letter can take a root: only a link that a person opened, or numbers that they typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whom {
    /// I invited, and took nobody yet.
    Awaited,
    /// The invite named them, and they have not taken me yet.
    Inviter(PublicKey),
    /// Each has taken the other.
    Met(PublicKey),
}

/// What one program holds of its own authority in one talk. The device keeps it beside the talk and never in it, because
/// the other person writes in the talk.
#[derive(Clone)]
pub struct Seat {
    pub key: Key,
    pub genesis: Genesis,
    pub whom: Whom,
}

impl Seat {
    /// The talk of this person with the owner of `them`, with nothing said.
    #[must_use]
    pub fn talk(&self, them: &PublicKey) -> Talk {
        Talk::enter(&self.genesis, self.key.clone(), them.clone())
    }

    #[must_use]
    pub fn with(self, whom: Whom) -> Self {
        Self { whom, ..self }
    }
}

/// A seat as the device keeps it. It holds the secret, so it has no `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, FromJson)]
pub struct Kept {
    secret: String,
    nonce: String,
    whom: KeptWhom,
}

#[derive(Clone, PartialEq, Eq, Serialize, FromJson)]
#[serde(rename_all = "snake_case")]
enum KeptWhom {
    Awaited,
    Inviter(String),
    Met(String),
}

impl From<&Seat> for Kept {
    fn from(seat: &Seat) -> Self {
        let text = |root: &PublicKey| root.as_str().to_owned();
        Self {
            secret: seat.key.text().to_owned(),
            nonce: seat.genesis.nonce.as_str().to_owned(),
            whom: match &seat.whom {
                Whom::Awaited => KeptWhom::Awaited,
                Whom::Inviter(root) => KeptWhom::Inviter(text(root)),
                Whom::Met(root) => KeptWhom::Met(text(root)),
            },
        }
    }
}

impl Kept {
    #[must_use]
    pub fn read(self) -> Option<Seat> {
        Some(Seat {
            key: Key::read(self.secret)?,
            genesis: mk_genesis("", &self.nonce).ok()?,
            whom: match self.whom {
                KeptWhom::Awaited => Whom::Awaited,
                KeptWhom::Inviter(root) => Whom::Inviter(PublicKey::new(root).ok()?),
                KeptWhom::Met(root) => Whom::Met(PublicKey::new(root).ok()?),
            },
        })
    }
}

/// What the code on a phone says to the camera of the other: which talk, and whose phone shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Invite {
        genesis: Genesis,
        inviter: PublicKey,
    },
    Answer {
        genesis: Genesis,
        answerer: PublicKey,
    },
}

/// A link of which a part is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Broken;

impl Link {
    /// The link whose part after `#` is `text`.
    pub fn read(text: &str) -> Result<Self, Broken> {
        let mut parts = text.split('.');
        let (Some(kind), Some(nonce), Some(root), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(Broken);
        };
        let genesis = mk_genesis("", nonce).map_err(|_| Broken)?;
        let root = PublicKey::new(root).map_err(|_| Broken)?;
        match kind {
            "invite" => Ok(Self::Invite {
                genesis,
                inviter: root,
            }),
            "answer" => Ok(Self::Answer {
                genesis,
                answerer: root,
            }),
            _ => Err(Broken),
        }
    }
}

/// The part after `#`, which no server receives.
impl fmt::Display for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, genesis, root) = match self {
            Self::Invite { genesis, inviter } => ("invite", genesis, inviter),
            Self::Answer { genesis, answerer } => ("answer", genesis, answerer),
        };
        write!(f, "{kind}.{}.{}", genesis.nonce.as_str(), root.as_str())
    }
}

/// What two people read to each other on the phone: 16 digits that are the same on both sides only when both programs
/// hold the same two roots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numbers(u64);

const DIGITS: u64 = 10_000_000_000_000_000;

impl Numbers {
    #[must_use]
    pub fn of(genesis: &Genesis, inviter: &PublicKey, answerer: &PublicKey) -> Self {
        let (nonce, inviter, answerer) =
            (genesis.nonce.as_str(), inviter.as_str(), answerer.as_str());
        let digest = Hash::of_bytes(format!("numbers {nonce} {inviter} {answerer}").as_bytes());
        // `rest` stays under 10^16, so 256 of it fit in 64 bits.
        let digits = digest.to_digest().into_iter();
        Self(digits.fold(0, |rest, byte| (rest * 256 + u64::from(byte)) % DIGITS))
    }

    /// The numbers that a person typed, once all 16 digits are there, whatever stands between them.
    #[must_use]
    pub fn read(typed: &str) -> Option<Self> {
        let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
        (digits.len() == 16).then(|| digits.parse().ok().map(Self))?
    }
}

/// Four groups of four, as a person reads them aloud.
impl fmt::Display for Numbers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = format!("{:016}", self.0);
        let (first, second) = digits.split_at(8);
        let [first, second] = [first, second].map(|eight| eight.split_at(4));
        write!(f, "{} {} {} {}", first.0, first.1, second.0, second.1)
    }
}
