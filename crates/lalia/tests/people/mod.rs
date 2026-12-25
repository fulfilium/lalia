//! Ada and bo, who write to each other in the tests.

use chrono::{DateTime, TimeDelta, Utc};
use lalia::key::Key;
use lalia::letter::{Delivery, Letter};
use lalia::meeting::Shared;
use lalia::said::Words;
use lalia::talk::Talk;
use prodrome::genesis::Genesis;

pub fn shared() -> Shared {
    Shared::read("0".repeat(64)).expect("64 digits")
}

pub fn genesis() -> Genesis {
    shared().genesis().clone()
}

pub fn key(digit: &str) -> Key {
    Key::read(&digit.repeat(64)).expect("64 digits")
}

pub fn ada() -> Key {
    key("a")
}

pub fn bo() -> Key {
    key("b")
}

pub fn two() -> [Talk; 2] {
    [
        Talk::enter(&genesis(), ada(), bo().public().clone()),
        Talk::enter(&genesis(), bo(), ada().public().clone()),
    ]
}

pub fn at(second: i64) -> DateTime<Utc> {
    DateTime::UNIX_EPOCH + TimeDelta::seconds(second)
}

pub fn words(text: &str) -> Words {
    Words::try_from(text.to_owned()).expect("words")
}

/// What arrives when `texts` were sealed: the page hands over their reports, and then all of them.
pub fn arrived(texts: &[String]) -> [Delivery; 2] {
    let letters = serde_json::to_string(texts).expect("texts print");
    [
        format!(r#"{{"type":"Reports","letters":{letters}}}"#),
        format!(r#"{{"type":"Whole","letters":{letters},"unopened":0}}"#),
    ]
    .map(|frame| Delivery::read(&frame, "the last".to_owned()).expect("a delivery"))
}

pub fn delivered(letters: &[Letter]) -> [Delivery; 2] {
    arrived(&letters.iter().map(Letter::print).collect::<Vec<_>>())
}

/// A letter as it arrives.
pub fn carried(letter: Letter) -> Letter {
    let [_, mut whole] = delivered(&[letter]);
    whole.letters.remove(0)
}

/// What `talk` would tell now, with nothing sent.
pub fn told(talk: &Talk) -> Letter {
    talk.clone().tell().remove(0)
}
