//! What a person sees.

use std::collections::BTreeMap;
use std::num::NonZeroU8;

use chrono::{FixedOffset, TimeZone};
use components::field::{Heard, Kind, Said, Typed};
use components::{
    Answered, Back, Body, Disclosure, Field, Go, button, disclosure, field, label, list,
    page as frame,
};
use viewtree::Attr::{Class, Data};
use viewtree::kit::para;
use viewtree::node::{block, lazy};
use viewtree::optic::All;
use viewtree::{Node, view};

use crate::app::{Astray, Fold, Model, Msg, Network, Stage};
use crate::chat::{Chat, DRAFT};
use crate::meeting::Numbers;
use crate::talk::{By, Message, Place, Reached};

const AWAY: &str = "No connection. What you write is kept here and goes when it is back.";
const AWAY_FIRST: &str = "No connection. The talk opens when it is back.";
const UNOPENED: &str = "Something arrived that could not be opened, so it was left out. If you miss a message, ask for it.";
const WRONG: &str = "These are not the numbers of the phone that answered. Ask for them again. If they are still wrong, someone else has answered: stop, and invite again.";

const NOTHING_YET: &str = "Nothing has arrived from their phone yet. Leave this open.";

/// The fold that says what leaving means.
pub(crate) const LEAVE: &str = "leave";

/// How many lines the box grows to.
const LINES: NonZeroU8 = NonZeroU8::MIN.saturating_add(3);

type Page = Node<Msg>;

pub fn page(model: &Model) -> Page {
    let code = || view! { Div "code" [block(model.link().unwrap_or_default(), "")] };
    match &model.stage {
        Stage::Nobody(_) | Stage::Left => told(
            "Talk",
            "Write with one other person. What you write stays on your phone and theirs.",
            "Invite someone",
            Msg::Invite,
        ),
        Stage::Inviting { offers, typed, .. } => meeting(
            model,
            inviting(model.fold, code(), !offers.is_empty(), typed),
        ),
        Stage::Answered { .. } => answered(model.fold),
        Stage::Answering { seat, them, .. } => {
            let numbers = Numbers::of(seat.shared.genesis(), them, seat.key.public());
            meeting(model, answering(model.fold, code(), numbers))
        }
        Stage::Asked { seat, them, .. } => {
            let numbers = Numbers::of(seat.shared.genesis(), them, seat.key.public());
            meeting(model, asked(model.fold, numbers))
        }
        Stage::Late => told(
            "This invite was already used",
            "It works for one phone. Ask for a new one.",
            "Go on",
            Msg::Leave,
        ),
        Stage::Astray(why, _) => astray(*why),
        Stage::Talking(chat) => talking(model, chat),
    }
}

/// The page of a person who waits for an answer. `offered` says whether a phone has answered.
fn inviting(open: Option<Fold>, code: Page, offered: bool, typed: &str) -> Page {
    let (said, waits) = match Numbers::read(typed) {
        None => (Said::Quiet, None),
        Some(_) if offered => (Said::Refused(WRONG.to_owned()), None),
        Some(_) => (Said::Quiet, Some(label(NOTHING_YET))),
    };
    let kind = Kind::Line { most: None };
    let numbers = Field::new("numbers", "The numbers on their phone", kind, typed)
        .hint("Four times four, as they read them to you")
        .said(said);
    let kept = typed.to_owned();
    let heard = move |heard| match heard {
        Heard::Typed(Typed(typed)) => Msg::Numbers(typed),
        Heard::Enter | Heard::Escape => Msg::Numbers(kept.clone()),
    };
    let elsewhere = vec![
        label(
            "Send them this link. Then call them. Their phone shows numbers: type them here as they read them to you.",
        ),
        act("Copy the link", Msg::Copy),
        field(&numbers, heard),
        view! { Div "waits" [waits] },
    ];
    plain(
        "Invite someone",
        vec![
            label(
                "Ask them to point their phone’s camera at this. Then point yours at the code on their phone.",
            ),
            code,
            folded(open, Fold::Elsewhere, "They are somewhere else", elsewhere),
            stop(open, "Stop inviting", "The code and the link stop working."),
        ],
    )
}

