//! What a person sees of the talk.

use std::num::NonZeroU8;

use chrono::{FixedOffset, TimeZone};
use components::field::{Heard, Kind, Typed};
use components::{Answered, Back, Field, Go, button, field, list};
use viewtree::Attr::{Class, Data};
use viewtree::kit::para;
use viewtree::optic::All;
use viewtree::{Node, view};

use crate::chat::{DRAFT, Model, Msg, Network};
use crate::talk::{By, Message, Place, Reached};

const AWAY: &str = "No connection. What you write is kept here and goes when it is back.";

/// How many lines the box grows to.
const LINES: NonZeroU8 = NonZeroU8::MIN.saturating_add(3);

pub fn page(model: &Model) -> Node<Msg> {
    let messages = list(
        &All::new(),
        &model.shown(),
        Answered::In,
        0,
        "talk",
        "Say the first word.",
        |place, message, _| said(place, message, model.zone),
        Place::row,
        |_, never: Msg| never,
    );
    let away = match model.network {
        Network::Here => None,
        Network::Away => Some(para("away", AWAY)),
    };
    let foot = view! { Div "pinned" {Data("foot") => "line"} [late(model.late.len()), away] };
    let body = view! { Div [messages, write(&model.draft), foot] };
    components::page("Talk", Back::Nowhere, body)
}

/// The messages that wait, and the press that shows them.
fn late(count: usize) -> Option<Node<Msg>> {
    let words = match count {
        0 => return None,
        1 => "A message arrived further up.".to_owned(),
        _ => format!("{count} messages arrived further up."),
    };
    Some(view! { Div "late" [para("said", words.as_str()), button("Show", Go::Act(Msg::Show))] })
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
