//! The chat as a world of the library's simulator: the relay, the people, and what each can do. The simulator says what
//! the network, a device, a page and time are.
//!
//! The relay is `relay/relay.mjs` with the sizes of `web/page/envelope.ts`: letters in mailboxes, named in an order that
//! sorts, the oldest dropped over 64 MiB or 14 days, and a stream that reads what stands after a name, and everything
//! after a name that it does not hold. What this relay leaves out:
//! - A letter is older than 14 days only when the next one comes, because the simulator gives a stream that opens no time.
//! - A reader that leaves 64 MiB unread is not closed.
//! - It answers no request that a page never sends: a wrong path or method.
//! - A name has no random part. A letter is not sealed: it has the size of the sealed one, and only what another key
//!   sealed does not open.
//!
//! What the pages and the people do otherwise here than in a browser, beside what the simulator leaves out:
//! - A page that is told to start again (`Effect::Leave`) stays.
//! - A person's pages draw the same secrets, so a seat that was lost comes back the same. Every invite
//!   holds one secret, so no page is told that there is room for one talk.
//! - A code can be read before a page shows it, and an act can be done on a page that has no control for it.
//! - Opening the tab of a code again reads the code again. A page that reloads has no link, as the person's own tab.

use std::collections::BTreeSet;

use lalia::app::{Lalia, Model, Msg, Sub};
use lalia::key::Key;
use lalia::meeting::{self, Link, Numbers};
use lalia::room::{Room, Stands};
use lalia::talk::{Read, name_of};
use prodrome::exchange::{self, SignedReport};
use prosopon::{Device, Never, Thing, Unsigned};
use prosopon_store::proof;
use serde_json::json;
use simulator::{
    Brought, Deed, Frame, Listening, Listens, Mail, Move, Parcel, Pushed, Reads, Request, Served,
    System, World,
};
use viewtree::{Answer, Moment, Program, Text};

use super::{genesis, key, run, secret, shared, shown};

/// A page: the tab of a person, or the tab that their camera or a message opened on a code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Who {
    Ada,
    Bo,
    /// A stranger.
    Cy,
    /// Another one.
    Dee,
    AdaScans(Code),
    BoScans(Code),
    CyScans(Code),
    DeeScans(Code),
}

/// What a code, or a link in a message, says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Code {
    AdasInvite,
    BosInvite,
    CysInvite,
    AdasAnswer,
    BosAnswer,
    CysAnswer,
}

use Code::{AdasAnswer, AdasInvite, BosAnswer, BosInvite, CysAnswer, CysInvite};
use Who::{Ada, AdaScans, Bo, BoScans, Cy, CyScans, Dee, DeeScans};

const CODES: [Code; 6] = [
    AdasInvite, BosInvite, CysInvite, AdasAnswer, BosAnswer, CysAnswer,
];

impl Who {
    pub const fn person(self) -> Who {
        match self {
            Ada | AdaScans(_) => Ada,
            Bo | BoScans(_) => Bo,
            Cy | CyScans(_) => Cy,
            Dee | DeeScans(_) => Dee,
        }
    }

    /// The digit that their browser's secrets are made of.
    fn digit(self) -> &'static str {
        match self {
            Ada | AdaScans(_) => "a",
            Bo | BoScans(_) => "b",
            Cy | CyScans(_) => "c",
            Dee | DeeScans(_) => "d",
        }
    }

    pub fn key(self) -> Key {
        key(self.digit())
    }

    fn scanned(self) -> Option<Code> {
        match self {
            Ada | Bo | Cy | Dee => None,
            AdaScans(code) | BoScans(code) | CyScans(code) | DeeScans(code) => Some(code),
        }
    }

    /// Every page that there can be.
    fn all() -> impl Iterator<Item = Who> {
        let tabs = [Ada, Bo, Cy, Dee].into_iter();
        let scans = CODES
            .into_iter()
            .flat_map(|code| [AdaScans(code), BoScans(code), CyScans(code), DeeScans(code)]);
        tabs.chain(scans)
    }
}