/// The page that the link of an answer opens on the phone that sent the invite.
fn answered(open: Option<Fold>) -> Page {
    let no = vec![
        label("Then anyone could have sent it. Call them, and type the numbers on their phone."),
        act("Back to the invite", Msg::Decline),
    ];
    let body = view! { Div "parts" [
        label("Then it is them, and the talk can open."),
        folded(open, Fold::Elsewhere, "No, the link came in a message", no),
    ] };
    let body = Body::Acting(body, "Yes, open the talk".into(), Go::Act(Msg::Take));
    frame(
        "Did you just point your camera at their phone?",
        Back::Nowhere,
        body,
    )
}

/// The page of a person who opened an invite, until the one who sent it has taken them.
fn answering(open: Option<Fold>, code: Page, numbers: Numbers) -> Page {
    let elsewhere = vec![
        label(
            "Call them, and read these numbers to them. When they have typed them, the talk opens on their phone first.",
        ),
        para("numbers", numbers.to_string().as_str()),
        label("If their phone says that the numbers are wrong, stop. Someone is in between."),
    ];
    plain(
        "One more step",
        vec![
            label(
                "Now show this to the person who invited you. Their camera reads it, and the talk opens.",
            ),
            code,
            label(
                "Someone could have seen their code over a shoulder. This is how they know that it was you who answered.",
            ),
            folded(open, Fold::Elsewhere, "They are somewhere else", elsewhere),
            stop(open, "Stop", "This phone forgets the invite."),
        ],
    )
}

/// The page of a person who answered, when numbers were typed on the phone of whoever sent the invite. That can be someone
/// who changed the invite on its way, so the page asks for what only the other person's own voice can tell.
fn asked(open: Option<Fold>, numbers: Numbers) -> Page {
    let body = view! { Div "parts" [
        label("Read them these numbers on the phone, and ask."),
        para("numbers", numbers.to_string().as_str()),
        label("If you have not talked to them yet, call them now. Someone may have changed the invite on its way to you."),
        stop(open, "No, the numbers are wrong", "Then someone is in between. Stop here, and ask them for a new invite."),
    ] };
    let act = Go::Act(Msg::TheirsOpened);
    let body = Body::Acting(body, "Yes, it has opened".into(), act);
    frame("Has the talk opened on their phone?", Back::Nowhere, body)
}

fn stop(open: Option<Fold>, words: &str, then: &str) -> Page {
    folded(
        open,
        Fold::Leave,
        words,
        vec![label(then), act("Stop", Msg::Leave)],
    )
}

fn act(words: &str, msg: Msg) -> Page {
    button(words, Go::Act(msg))
}

/// A page with one sentence and one thing to do.
fn told(title: &str, words: &str, act: &str, msg: Msg) -> Page {
    frame(
        title,
        Back::Nowhere,
        Body::Acting(label(words), act.into(), Go::Act(msg)),
    )
}

fn plain(title: &str, parts: Vec<Page>) -> Page {
    frame(title, Back::Nowhere, view! { Div "parts" [parts] })
}

/// What a person seldom wants, behind the library's one quiet control.
fn folded(open: Option<Fold>, fold: Fold, words: &str, body: Vec<Page>) -> Page {
    let id = match fold {
        Fold::Elsewhere => "elsewhere",
        Fold::Leave => LEAVE,
    };
    Disclosure::new(words, disclosure::Fold::of_open(open == Some(fold)), id)
        .with_button([(Data("field"), id.to_owned())])
        .drawn("", Msg::Fold(fold), || body)
}

/// Where a link led that could not be followed.
fn astray(why: Astray) -> Page {
    let (title, words, on) = match why {
        Astray::Broken => (
            "This link is not whole",
            "A part of it is missing. Ask for it again, and copy all of it.",
            "Go on",
        ),
        Astray::Busy => (
            "There is room for one talk here",
            "To answer the new invite, leave this talk first. Then open the invite again.",
            "Back to the talk",
        ),
        Astray::NotMine => (
            "This code is for the phone that sent the invite",
            "Open it there, in the browser that shows the invite. Or call each other, and use the numbers.",
            "Go on",
        ),
    };
    told(title, words, on, Msg::GoOn)
}

