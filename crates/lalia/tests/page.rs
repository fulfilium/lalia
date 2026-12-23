//! What the page does with what it is told, and what waits so that nothing moves while it is read.

use chrono::{FixedOffset, Offset, Utc};
use lalia::chat::{Ask, Chat, Msg, Network, Reader};
use lalia::flags::Flags;
use lalia::talk::Talk;
use prosopon::Effect;
use viewtree::program::Hearing;
use viewtree::{Covered, Program, Runtime, Scroll};

mod people;
use people::{at, two, words};

fn zone() -> FixedOffset {
    Utc.fix()
}

/// Ada's page, whose reader sees all of it, and bo.
fn pages() -> (Runtime<Chat>, Talk) {
    let [ada, bo] = two();
    let (mut page, _) = Runtime::start(Flags {
        talk: ada,
        zone: zone(),
    });
    see_all(&mut page);
    (page, bo)
}

/// Every element painted is in view.
fn see_all(page: &mut Runtime<Chat>) {
    page.look(&(1..1000).collect::<Vec<_>>());
}

type Effects = Vec<<Chat as Program>::Effect>;

/// A letter arrives, as the host hands it over.
fn arrives(page: &mut Runtime<Chat>, from: &Talk) -> Effects {
    page.hear(
        Msg::Heard(from.tell()),
        Hearing::Reading,
        &Covered::default(),
    )
    .0
    .effects
}

fn said(page: &Runtime<Chat>) -> Vec<String> {
    page.model()
        .talk
        .said()
        .values()
        .map(|m| m.words.as_str().to_owned())
        .collect()
}

/// Both hold what the other wrote.
fn meet(page: &mut Runtime<Chat>, bo: &mut Talk) {
    for _ in 0..2 {
        bo.hear(page.model().talk.tell());
        arrives(page, bo);
        page.apply();
    }
    see_all(page);
}

fn goes_to_the_end(effects: &Effects) -> bool {
    effects.contains(&Effect::Scroll { to: Scroll::End })
}

#[test]
fn a_new_message_stands_after_the_last_and_does_not_wait() {
    let (mut page, mut bo) = pages();
    bo.say(words("one"), at(1)).expect("said");
    meet(&mut page, &mut bo);
    bo.say(words("two"), at(2)).expect("said");
    let effects = arrives(&mut page, &bo);
    assert_eq!((said(&page).len(), page.waiting()), (2, 0));
    assert!(goes_to_the_end(&effects));
}

#[test]
fn a_reader_further_up_is_not_moved() {
    let (mut page, mut bo) = pages();
    page.own(Msg::Reader(Reader::FurtherUp));
    bo.say(words("one"), at(1)).expect("said");
    assert!(!goes_to_the_end(&arrives(&mut page, &bo)));
}

/// Ada's page shows her messages of seconds 1 and 9, and bo writes one of second 5 before he hears of the later one.
fn crossed() -> (Runtime<Chat>, Talk) {
    let (mut page, mut bo) = pages();
    page.own(Msg::Sent(words("first"), at(1)));
    meet(&mut page, &mut bo);
    page.own(Msg::Sent(words("last"), at(9)));
    see_all(&mut page);
    bo.say(words("late"), at(5)).expect("said");
    (page, bo)
}

fn shown(page: &Runtime<Chat>) -> Vec<String> {
    let late = &page.model().late;
    let said = page
        .model()
        .talk
        .said()
        .iter()
        .filter(|(place, _)| !late.contains(place));
    said.map(|(_, m)| m.words.as_str().to_owned()).collect()
}

#[test]
fn a_late_message_waits_for_a_press_and_the_exchange_does_not() {
    let (mut page, mut bo) = crossed();
    let effects = arrives(&mut page, &bo);
    assert!(matches!(effects[..], [Effect::Post { .. }]), "{effects:?}");
    assert_eq!(
        (shown(&page), page.waiting()),
        (vec!["first".to_owned(), "last".to_owned()], 0)
    );
    // A letter that comes after it stands at the end at once, and the late one still waits.
    bo.hear(page.model().talk.tell());
    bo.say(words("next"), at(20)).expect("said");
    see_all(&mut page);
    arrives(&mut page, &bo);
    assert_eq!(
        (shown(&page), page.waiting()),
        (vec!["first".into(), "last".into(), "next".into()], 0)
    );
    let (frame, _) = page.own(Msg::Show);
    assert!(matches!(
        frame.effects[..],
        [Effect::Scroll {
            to: Scroll::Into { .. }
        }]
    ));
    assert_eq!(shown(&page), ["first", "late", "last", "next"]);
}

#[test]
fn writing_shows_what_waits() {
    let (mut page, bo) = crossed();
    arrives(&mut page, &bo);
    page.own(Msg::Sent(words("mine"), at(30)));
    assert_eq!(shown(&page), ["first", "late", "last", "mine"]);
}

#[test]
fn a_mark_does_not_wait() {
    let (mut page, mut bo) = pages();
    page.own(Msg::Sent(words("good night"), at(1)));
    see_all(&mut page);
    assert_eq!(Chat::unanswered(page.model()).len(), 1);
    bo.hear(page.model().talk.tell());
    arrives(&mut page, &bo);
    assert_eq!(
        (Chat::unanswered(page.model()).len(), page.waiting()),
        (0, 0)
    );
}

#[test]
fn a_press_empties_the_box_and_leaves_the_caret_in_it() {
    let (mut page, _) = pages();
    let press = |page: &mut Runtime<Chat>, draft: &str| {
        page.own(Msg::Typed(draft.to_owned()));
        page.own(Msg::Send).0.effects
    };
    let focus: <Chat as Program>::Effect = Effect::Focus {
        field: "draft".to_owned(),
    };
    let ask = Ask::Time(words("hello"));
    assert_eq!(
        press(&mut page, " hello\n"),
        [Effect::Timer { ask, after: 0 }, focus.clone()]
    );
    assert_eq!(page.model().draft, "");
    assert_eq!(press(&mut page, " \n"), [focus]);
}

#[test]
fn words_that_no_time_can_be_given_go_back_to_the_box() {
    let (mut page, _) = pages();
    page.own(Msg::Sent(words("one"), chrono::DateTime::<Utc>::MAX_UTC));
    page.own(Msg::Unsent(words("two")));
    assert_eq!((said(&page).len(), page.model().draft.as_str()), (0, "two"));
}

#[test]
fn the_page_tells_what_it_holds_when_the_network_is_back() {
    let (mut page, _) = pages();
    assert!(page.own(Msg::Network(Network::Away)).0.effects.is_empty());
    assert!(matches!(
        page.own(Msg::Network(Network::Here)).0.effects[..],
        [Effect::Post { .. }]
    ));
}