impl Code {
    pub fn link(self) -> Link {
        let invite = |who: Who| Link::Invite {
            shared: shared(),
            inviter: who.key().public().clone(),
        };
        let answer = |who: Who| Link::Answer {
            genesis: genesis(),
            answerer: who.key().public().clone(),
            shown: shown(who.digit()),
        };
        match self {
            AdasInvite => invite(Ada),
            BosInvite => invite(Bo),
            CysInvite => invite(Cy),
            AdasAnswer => answer(Ada),
            BosAnswer => answer(Bo),
            CysAnswer => answer(Cy),
        }
    }
}

/// What a person can do on a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Invites,
    /// They type the numbers that this person read to them.
    TypesTheNumbersOf(Who),
    /// "Yes, open the talk", after their camera read the answer.
    SaysYes,
    /// "Yes, it has opened": theirs did.
    SaysTheirsOpened,
    GoesOn,
    /// "All right": they know that something could not be opened.
    SaysAllRight,
    /// They write these words and press "Send" at this second of their clock.
    Writes(i64, &'static str),
    /// A message of this many letters "é", of which there is none in `Writes`.
    WritesAtLength(usize),
}

/// What happens at the relay by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Somebody who knows the mailbox that the inviter reads puts two letters in it: one that no key of the talk opens,
    /// one that opens and is no text, and one that opens and is no letter.
    JunkForTheInviter,
    /// The relay drops one of the letters that it holds, the one at this place when its places are counted round.
    Drops(usize),
    /// Who holds the invite posts a letter that the relay holds once more, with one of its prints cut out, or cut short.
    /// Both numbers are counted round.
    ArrivesTorn {
        letter: usize,
        print: usize,
        short: bool,
    },
}

type Letter = exchange::Letter<SignedReport>;

/// The relay's sizes, and the envelope's (`relay.mjs`, `envelope.ts`).
const SMALLEST: usize = 1 << 10;
const LARGEST: usize = 256 << 10;
const AROUND: usize = 32;
const ALL: usize = 64 << 20;
const KEPT: i64 = 14 * 24 * 60 * 60 * 1000;

/// What one letter is on the relay.
#[derive(Clone)]
pub struct Posted {
    mailbox: String,
    name: String,
    at: i64,
    bytes: usize,
    /// What it says, when a key of the talk opens it.
    pub sealed: Option<Thing>,
}

/// The relay, in one value.
#[derive(Clone, Default)]
pub struct Relay {
    /// What it holds, the oldest first.
    pub letters: Vec<Posted>,
    /// The instant in the last name.
    named: i64,
    /// How many letters it ever took.
    pub posted: usize,
}

/// The size of a sealed letter of `text` bytes, or nothing when no size holds it.
fn sealed(text: usize) -> Option<usize> {
    let mut size = SMALLEST;
    while size < text + AROUND {
        size *= 2;
    }
    (size <= LARGEST).then_some(size)
}

/// Where the letters of `writer` go.
fn mailbox(shared: &str, writer: &str) -> String {
    format!("{shared}/{writer}")
}

impl Relay {
    /// Takes a letter of `bytes` for `mailbox`, and answers the frame that its readers get.
    fn append(&mut self, now: i64, mailbox: &str, bytes: usize, thing: Option<Thing>) -> Frame {
        self.named = now.max(self.named + 1);
        let name = format!("{:020}", self.named);
        self.letters.push(Posted {
            mailbox: mailbox.to_owned(),
            name: name.clone(),
            at: now,
            bytes,
            sealed: thing.clone(),
        });
        self.posted += 1;
        let mut held: usize = self.letters.iter().map(|letter| letter.bytes).sum();
        while let Some(oldest) = self.letters.first()
            && (held > ALL || oldest.at < now - KEPT)
        {
            held -= self.letters.remove(0).bytes;
        }
        frame(name, &[thing])
    }

    /// What the relay, and the envelope before it, do with a letter of `words` for `to`.
    fn take(&mut self, now: i64, to: &str, words: &str) -> Served<Who, String> {
        let thing: Thing = prodrome_json::from_str(words).expect("a thing");
        // The envelope refuses what fits in no size, before the relay sees it.
        let Some(bytes) = sealed(thing.bytes().len()) else {
            let words = "too large".to_owned();
            return Served {
                answer: Answer::Refused { status: 413, words },
                pushed: Vec::new(),
            };
        };
        let frame = self.append(now, to, bytes, Some(thing));
        let body = Text::printed(&());
        Served {
            answer: Answer::Done { body },
            pushed: Self::pushed(to, &frame).collect(),
        }
    }