fn talking(model: &Model, chat: &Chat) -> Page {
    let leave = vec![
        label(
            "Every message is removed from this phone, and you cannot come back to this talk. To write to them again, invite them again.",
        ),
        label("The other person keeps everything that has arrived."),
        act("Leave", Msg::Leave),
    ];
    let leave = folded(model.fold, Fold::Leave, "Leave this talk", leave);
    let messages = lazy(messages, (chat.talk.said().clone(), model.zone));
    let another = chat.talk.has_another().then(|| {
        line(
            "Another phone has opened this invite. It can read this talk.",
            "What now?",
            Msg::WhatNow,
        )
    });
    let unseen = match chat.unseen.len() {
        0 => None,
        1 => Some("1 new message is not in view.".to_owned()),
        many => Some(format!("{many} new messages are not in view.")),
    };
    let unseen = unseen.map(|words| line(&words, "Show", Msg::Show));
    let unopened = (chat.unopened > 0).then(|| line(UNOPENED, "All right", Msg::LeftOut));
    let foot = foot(vec![another, unseen, unopened, away(model.network, AWAY)]);
    let body = view! { Div [leave, messages, write(&chat.draft), foot] };
    frame("Talk", Back::Nowhere, body)
}

/// Drawn again only when a message or a mark is new, and not for each letter typed.
fn messages((shown, zone): &(BTreeMap<Place, Message>, FixedOffset)) -> Page {
    list(
        &All::new(),
        shown,
        Answered::In,
        0,
        "talk",
        "Say the first word.",
        |place, message, _| said(place, message, *zone),
        Place::row,
        |_, never: Msg| never,
    )
}

/// What stands over the end of the page.
fn foot(lines: Vec<Option<Page>>) -> Page {
    view! { Div "pinned" {Data("foot") => "line"} [lines] }
}

fn away(network: Network, words: &str) -> Option<Page> {
    match network {
        Network::Here => None,
        Network::Trying => Some(view! { Div "line" [para("said", "Trying…")] }),
        Network::Away => Some(line(words, "Try now", Msg::TryNow)),
    }
}

/// A page of the first meeting, which needs the network.
fn meeting(model: &Model, page: Page) -> Page {
    view! { Div [page, foot(vec![away(model.network, AWAY_FIRST)])] }
}

/// One line at the foot, with the one thing to do about it.
fn line(words: &str, act: &str, msg: Msg) -> Page {
    view! { Div "line" [para("said", words), button(act, Go::Act(msg))] }
}

/// The box to write in and the one way to send. The parts have no keys: a keyed part that is in view counts as a row
/// after the last message, and a new message between two rows in view would wait for a press.
fn write(draft: &str) -> Node<Msg> {
    let words = Field::new(DRAFT, "Message", Kind::Lines { most: LINES }, draft);
    let kept = draft.to_owned();
    let heard = move |heard| match heard {
        Heard::Typed(Typed(words)) => Msg::Typed(words),
        // A box of many lines hears neither key, and its type does not say so.
        Heard::Enter | Heard::Escape => Msg::Typed(kept.clone()),
    };
    view! { Div "write layout-row" {Data("foot") => "bar"} [
        field(&words, heard),
        button("Send", Go::Act(Msg::Send)),
    ] }
}

fn said(place: &Place, message: &Message, zone: FixedOffset) -> Node<Msg> {
    let at = zone.from_utc_datetime(&place.at).format("%a %-d %b, %H:%M");
    let (class, facts) = match message.by {
        By::Them => ("theirs", at.to_string()),
        By::Me(Reached::Here) => ("mine", format!("You · {at}")),
        By::Me(Reached::Them) => ("mine", format!("You · {at} · arrived")),
    };
    view! { Li {Class => class, Data("field") => place.row()} [
        para("words", message.words.as_str()),
        para("facts", facts.as_str()),
    ] }
}
