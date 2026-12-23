//! A message as the store keeps it.

use std::fmt;

use prodrome::event::Hash;
use prodrome::fold::sole::{One, Only, Whole};
use prodrome::literal::codec::{Constructor, Fields, Literal};
use prodrome::literal::{ProdromeError, Value};
use prodrome::schema::headed::{self, Body, Stored};
use prodrome::sign::PublicKey;

/// How many characters one message has at most, so that it fits in one letter however they are printed.
const MOST: usize = 10_000;

/// Why a text is no message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfit {
    Blank,
    TooLong,
}

impl fmt::Display for Unfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Blank => "no words",
            Self::TooLong => "too many words",
        })
    }
}

/// What a person wrote: words with something in them, without the space around them, that fit in one letter.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Words(String);

impl Words {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Words {
    type Error = Unfit;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        match text.trim() {
            "" => Err(Unfit::Blank),
            words if words.chars().count() > MOST => Err(Unfit::TooLong),
            words => Ok(Self(words.to_owned())),
        }
    }
}

prodrome::text_literal!(Words => |words| words.0.clone());

/// The root key of a person, as an event names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root(pub PublicKey);

impl TryFrom<String> for Root {
    type Error = ProdromeError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        PublicKey::new(text).map(Self)
    }
}

prodrome::text_literal!(Root => |root| root.0.as_str().to_owned());

/// What an event of the talk says. The person who invited says once whom they took as the other person.
#[derive(Clone, Debug, PartialEq, Eq, Literal)]
#[literal(key = "message")]
pub enum Says {
    Said {
        text: Words,
    },
    /// Their camera read the answer on the phone of `root`. `sight` proves it to that phone.
    TookBySight {
        root: Root,
        sight: Hash,
    },
    /// They typed the numbers that the owner of `root` read to them.
    TookByVoice {
        root: Root,
    },
}

pub type Event = headed::Event<Says>;

impl Body for Says {
    type Key = String;
    type Register = Only;
    type Registers<'a> = One<'a, Whole<Event>>;
    type Refusal = std::convert::Infallible;

    const NAME: &'static str = "Says";
    const EVENTS: &'static [Constructor] = <Self as Stored>::HEADED;

    fn writes(&self) -> impl Iterator<Item = Only> {
        std::iter::once(Only)
    }

    fn fields(&self) -> (Constructor, Vec<Value>) {
        self.headed_arm()
    }

    fn parse(fields: &mut Fields) -> Result<Event, ProdromeError> {
        <Self as Stored>::parse_event(fields)
    }
}
