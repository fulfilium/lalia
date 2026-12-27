//! Ada and bo, their phones, and what goes between the phones and to the device.

#![allow(dead_code, reason = "each test uses a part")]

use std::cell::Cell;

use lalia::app::{Lalia, Msg, Stage, Sub};
use lalia::device::Held;
use lalia::flags::{Device, Flags};
use lalia::key::Key;
use lalia::meeting::{Link, Seat, Shared, Whom};
use lalia::room::{Room, Stands};
use lalia::said::Words;
use prodrome::genesis::Genesis;
use prosopon::{Effect, Line, Thing};
use prosopon_store::run::Run;
use prosopon_store::signed::person;
use viewtree::live::{self, Heard, Refusal, Source, Syncing, Telling};
use viewtree::program::Hearing;
use viewtree::state::Holder;
use viewtree::{Covered, Moment, Program, Runtime};

pub mod world;

pub type Phone = Runtime<Lalia>;
pub type Effects = Vec<<Lalia as Program>::Effect>;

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

/// The name of the `nth` load of a page: each load has its own, as in a browser.
pub fn run(nth: usize) -> Run {
    format!("{nth:064x}").parse().expect("64 digits")
}

pub fn started(device: Device, link: Option<&str>) -> (Phone, Effects) {
    // Counted for each test by itself, so that a test draws the same names each time.
    thread_local!(static LOADS: Cell<usize> = const { Cell::new(0) });
    let link = link.map(Link::read);
    let address = String::new();
    let (mut phone, first) = Runtime::start(Flags {
        address,
        link,
        device,
        run: run(LOADS.replace(LOADS.get() + 1)),
    });
    see_all(&mut phone);
    (phone, first.effects)
}

/// Every element painted is in view.
pub fn see_all(phone: &mut Phone) {
    phone.look(None, &(1..1000).collect::<Vec<_>>());
}

pub fn seated(key: Key, whom: Whom, things: Vec<Thing>) -> Device {
    Device::Talk(Box::new(Seat::new(key, shared(), whom)), things)
}

/// Ada and bo, who have met.
pub fn two() -> [Phone; 2] {
    [(ada(), bo()), (bo(), ada())].map(|(me, them)| {
        let whom = Whom::TakenBy(them.public().clone());
        started(seated(me, whom, Vec::new()), None).0
    })
}

pub fn room(phone: &Phone) -> &Room {
    phone.model().stage.room().expect("a seat")
}

pub fn is_talking(phone: &Phone) -> bool {
    talking(&phone.model().stage)
}

pub fn talking(stage: &Stage) -> bool {
    matches!(stage, Stage::Seated(room) if matches!(room.stands(), Stands::Talking(_)))
}

/// The messages in `stage`.
pub fn said(stage: &Stage) -> Vec<String> {
    let Some(Stands::Talking(read)) = stage.room().map(Room::stands) else {
        panic!("no talk is open");
    };
    let said = read.said.values();
    said.map(|words| words.as_str().to_owned()).collect()
}

pub fn words(text: &str) -> Words {
    Words::try_from(text.to_owned()).expect("words")
}

/// The person writes `text`, and presses "Send" at `second`.
pub fn writes(phone: &mut Phone, text: &str, second: i64) -> Effects {
    phone.own(Msg::Typed(text.to_owned()));
    phone.own(Msg::Send(Moment(second * 1000))).effects
}

fn told(phone: &Phone, to: &Holder) -> Vec<Thing> {
    let subs = Lalia::subscriptions(phone.model());
    let letters = subs.iter().filter_map(|(_, sub)| match sub {
        Sub::Talk {
            source: Source::Store(Telling { holder, syncing }),
            ..
        } if holder == to => match syncing {
            Syncing::Send { letter, .. } => Some(letter.iter().map(|root| root.thing.clone())),
            Syncing::Listen { .. } | Syncing::Wait => None,
        },
        Sub::Talk { .. } | Sub::Own(_) => None,
    });
    letters.flatten().collect()
}

pub fn relay(phone: &Phone) -> Holder {
    person(room(phone).seat.reader())
}

/// The line to `holder` says `heard`.
pub fn says(phone: &mut Phone, holder: Holder, heard: Heard<Line, Refusal>) -> Effects {
    let spoken = live::Slot::Store(holder).hears(heard);
    let msg = Msg::Talk(spoken.expect("a reason of this holder"));
    let heard = phone.hear(msg, Hearing::Reading, &Covered::default());
    heard.0.effects
}

pub fn line(phone: &mut Phone, holder: Holder, line: Line) -> Effects {
    says(phone, holder, Heard::Took(line))
}

/// The line to the relay opens.
pub fn opens(phone: &mut Phone) {
    let things = Vec::new();
    line(phone, relay(phone), Line::Opened { things });
}

/// What the phone leaves on the relay.
pub fn posts(phone: &mut Phone) -> Vec<Thing> {
    let to = relay(phone);
    let things = told(phone, &to);
    let took = things.clone();
    line(phone, to, Line::Took { things: took });
    things
}

pub fn hears(phone: &mut Phone, things: Vec<Thing>) -> Effects {
    line(phone, relay(phone), Line::Heard { things })
}

/// Both lines open, and what each phone posts the other hears, until neither has more to say. The answer is all the
/// letters.
pub fn meet(one: &mut Phone, other: &mut Phone) -> Vec<Thing> {
    opens(one);
    opens(other);
    let mut letters = Vec::new();
    for _ in 0..20 {
        let ones = posts(one);
        hears(other, ones.clone());
        let others = posts(other);
        hears(one, others.clone());
        if ones.is_empty() && others.is_empty() {
            return letters;
        }
        letters.extend(ones.into_iter().chain(others));
    }
    panic!("the exchange did not end");
}

/// The device does `effects`.
pub fn does(device: &mut Vec<Thing>, effects: &Effects) {
    for effect in effects {
        if let Effect::Keep { roots, instead, .. } = effect {
            device.retain(|thing| !instead.contains(&thing.name()));
            device.extend(roots.iter().map(|root| root.thing.clone()));
        }
    }
}

/// The device does `effects` and says so, and then keeps what the talk asks it to.
pub fn keeps(phone: &mut Phone, device: &mut Vec<Thing>, effects: &Effects) {
    does(device, effects);
    let then = phone.own(Msg::Added(Held::read(device))).effects;
    does(device, &then);
    let things = asks(phone);
    device.extend(things.clone());
    let then = line(phone, Holder::Device, Line::Took { things });
    does(device, &then);
}

/// What the talk asks the device to keep.
pub fn asks(phone: &Phone) -> Vec<Thing> {
    told(phone, &Holder::Device)
}
