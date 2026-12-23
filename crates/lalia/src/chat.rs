//! One person's side of an open talk: what they read, what they write, and what they have not seen.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use prosopon::ToastKind;
use viewtree::Scroll;

use crate::app::{Ask, Effect, keep, post, show_field};
use crate::flags::Store;
use crate::letter::Delivery;
use crate::meeting::Line;
use crate::said::{Unfit, Words};
use crate::talk::{Message, Place, Talk};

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

/// Where a message stands that arrived out of view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unseen {
    /// Before one that was shown already. It is not drawn until the person asks, because it would move what they read.
    Above,
    /// After the last one, where a reader further up does not see it.
    Below,
}

#[derive(Clone)]
pub struct Chat {
    pub talk: Talk,
    pub unseen: BTreeMap<Place, Unseen>,
    pub draft: String,
    pub reader: Reader,
    /// How many letters could not be opened since the person last said that they know.
    pub unopened: usize,
    line: Line,
}

pub(crate) const END: Effect = Effect::Scroll { to: Scroll::End };

impl Chat {
    /// The talk with its reader at the end.
    #[must_use]
    pub fn open(line: Line, talk: Talk) -> Self {
        Self {
            talk,
            unseen: BTreeMap::new(),
            draft: String::new(),
            reader: Reader::AtTheEnd,
            unopened: 0,
            line,
        }
    }

    #[must_use]
    pub fn line(&self) -> &Line {
        &self.line
    }

    /// The messages that stand on the page.
    #[must_use]
    pub fn shown(&self) -> BTreeMap<Place, Message> {
        let said = self.talk.said().iter();
        said.filter(|(place, _)| self.unseen.get(place) != Some(&Unseen::Above))
            .map(|(place, message)| (place.clone(), message.clone()))
            .collect()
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
        match self.talk.say(words.clone(), now) {
            Ok(news) => {
                self.unseen.clear();
                vec![
                    keep(&news, None),
                    post(&self.line, self.talk.telling(&news)),
                    END,
                ]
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
        let ((news, answer), follow) = self.reading(|talk| talk.hear(delivery.letters));
        self.unopened += delivery.unopened;
        let kept = keep(&news, Some(delivery.position));
        let answer = answer.map(|letter| post(&self.line, letter));
        [kept].into_iter().chain(answer).chain(follow).collect()
    }

    /// Another page of this person added to the device.
    pub(crate) fn join(&mut self, store: Store) -> Vec<Effect> {
        let ((), follow) = self.reading(|talk| talk.join(store.prints, &store.reached));
        follow.into_iter().collect()
    }

    /// Changes the talk by what arrived, and notes what the reader does not see of it. A reader at the end follows.
    fn reading<T>(&mut self, change: impl FnOnce(&mut Talk) -> T) -> (T, Option<Effect>) {
        let shown: BTreeSet<Place> = self.shown().into_keys().collect();
        let told = change(&mut self.talk);
        let (last, mut follow) = (shown.last(), None);
        for place in self.talk.said().keys() {
            if shown.contains(place) {
                continue;
            }
            if Some(place) < last {
                self.unseen.insert(place.clone(), Unseen::Above);
            } else {
                match self.reader {
                    Reader::AtTheEnd => follow = Some(END),
                    Reader::FurtherUp => {
                        self.unseen.insert(place.clone(), Unseen::Below);
                    }
                }
            }
        }
        (told, follow)
    }

    /// Goes to the first message that was not in view.
    pub(crate) fn show(&mut self) -> Option<Effect> {
        let (first, _) = std::mem::take(&mut self.unseen).pop_first()?;
        Some(show_field(first.row()))
    }

    pub(crate) fn reads(&mut self, reader: Reader) {
        self.reader = reader;
        match reader {
            Reader::AtTheEnd => self.unseen.retain(|_, place| *place == Unseen::Above),
            Reader::FurtherUp => {}
        }
    }
}