    fn tears(
        &mut self,
        now: i64,
        letter: usize,
        print: usize,
        short: bool,
    ) -> Vec<Pushed<Who, String>> {
        let Some(held) = self.letters.iter().cycle().nth(letter) else {
            return Vec::new();
        };
        let (to, bytes) = (held.mailbox.clone(), held.bytes);
        let text = held.sealed.as_ref().and_then(|thing| thing.text().ok());
        let Some(Ok(mut torn)) = text.map(Letter::parse) else {
            return Vec::new();
        };
        if !torn.prints.is_empty() {
            let print = print % torn.prints.len();
            let whole = torn.prints.swap_remove(print);
            if short {
                torn.prints.push(whole[..whole.len() / 2].to_owned());
            }
        }
        let frame = self.append(now, &to, bytes, Some(torn.print().into()));
        Self::pushed(&to, &frame).collect()
    }

    fn pushed(mailbox: &str, frame: &Frame) -> impl Iterator<Item = Pushed<Who, String>> {
        Who::all().map(move |to| Pushed {
            to,
            from: mailbox.to_owned(),
            frame: frame.clone(),
        })
    }
}

fn frame(id: String, letters: &[Option<Thing>]) -> Frame {
    let words = serde_json::to_string(letters).expect("things print");
    Frame { id, words }
}

/// The chat's `Sub`, which this test cannot give [`Listening`] itself.
pub struct Hears(Sub);

impl From<Sub> for Hears {
    fn from(sub: Sub) -> Self {
        Self(sub)
    }
}

impl Listening for Hears {
    type Local = Never;
    type Key = Never;
    type From = String;
    type Way = meeting::Mail;

    fn source(self) -> Listens<Never, Never, String, meeting::Mail> {
        match self.0 {
            Sub::Own(prosopon::Sub::Device) => Listens::Sub(prosopon::Sub::Device),
            Sub::Own(other) => panic!("the page listens to {other:?}"),
            Sub::Talk { mail, source } => Listens::Store { source, way: mail },
        }
    }
}

impl World for Relay {
    type Page = Lalia;
    type Hears = Hears;
    type Who = Who;
    type Act = Action;
    type Event = Event;

    /// Each of a person's pages draws the same secrets here, so that a code says what their pages hold. A browser draws them
    /// anew at each load until a seat is kept.
    fn flags(&self, who: Who, held: &Device, _: i64, nth: usize) -> String {
        let link = who.scanned().map(|code| code.link().to_string());
        let fresh = json!({ "shared": shared(), "shown": shown(who.digit()).to_string() });
        let link = link.unwrap_or_default();
        let run = run(nth);
        let key = who.key().public().as_str().to_owned();
        json!({ "address": "", "link": link, "key": key, "fresh": fresh, "device": held, "run": run })
            .to_string()
    }

    fn acts(&self, who: Who, act: &Action) -> Vec<Deed<Msg, Never>> {
        let writes =
            |words: String, second: i64| vec![Msg::Typed(words), Msg::Send(Moment(second * 1000))];
        let msgs = match *act {
            Action::Invites => vec![Msg::Invite],
            Action::TypesTheNumbersOf(them) => {
                let numbers = Numbers::of(&genesis(), who.key().public(), them.key().public());
                vec![Msg::Typed(numbers.to_string())]
            }
            Action::SaysYes => vec![Msg::Take],
            Action::SaysTheirsOpened => vec![Msg::TheirsOpened],
            Action::GoesOn => vec![Msg::GoOn],
            Action::SaysAllRight => vec![Msg::LeftOut],
            Action::Writes(second, words) => writes(words.to_owned(), second),
            Action::WritesAtLength(letters) => writes("é".repeat(letters), 0),
        };
        msgs.into_iter().map(Deed::Tells).collect()
    }

