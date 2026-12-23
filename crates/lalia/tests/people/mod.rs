//! Ada and bo, who write to each other in the tests.

use chrono::{DateTime, TimeDelta, Utc};
use lalia::key::Key;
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
    Key::read(digit.repeat(64)).expect("64 digits")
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
