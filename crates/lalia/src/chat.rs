//! One person's side of an open talk: what they read, what they write, and what they have not seen.

use chrono::DateTime;
use prosopon::{Thing, ToastKind};
use viewtree::{Moment, Scroll, Whose};

use crate::app::{Effect, keep, post};
use crate::device::Fact;
use crate::letter::{Delivery, Position};
use crate::meeting::Seat;
use crate::said::{Unfit, Words};
use crate::talk::Talk;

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

/// Keeps what letters brought to `talk`, and how far they read the mailbox.
pub(crate) fn brought(talk: &Talk, read: Option<Position>) -> Option<Effect> {
    let read = read.map(|read| Fact::Read(read).into());
    let things: Vec<Thing> = talk.unkept().into_iter().chain(read).collect();
    (!things.is_empty()).then(|| keep(Whose::Outside, things))
}

#[derive(Clone)]
pub struct Chat {
    pub talk: Talk,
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
            draft: String::new(),
            reader: Reader::AtTheEnd,
            unopened: 0,
            seat,
        }
    }

    /// The words leave the box once they are said, and the caret stays in it.
    pub(crate) fn send(&mut self, pressed: Moment) -> Vec<Effect> {
        let effects = match Words::try_from(self.draft.clone()) {
            Ok(words) => self.say(&words, pressed),
            Err(Unfit::Blank) => {
                self.draft.clear();
                Vec::new()
            }
            Err(Unfit::TooLong) => vec![refusal(TOO_LONG)],
        };
        let focus = Effect::Focus {
            field: DRAFT.to_owned(),
        };
        effects.into_iter().chain([focus]).collect()
    }

    fn say(&mut self, words: &Words, pressed: Moment) -> Vec<Effect> {
        let now = DateTime::from_timestamp_millis(pressed.0);
        let Some(told) = now.and_then(|now| self.talk.say(words, now).ok()) else {
            return vec![refusal(NO_CLOCK)];
        };
        self.draft.clear();
        self.reader = Reader::AtTheEnd;
        let told = told.iter().map(|letter| post(&self.seat.line(), letter));
        [keep(Whose::Person, self.talk.unkept())]
            .into_iter()
            .chain(told)
            .chain([END])
            .collect()
    }

    pub(crate) fn hear(&mut self, delivery: Delivery) -> Vec<Effect> {
        let (answers, follow) = self.reading(|talk| talk.hear(delivery.letters));
        self.unopened += delivery.unopened;
        let kept = brought(&self.talk, delivery.read);
        let answers = answers.iter();
        let answers = answers.map(|letter| post(&self.seat.line(), letter));
        kept.into_iter().chain(answers).chain(follow).collect()
    }

    /// Another page of this person added to the device.
    pub(crate) fn join(&mut self, things: &[Thing]) -> Vec<Effect> {
        let ((), follow) = self.reading(|talk| talk.join(things));
        follow.into_iter().collect()
    }

    /// Changes the talk by what arrived. A reader at the end stays there.
    fn reading<T>(&mut self, change: impl FnOnce(&mut Talk) -> T) -> (T, Option<Effect>) {
        let before = self.talk.said().len();
        let told = change(&mut self.talk);
        let follow = match self.reader {
            Reader::AtTheEnd => (self.talk.said().len() > before).then_some(END),
            Reader::FurtherUp => None,
        };
        (told, follow)
    }
}
