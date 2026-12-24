//! One person's side of an open talk: what they read, what they write, and what they have not seen.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use prosopon::ToastKind;
use viewtree::Scroll;

use crate::app::{Ask, Effect, keep, post, show_field};
use crate::device::{Fact, Store};
use crate::letter::Delivery;
use crate::meeting::Seat;
use crate::said::{Unfit, Words};
use crate::talk::{Place, Talk};

const NO_CLOCK: &str = "Not sent: the clock of this device is not set. Set it, then send again.";

const TOO_LONG: &str = "This is too long for one message. Send it in parts.";

pub(crate) fn refusal(words: &str) -> Effect {
    Effect::Toast {
        words: words.to_owned(),
        kind: ToastKind::Error,
    }
}

/// The box that a message is written in.
pub(crate) const DRAFT: &str = "draft";

/// Whether the reader sees the last message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reader {
    AtTheEnd,
    FurtherUp,
}

#[derive(Clone)]
pub struct Chat {
    pub talk: Talk,
    /// What arrived after the last message while the reader was further up.
    pub unseen: BTreeSet<Place>,
    pub draft: String,
    pub reader: Reader,
    /// How many letters could not be opened since the person last said that they know.
    pub unopened: usize,
    pub seat: Seat,
}

pub(crate) const END: Effect = Effect::Scroll { to: Scroll::End };

impl Chat {
    /// The talk with its reader at the end.
    #[must_use]
    pub fn open(seat: Seat, talk: Talk) -> Self {
        Self {
            talk,
            unseen: BTreeSet::new(),
            draft: String::new(),
            reader: Reader::AtTheEnd,
            unopened: 0,
            seat,
        }
    }

    /// The words leave the box, and the caret stays in it. A press carries no time, so the program asks for it.
    pub(crate) fn send(&mut self) -> Vec<Effect> {
        let first = match Words::try_from(self.draft.clone()) {
            Ok(words) => {
                self.draft.clear();
                let ask = Ask::Time(words);
                Some(Effect::Timer { ask, after: 0 })
            }
            Err(Unfit::Blank) => {
                self.draft.clear();
                None
            }
            Err(Unfit::TooLong) => Some(refusal(TOO_LONG)),
        };
        let focus = Effect::Focus {
            field: DRAFT.to_owned(),
        };
        first.into_iter().chain([focus]).collect()
    }

    pub(crate) fn sent(&mut self, words: &Words, now: DateTime<Utc>) -> Vec<Effect> {
        match self.talk.say(words, now) {
            Ok(news) => {
                self.reads(Reader::AtTheEnd);
                let told = self.talk.telling(&news).into_iter();
                let told = told.map(|letter| post(&self.seat.line(), &letter));
                [keep(Fact::wrote(&news))]
                    .into_iter()
                    .chain(told)
                    .chain([END])
                    .collect()
            }
            Err(_) => self.unsent(words),
        }
    }

    /// Gives the words back to the box.
    pub(crate) fn unsent(&mut self, words: &Words) -> Vec<Effect> {
        words.as_str().clone_into(&mut self.draft);
        vec![refusal(NO_CLOCK)]
    }

    pub(crate) fn hear(&mut self, delivery: Delivery) -> Vec<Effect> {
        let ((news, answers), follow) = self.reading(|talk| talk.hear(delivery.letters));
        self.unopened += delivery.unopened;
        let kept = keep(Fact::brought(&news, delivery.position));
        let answers = answers.iter();
        let answers = answers.map(|letter| post(&self.seat.line(), letter));
        [kept].into_iter().chain(answers).chain(follow).collect()
    }

    /// Another page of this person added to the device.
    pub(crate) fn join(&mut self, store: Store) -> Vec<Effect> {
        let ((), follow) = self.reading(|talk| talk.join(store.prints, &store.reached));
        follow.into_iter().collect()
    }

    /// Changes the talk by what arrived. A reader at the end stays there, and one further up is told of what came after
    /// the last message.
    fn reading<T>(&mut self, change: impl FnOnce(&mut Talk) -> T) -> (T, Option<Effect>) {
        let before = self.talk.clone();
        let told = change(&mut self.talk);
        let said = self.talk.said();
        let follow = match self.reader {
            Reader::AtTheEnd => (said.len() > before.said().len()).then_some(END),
            Reader::FurtherUp => {
                let last = before.said().keys().next_back();
                let after = said.keys().rev().take_while(|place| Some(*place) > last);
                self.unseen.extend(after.cloned());
                None
            }
        };
        (told, follow)
    }

    /// Goes to the first message that the reader was told of.
    pub(crate) fn show(&mut self) -> Option<Effect> {
        let first = std::mem::take(&mut self.unseen).pop_first()?;
        Some(show_field(first.row()))
    }

    pub(crate) fn reads(&mut self, reader: Reader) {
        self.reader = reader;
        match reader {
            Reader::AtTheEnd => self.unseen.clear(),
            Reader::FurtherUp => {}
        }
    }
}
