//! The page of a talk: what one person's program does with what it is told.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, FixedOffset, Utc};
use prosopon::{Never, Nothing, Reply, ToastKind, answered};
use serde::Serialize;
use viewtree::host::Hosted;
use viewtree::kit::Reading;
use viewtree::state::ObjectKey;
use viewtree::{Answer, Beside, Handle, Node, Program, Scroll, Source, Subs};

use crate::flags::Flags;
use crate::letter::{Letter, Wire};
use crate::said::Words;
use crate::talk::{By, Message, Place, Reached, Talk};
use crate::view;

/// Where letters leave from and arrive at.
const LETTERS: &str = "/letters";

const NO_CLOCK: &str = "Not sent: the clock of this device is not set. Set it, then send again.";

/// The box that a message is written in.
pub(crate) const DRAFT: &str = "draft";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Network {
    Here,
    Away,
}

/// Whether the reader sees the last message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reader {
    AtTheEnd,
    FurtherUp,
}

#[derive(Clone)]
pub struct Model {
    pub talk: Talk,
    /// Messages that arrived late, with a place before one that was shown already. They wait for a press, so that
    /// nothing moves while it is read.
    pub late: BTreeSet<Place>,
    pub draft: String,
    pub network: Network,
    pub reader: Reader,
    pub zone: FixedOffset,
}

#[derive(Clone, Debug)]
pub enum Msg {
    Typed(String),
    Send,
    /// The words that were sent, with the time at which they were.
    Sent(Words, DateTime<Utc>),
    /// The words that were sent while the clock told no time.
    Unsent(Words),
    Heard(Letter),
    /// Show the messages that wait.
    Show,
    Network(Network),
    Reader(Reader),
    /// The answer to a letter: it left, or there was no network.
    Posted(Network),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ask {
    /// A press carries no time, so the program asks for it.
    Time(Words),
    Post,
}

viewtree::kinded!(Ask: Time, Post);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Letters {
    Letters,
}

viewtree::kinded!(Letters: Letters);

/// What the page tells of itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Local {
    /// Whether the reader sees the end of the page.
    End,
}

viewtree::kinded!(Local: End);

type Effect = prosopon::Effect<Ask, Wire, Never>;
type Slot = prosopon::Slot<Local, Ask, Letters>;
type Input<B> = prosopon::Input<Nothing, Local, Ask, Letters, B>;

fn post(letter: Letter) -> Effect {
    Effect::Post {
        ask: Ask::Post,
        path: LETTERS.to_owned(),
        body: letter.into(),
    }
}

impl Model {
    /// The messages that stand on the page: all but the late ones.
    pub(crate) fn shown(&self) -> BTreeMap<Place, Message> {
        let said = self.talk.said().iter();
        said.filter(|(place, _)| !self.late.contains(place))
            .map(|(place, message)| (place.clone(), message.clone()))
            .collect()
    }

    /// Gives the words back to the box.
    fn unsent(&mut self, words: &Words) -> Vec<Effect> {
        words.as_str().clone_into(&mut self.draft);
        vec![Effect::Toast {
            words: NO_CLOCK.to_owned(),
            kind: ToastKind::Error,
        }]
    }
}

const END: Effect = Effect::Scroll { to: Scroll::End };

pub struct Chat;

impl Program for Chat {
    type Model = Model;
    type Msg = Msg;
    type Effect = Effect;
    type Flags = Flags;
    type Slot = Slot;
    type Sub = prosopon::Sub<Local, Never>;

    fn init(Flags { talk, zone }: Flags) -> (Model, Vec<Effect>) {
        let (network, reader) = (Network::Here, Reader::AtTheEnd);
        (
            Model {
                talk,
                late: BTreeSet::new(),
                draft: String::new(),
                network,
                reader,
                zone,
            },
            Vec::new(),
        )
    }

    fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Typed(draft) => {
                model.draft = draft;
                Vec::new()
            }
            Msg::Send => {
                let words = Words::try_from(std::mem::take(&mut model.draft)).ok();
                let time = words.map(|words| Effect::Timer {
                    ask: Ask::Time(words),
                    after: 0,
                });
                let focus = Effect::Focus {
                    field: DRAFT.to_owned(),
                };
                time.into_iter().chain([focus]).collect()
            }
            Msg::Sent(words, now) => match model.talk.say(words.clone(), now) {
                Ok(()) => {
                    model.late.clear();
                    vec![post(model.talk.tell()), END]
                }
                Err(_) => model.unsent(&words),
            },
            Msg::Unsent(words) => model.unsent(&words),
            Msg::Heard(letter) => {
                let before = model.shown();
                let answer = model.talk.hear(letter).map(post);
                let last = before.last_key_value().map(|(place, _)| place);
                let said = model.talk.said().keys();
                let late = said.filter(|place| Some(*place) < last && !before.contains_key(place));
                model.late = late.cloned().collect();
                let follows =
                    model.reader == Reader::AtTheEnd && model.shown().len() > before.len();
                answer.into_iter().chain(follows.then_some(END)).collect()
            }
            Msg::Show => {
                let first = std::mem::take(&mut model.late).pop_first();
                let to = first.map(|place| Scroll::Into { field: place.row() });
                to.map(|to| Effect::Scroll { to }).into_iter().collect()
            }
            Msg::Network(network) => {
                model.network = network;
                match network {
                    Network::Here => vec![post(model.talk.tell())],
                    Network::Away => Vec::new(),
                }
            }
            Msg::Reader(reader) => {
                model.reader = reader;
                Vec::new()
            }
            Msg::Posted(network) => {
                model.network = network;
                Vec::new()
            }
        }
    }

    fn view(model: &Model) -> Node<Msg> {
        view::page(model)
    }

    fn holds(msg: &Msg) -> Option<Source<Slot>> {
        matches!(msg, Msg::Reader(_)).then_some(Source::Slot(Slot::Held(Local::End)))
    }

    /// My messages that have not arrived. A letter that says that one has arrived answers me, so it is not held back as
    /// news that would move the page.
    fn unanswered(model: &Model) -> BTreeSet<ObjectKey> {
        let said = model.talk.said().iter();
        said.filter(|(_, message)| message.by == By::Me(Reached::Here))
            .map(|(place, _)| ObjectKey(place.name.to_hex()))
            .collect()
    }

    fn subscriptions(_: &Model) -> Subs<Slot, Self::Sub> {
        [
            prosopon::stream(Letters::Letters, LETTERS.to_owned()),
            prosopon::watch(Local::End, Local::End),
        ]
        .into_iter()
        .collect()
    }
}

/// What the page says, read once. What cannot be read is not heard.
fn heard(input: Input<viewtree::Text>) -> Option<Msg> {
    match input {
        Input::Heard {
            ask: Letters::Letters,
            frame,
            ..
        } => Letter::read(&frame).map(Msg::Heard),
        Input::Opened {
            ask: Letters::Letters,
        } => Some(Msg::Network(Network::Here)),
        Input::Lost {
            ask: Letters::Letters,
        } => Some(Msg::Network(Network::Away)),
        Input::Answered {
            ask: Ask::Time(words),
            answer,
        } => {
            let now = answered::<i64>(answer)
                .ok()
                .and_then(DateTime::from_timestamp_millis);
            Some(match now {
                Some(now) => Msg::Sent(words, now),
                None => Msg::Unsent(words),
            })
        }
        Input::Answered {
            ask: Ask::Post,
            answer,
        } => Some(Msg::Posted(match answer {
            Answer::Done { .. } | Answer::Refused { .. } => Network::Here,
            Answer::Unreached => Network::Away,
        })),
        Input::Held {
            ask: Local::End,
            reading: Reading::Val { v },
            ..
        } => {
            let seen = answered::<bool>(v).ok()?;
            Some(Msg::Reader(if seen {
                Reader::AtTheEnd
            } else {
                Reader::FurtherUp
            }))
        }
        Input::Held {
            ask: Local::End,
            reading: Reading::Loading | Reading::Error { .. },
            ..
        }
        | Input::Context(Nothing {}) => None,
    }
}

impl Hosted for Chat {
    type Told = prosopon::Effect<Handle, Wire, Never>;
    fn told(effect: Effect, ask: impl FnMut(Slot) -> Handle) -> Self::Told {
        prosopon::told(effect, ask)
    }

    type Input = prosopon::Input<Nothing, Handle, Handle, Handle, Beside>;
    fn input(input: Self::Input, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        input.resolve(ask).and_then(|input| heard(input.bare()))
    }

    type Reply = Reply<Handle, Handle>;
    fn reply(
        reply: Self::Reply,
        text: Vec<u8>,
        ask: impl FnOnce(Handle) -> Option<Slot>,
    ) -> Option<Msg> {
        reply.resolve(ask).and_then(|reply| heard(reply.with(text)))
    }
}
