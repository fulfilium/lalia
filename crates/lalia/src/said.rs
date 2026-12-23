//! A message as the store keeps it.

use prodrome::fold::sole::{One, Only, Whole};
use prodrome::literal::codec::{Constructor, Fields, Literal};
use prodrome::literal::{ProdromeError, Value};
use prodrome::schema::headed::{self, Body, Stored};

/// What a person wrote: words with something in them, without the space around them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Words(String);

impl Words {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Words {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        match text.trim() {
            "" => Err("no words"),
            words => Ok(Self(words.to_owned())),
        }
    }
}

prodrome::text_literal!(Words => |words| words.0.clone());

/// What an event of the talk says: the talk has one kind of event.
#[derive(Clone, Debug, PartialEq, Eq, Literal)]
#[literal(key = "message")]
pub enum Says {
    Said { text: Words },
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
