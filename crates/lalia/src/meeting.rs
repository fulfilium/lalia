//! How two people meet: what each program holds of its own authority, and what passes between the two phones.

use std::fmt;

use prodrome::event::Hash;
use prodrome::genesis::{Genesis, mk_genesis};
use prodrome::sign::PublicKey;
use prodrome_json::{At, FromJson, Refused};
use serde::{Serialize, Serializer};

use crate::device::Position;
use crate::key::{Key, Shown};
use crate::talk::name_of;

/// What the invite gives to both people and to nobody else: 32 random bytes. The talk is named by it, and the page derives
/// from it where letters go and how they are sealed.
#[derive(Clone, PartialEq, Eq)]
pub struct Shared {
    text: String,
    genesis: Genesis,
}

impl Shared {
    /// The secret that `text` is, or nothing: a refusal must not hold the text.
    #[must_use]
    pub fn read(text: String) -> Option<Self> {
        let text = Hash::new(text).ok()?.to_hex();
        let nonce = Hash::of_bytes(format!("talk {text}").as_bytes()).to_hex();
        let genesis = mk_genesis("", &nonce[..32]).ok()?;
        Some(Self { text, genesis })
    }

    #[must_use]
    pub fn genesis(&self) -> &Genesis {
        &self.genesis
    }
}

/// For the invite, the device, and the page that seals the letters.
impl fmt::Display for Shared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Serialize for Shared {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl fmt::Debug for Shared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Shared")
    }
}

/// Where a person's letters go and where those for them come from. The page derives the mailboxes and the keys from it, and
/// it goes no further than the page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Mail {
    /// The talk that the letters are for. A delivery says it too.
    talk: MailId,
    writer: Writer,
    shared: Shared,
    /// The last letter that this talk has heard, which is read on from.
    after: Option<Position>,
}

/// Which talk of this page: its name, and for whom its letters are. When somebody is taken, another talk of the same
/// name begins, and what was asked for the first is not for it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MailId(Hash, PublicKey);

/// For the page, which says it with each delivery, and for the device.
impl fmt::Display for MailId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.0.to_hex(), self.1.as_str())
    }
}

impl Serialize for MailId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl FromJson for MailId {
    fn read(at: At<'_>) -> Result<Self, Refused> {
        let text = String::read(at)?;
        let read = |(name, reader): (&str, &str)| {
            Some(Self(Hash::new(name).ok()?, PublicKey::new(reader).ok()?))
        };
        let id = text.split_once('.').and_then(read);
        id.ok_or_else(|| Refused::message(&"a talk is named by its hash and by whom it is with"))
    }
}

/// Whose letters a direction holds. The page knows them by these names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
enum Writer {
    Inviter,
    Answerer,
}

/// Whom a person writes with. No letter can take a root: only a link that a person opened, or numbers that they typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whom {
    /// I invited, and took nobody yet.
    Awaited,
    /// I invited, and took them.
    Took(PublicKey, How),
    /// The invite named them, and I have no word yet that they are who invited me and took me. Until then my answer
    /// shows `shown`, which only their camera can have read.
    Inviter { them: PublicKey, shown: Shown },
    /// The invite named them, and they took me.
    TakenBy(PublicKey),
}

/// How the person who invited knew the phone of the one they took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Their camera read what only its screen showed. This is what proves it: [`Shown::read_by`](crate::key::Shown).
    Sight(Hash),
    /// They typed the numbers that were read to them.
    Voice,
}

/// What one program holds of its own authority in one talk. The device keeps it beside the talk and never in it, because
/// the other person writes in the talk.
#[derive(Clone)]
pub struct Seat {
    pub key: Key,
    pub shared: Shared,
    pub whom: Whom,
}

impl Seat {
    /// The mail of this seat's talk, which has heard the letters up to `after`.
    #[must_use]
    pub fn mail(&self, after: Option<Position>) -> Mail {
        let writer = match &self.whom {
            Whom::Awaited | Whom::Took(..) => Writer::Inviter,
            Whom::Inviter { .. } | Whom::TakenBy(_) => Writer::Answerer,
        };
        Mail {
            talk: self.id(),
            writer,
            shared: self.shared.clone(),
            after,
        }
    }

    #[must_use]
    pub fn id(&self) -> MailId {
        MailId(name_of(self.shared.genesis()), self.reader().clone())
    }