    fn device(&self, who: Who) -> Who {
        who.person()
    }

    fn mail(&self, _: Who, _: &str, way: &meeting::Mail) -> Mail<String> {
        #[derive(serde::Deserialize)]
        struct Way {
            writer: String,
            shared: String,
            after: Option<String>,
        }
        // As the page reads it (`mail.ts`).
        let printed = serde_json::to_value(way).expect("a way prints");
        let Way {
            writer,
            shared,
            after,
        } = serde_json::from_value(printed).expect("a way reads");
        let other = match writer.as_str() {
            "Inviter" => "Answerer",
            "Answerer" => "Inviter",
            writer => panic!("no writer is {writer}"),
        };
        Mail {
            to: mailbox(&shared, &writer),
            from: mailbox(&shared, other),
            after: after.unwrap_or_default(),
        }
    }

    /// Each thing of a letter of the page is a letter of the relay (`mail.ts`).
    fn letters(&self, letter: &[Thing]) -> Vec<String> {
        let print = |thing: &Thing| serde_json::to_string(thing).expect("a thing prints");
        letter.iter().map(print).collect()
    }

    fn signs(&self, who: Who, unsigned: &Unsigned) -> Thing {
        proof::signed(unsigned, &secret(who.digit())).expect("a shelf made it")
    }

    fn serve(
        &mut self,
        _: Who,
        now: i64,
        request: Request<Never, Never, String>,
    ) -> Served<Who, String> {
        match request {
            Request::Letter { to, words } => self.take(now, &to, &words),
            Request::Post { body: never, .. } | Request::Own(never) => match never {},
        }
    }

    fn happens(&mut self, now: i64, event: Event) -> Vec<Pushed<Who, String>> {
        match event {
            Event::JunkForTheInviter => {
                let to = mailbox(&shared().to_string(), "Answerer");
                let junk = [None, Some(vec![0xff].into()), Some("{}".to_owned().into())];
                junk.into_iter()
                    .map(|thing| self.append(now, &to, SMALLEST, thing))
                    .collect::<Vec<_>>()
                    .iter()
                    .flat_map(|frame| Self::pushed(&to, frame))
                    .collect()
            }
            Event::Drops(place) => {
                if !self.letters.is_empty() {
                    self.letters.remove(place % self.letters.len());
                }
                Vec::new()
            }
            Event::ArrivesTorn {
                letter,
                print,
                short,
            } => self.tears(now, letter, print, short),
        }
    }

    fn missed(&self, _: Who, from: &String, after: &str) -> Vec<Frame> {
        let all: Vec<&Posted> = self
            .letters
            .iter()
            .filter(|letter| letter.mailbox == *from)
            .collect();
        let read = all.iter().position(|letter| letter.name == after);
        let news = &all[read.map_or(0, |read| read + 1)..];
        let Some(last) = news.last() else {
            return Vec::new();
        };
        let letters: Vec<_> = news.iter().map(|letter| letter.sealed.clone()).collect();
        vec![frame(last.name.clone(), &letters)]
    }

    /// The delivery says which talk it was for: the one with `holder`, whose root names them.
    fn brings(&self, _: Who, holder: &str, frame: &Frame) -> Brought {
        let letters: Vec<Option<Thing>> =
            prodrome_json::from_str(&frame.words).expect("what `frame` prints");
        let unopened = letters.iter().filter(|letter| letter.is_none()).count();
        let talk = format!("{}.{holder}", name_of(&genesis()).to_hex());
        Brought {
            things: letters.into_iter().flatten().collect(),
            context: Some(json!({ "talk": talk, "read": frame.id, "unopened": unopened })),
        }
    }
}

/// A message, as a page reads it. Messages stand in this order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Said {
    at: i64,
    name: String,
    root: String,
    words: String,
}

/// The talk of a page that has one open.
fn talk(model: &Model) -> Option<(&Room, &Read)> {
    let room = model.stage.room()?;
    match room.stands() {
        Stands::Talking(read) => Some((room, read)),
        Stands::Inviting { .. }
        | Stands::Answering(..)
        | Stands::Asked(_)
        | Stands::Late
        | Stands::Broke(_) => None,
    }
}

impl Reads for Relay {
    type Fact = Said;
    /// The messages, each with whether this person wrote it.
    type Reading = Vec<(bool, String)>;

    fn facts(&self, model: &Model) -> BTreeSet<Said> {
        let said = talk(model).into_iter().flat_map(|(_, read)| &read.said);
        let said = said.map(|(place, words)| Said {
            at: place.at.and_utc().timestamp_micros(),
            name: place.name.to_hex(),
            root: place.root.as_str().to_owned(),
            words: words.as_str().to_owned(),
        });
        said.collect()
    }

    fn reads(&self, model: &Model) -> Vec<(bool, String)> {
        let Some((room, read)) = talk(model) else {
            return Vec::new();
        };
        let me = room.seat.key.public();
        read.said
            .iter()
            .map(|(place, words)| (place.root == *me, words.as_str().to_owned()))
            .collect()
    }

    fn meaning(&self, who: Who, facts: &BTreeSet<Said>, _: &[Thing]) -> Vec<(bool, String)> {
        let me = who.key().public().as_str().to_owned();
        facts
            .iter()
            .map(|said| (said.root == me, said.words.clone()))
            .collect()
    }
}

/// The names that a printed schedule is written with.
#[allow(unused_imports, reason = "each test uses a part")]
pub mod names {
    pub use super::{Action::*, Code::*, Event::*, Who::*};
    pub use simulator::prelude::*;
}

pub type Schedule = Vec<Move<Who, Action, Event>>;

/// Whether `who`'s page is open.
pub fn open(system: &System<Relay>, who: Who) -> bool {
    system.pages().any(|(of, _)| of == who)
}

/// Whether the talk is open on `who`'s page.
pub fn talks(system: &System<Relay>, who: Who) -> bool {
    super::talking(&system.model(who).stage)
}

/// The messages of `who`'s page that have not arrived.
pub fn going(system: &System<Relay>, who: Who) -> BTreeSet<String> {
    let going = Lalia::sealed(system.model(who)).unanswered;
    going.into_iter().map(|key| key.0).collect()
}

/// Everything that is on its way to or from these pages arrives, `rounds` times over, as moves of a schedule.
pub fn arrives(whos: &[Who], rounds: usize) -> Schedule {
    let round = |_| {
        whos.iter().flat_map(|&who| {
            [
                Move::Arrive(Parcel::Request(who, 0)),
                Move::Arrive(Parcel::Answer(who, 0)),
                Move::Arrive(Parcel::Frame(who)),
                Move::Arrive(Parcel::Keep(who)),
            ]
        })
    };
    (0..rounds).flat_map(round).collect()
}

/// What ada and bo do to meet, each step a thing that one of them does: by the camera, or by the numbers that she types.
pub fn meets(by_sight: bool) -> [Schedule; 4] {
    let (bo, answered) = (BoScans(AdasInvite), AdaScans(BosAnswer));
    let [takes, then] = if by_sight {
        [
            vec![Move::Open(answered)],
            vec![Move::Act(answered, Action::SaysYes)],
        ]
    } else {
        [
            vec![Move::Act(Ada, Action::TypesTheNumbersOf(Bo))],
            vec![Move::Act(bo, Action::SaysTheirsOpened)],
        ]
    };
    [
        vec![Move::Open(Ada), Move::Act(Ada, Action::Invites)],
        vec![Move::Open(bo)],
        takes,
        then,
    ]
}

/// The two have met by the camera, and their own tabs alone are open.
pub fn met() -> Schedule {
    let tabs = [Ada, Bo, AdaScans(BosAnswer), BoScans(AdasInvite)];
    let mut schedule: Schedule = meets(true)
        .into_iter()
        .flat_map(|step| step.into_iter().chain(arrives(&tabs, 4)))
        .collect();
    schedule.extend([
        Move::Close(AdaScans(BosAnswer)),
        Move::Close(BoScans(AdasInvite)),
        Move::Open(Ada),
        Move::Open(Bo),
    ]);
    schedule.extend(arrives(&[Ada, Bo], 4));
    schedule
}