    /// Whom this person's letters are for. One who took nobody yet knows no reader, and writes to their own key: the other
    /// program takes the objects alone.
    #[must_use]
    pub fn reader(&self) -> &PublicKey {
        match &self.whom {
            Whom::Awaited => self.key.public(),
            Whom::Took(them, _) | Whom::Inviter { them, .. } | Whom::TakenBy(them) => them,
        }
    }

    #[must_use]
    pub fn with(self, whom: Whom) -> Self {
        Self { whom, ..self }
    }
}

/// A seat as the device keeps it. It holds the invite's secret, so it has no `Debug`. A later state of a seat is greater, and of
/// two seats that two pages took at once each page finds the same one.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, FromJson)]
pub struct Kept {
    whom: KeptWhom,
    shared: String,
}

/// In the order in which a seat has them.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, FromJson)]
#[serde(rename_all = "snake_case")]
enum KeptWhom {
    Awaited,
    Inviter { root: String, shown: String },
    TookBySight { root: String, sight: String },
    TookByVoice(String),
    TakenBy(String),
}

impl From<&Seat> for Kept {
    fn from(seat: &Seat) -> Self {
        let text = |root: &PublicKey| root.as_str().to_owned();
        Self {
            shared: seat.shared.to_string(),
            whom: match &seat.whom {
                Whom::Awaited => KeptWhom::Awaited,
                Whom::Inviter { them, shown } => KeptWhom::Inviter {
                    root: text(them),
                    shown: shown.to_string(),
                },
                Whom::Took(root, How::Sight(sight)) => KeptWhom::TookBySight {
                    root: text(root),
                    sight: sight.to_hex(),
                },
                Whom::Took(root, How::Voice) => KeptWhom::TookByVoice(text(root)),
                Whom::TakenBy(root) => KeptWhom::TakenBy(text(root)),
            },
        }
    }
}

impl Kept {
    #[must_use]
    pub fn read(self, key: Key) -> Option<Seat> {
        Some(Seat {
            key,
            shared: Shared::read(self.shared)?,
            whom: match self.whom {
                KeptWhom::Awaited => Whom::Awaited,
                KeptWhom::Inviter { root, shown } => Whom::Inviter {
                    them: PublicKey::new(root).ok()?,
                    shown: Shown::new(&shown).ok()?,
                },
                KeptWhom::TookBySight { root, sight } => {
                    let how = How::Sight(Hash::new(sight).ok()?);
                    Whom::Took(PublicKey::new(root).ok()?, how)
                }
                KeptWhom::TookByVoice(root) => Whom::Took(PublicKey::new(root).ok()?, How::Voice),
                KeptWhom::TakenBy(root) => Whom::TakenBy(PublicKey::new(root).ok()?),
            },
        })
    }
}

/// What the code on a phone says to the camera of the other: which talk, and whose phone shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Invite {
        shared: Shared,
        inviter: PublicKey,
    },
    Answer {
        genesis: Genesis,
        answerer: PublicKey,
        shown: Shown,
    },
}

/// A link of which a part is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Broken;

impl Link {
    /// The link whose part after `#` is `text`.
    pub fn read(text: &str) -> Result<Self, Broken> {
        let parts: Vec<&str> = text.split('.').collect();
        let root = |root: &str| PublicKey::new(root).map_err(|_| Broken);
        match parts[..] {
            ["invite", shared, inviter] => {
                let shared = Shared::read(shared.to_owned()).ok_or(Broken)?;
                let inviter = root(inviter)?;
                Ok(Self::Invite { shared, inviter })
            }
            ["answer", nonce, answerer, shown] => Ok(Self::Answer {
                genesis: mk_genesis("", nonce).map_err(|_| Broken)?,
                answerer: root(answerer)?,
                shown: Shown::new(shown).map_err(|_| Broken)?,
            }),
            _ => Err(Broken),
        }
    }
}

/// The part after `#`, which no server receives.
impl fmt::Display for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invite { shared, inviter } => write!(f, "invite.{shared}.{}", inviter.as_str()),
            Self::Answer {
                genesis,
                answerer,
                shown,
            } => {
                let (nonce, root) = (genesis.nonce.as_str(), answerer.as_str());
                write!(f, "answer.{nonce}.{root}.{shown}")
            }
        }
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
