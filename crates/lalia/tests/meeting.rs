//! How two people meet, and who can take whose place.

use lalia::app::{Astray, Lalia, Msg, Stage};
use lalia::device::{Fact, Held};
use lalia::flags::{Device, Flags, Fresh};
use lalia::key::Key;
use lalia::letter::{Delivery, Letter};
use lalia::meeting::{How, Kept, Link, Numbers, Seat, Shared, Whom};
use lalia::said::Words;
use lalia::talk::{Taken, Talk, name_of};
use proptest::prelude::*;
use prosopon::{Effect, Root, Thing};
use viewtree::Runtime;
use viewtree::program::Hearing;

mod people;
use people::{ada, arrived, at, bo, carried, delivered, genesis, key, shared, told, words};

type Phone = Runtime<Lalia>;

fn phone(device: Device, link: Option<&str>) -> Phone {
    Runtime::start(Flags {
        address: String::new(),
        link: link.map(Link::read),
        device,
    })
    .0
}

fn empty(key: Key) -> Device {
    let shared = shared();
    Device::Empty(Fresh { key, shared })
}

fn seated(whom: Whom) -> Device {
    let (key, shared) = (ada(), shared());
    let after = None;
    let seat = Seat {
        key,
        shared,
        whom,
        after,
    };
    Device::Talk(Box::new(seat), Vec::new())
}

fn things<'a>(roots: impl IntoIterator<Item = &'a Root>) -> Vec<Thing> {
    roots.into_iter().map(|root| root.thing.clone()).collect()
}

/// What a device that does `effects` holds then.
fn holds(device: &mut Vec<Thing>, effects: &[<Lalia as viewtree::Program>::Effect]) {
    for effect in effects {
        if let Effect::Keep { roots, instead, .. } = effect {
            device.retain(|thing| !instead.contains(&thing.name()));
            for thing in things(roots) {
                if !device.contains(&thing) {
                    device.push(thing);
                }
            }
        }
    }
}

/// A new state of a seat replaces the old one, also when the device has not yet said that it has the old one.
#[test]
fn the_device_holds_one_state_of_a_seat() {
    for heard in [true, false] {
        let mut device = Vec::new();
        let mut ada = phone(empty(ada()), None);
        holds(&mut device, &ada.own(Msg::Invite).effects);
        if heard {
            ada.own(Msg::Added(Held::read(&device)));
        }
        let mut bo = phone(empty(bo()), Some(&shows(&ada)));
        ada.own(Msg::Numbers(numbers_of(&people::bo())));
        let offer = Msg::Heard(delivered(&[tells(&mut bo)]));
        let read = viewtree::Covered::default();
        let taken = ada.hear(offer, Hearing::Reading, &read).0.effects;
        holds(&mut device, &taken);
        assert!(is_talking(&ada));
        let seats = device
            .iter()
            .filter(|thing| Held::read(std::slice::from_ref(thing)).seat.is_some());
        assert_eq!(seats.count(), 1);
    }
}

/// The part after `#` of the link that a phone shows.
fn shows(phone: &Phone) -> String {
    let link = phone.model().link().expect("a code");
    link.trim_start_matches('#').to_owned()
}

/// What a phone tells the other when the two can reach each other.
fn tells(phone: &mut Phone) -> Letter {
    let told = phone.own(Msg::Opened).effects;
    letters(told).pop().expect("a letter")
}

fn letters(effects: Vec<<Lalia as viewtree::Program>::Effect>) -> Vec<Letter> {
    let bodies = effects.into_iter().filter_map(|effect| {
        let Effect::Post { body, .. } = effect else {
            return None;
        };
        Some(body.letter)
    });
    arrived(&bodies.collect::<Vec<_>>()).letters
}

fn hears(phone: &mut Phone, letter: Letter) -> Vec<Letter> {
    let covered = viewtree::Covered::default();
    let heard = Msg::Heard(delivered(&[letter]));
    let effects = phone.hear(heard, Hearing::Reading, &covered).0.effects;
    phone.apply();
    letters(effects)
}

fn is_talking(phone: &Phone) -> bool {
    matches!(phone.model().stage, Stage::Talking(_))
}

/// Ada invites, and bo opens her link.
fn invited() -> (Phone, Phone) {
    let mut ada = phone(empty(ada()), None);
    ada.own(Msg::Invite);
    let bo = phone(empty(bo()), Some(&shows(&ada)));
    (ada, bo)
}

/// Every letter that follows from `letter` is heard.
fn exchange(to: &mut Phone, from: &mut Phone, letter: Letter) {
    for answer in hears(to, letter) {
        exchange(from, to, answer);
    }
}

fn numbers_of(answerer: &Key) -> String {
    Numbers::of(&genesis(), ada().public(), answerer.public()).to_string()
}

#[test]
fn the_camera_reads_the_answer_and_both_are_in_the_talk() {
    let (mut ada, mut bo) = invited();
    let mut ada = {
        let answer = shows(&bo);
        let _ = tells(&mut ada);
        phone(seated(Whom::Awaited), Some(&answer))
    };
    assert!(
        matches!(ada.model().stage, Stage::Answered { .. }),
        "it waits for a yes"
    );
    let told = letters(ada.own(Msg::Take).effects).pop().expect("a letter");
    exchange(&mut bo, &mut ada, told);
    assert!(is_talking(&ada) && is_talking(&bo));
}

#[test]
fn the_numbers_open_the_talk_when_they_are_those_of_the_phone_that_answered() {
    let (mut ada, mut bo) = invited();
    // A stranger who saw the invite answers it too, and first.
    let mut stranger = phone(empty(key("c")), Some(&shows(&ada)));
    let offer = tells(&mut stranger);
    hears(&mut ada, offer);
    ada.own(Msg::Numbers(numbers_of(&people::bo())));
    assert!(!is_talking(&ada), "bo has not answered yet");
    let typed = tells(&mut bo);
    let told = hears(&mut ada, typed)
        .pop()
        .expect("ada tells the one she took");
    assert!(is_talking(&ada));
    exchange(&mut bo, &mut ada, told);
    assert!(!is_talking(&bo), "the page asks him first");
    bo.own(Msg::TheirsOpened);
    assert!(is_talking(&bo));
}

#[test]
fn an_offer_alone_takes_nobody() {
    let (mut ada, mut bo) = invited();
    let offer = tells(&mut bo);
    assert!(hears(&mut ada, offer).is_empty());
    let waiting = tells(&mut ada);
    hears(&mut bo, waiting);
    assert!(!is_talking(&ada) && !is_talking(&bo));
}

#[test]
fn a_second_phone_finds_the_invite_used_and_the_first_two_are_told() {
    let (mut ada, mut bo) = invited();
    let invite = shows(&ada);
    ada.own(Msg::Numbers(numbers_of(&people::bo())));
    let offer = tells(&mut bo);
    let told = hears(&mut ada, offer).pop().expect("a letter");
    exchange(&mut bo, &mut ada, told);
    let mut third = phone(empty(key("c")), Some(&invite));
    let offer = tells(&mut third);
    exchange(&mut ada, &mut third, offer);
    assert!(matches!(third.model().stage, Stage::Late { .. }));
    let Stage::Talking(chat) = &ada.model().stage else {
        panic!("ada is in the talk")
    };
    assert!(chat.talk.has_another());
}

/// What brought the word that another was taken is not read again, so the device has to have the word.
#[test]
fn an_invite_that_was_used_is_used_after_a_reload_too() {
    let mut ada = phone(seated(Whom::Took(bo().public().clone(), How::Voice)), None);
    let invite = Link::Invite {
        shared: shared(),
        inviter: people::ada().public().clone(),
    };
    let (mut third, first) = Runtime::<Lalia>::start(Flags {
        address: String::new(),
        link: Some(Ok(invite)),
        device: empty(key("c")),
    });
    let mut effects = first.effects;
    let offer = tells(&mut third);
    let told = hears(&mut ada, offer).pop().expect("a letter");
    let read = viewtree::Covered::default();
    let heard = third.hear(Msg::Heard(delivered(&[told])), Hearing::Reading, &read);
    effects.extend(heard.0.effects);
    assert!(matches!(third.model().stage, Stage::Late { .. }));
    let kept = effects.into_iter().filter_map(|effect| match effect {
        Effect::Keep { roots, .. } => Some(roots),
        _ => None,
    });
    let held = Held::read(&things(&kept.flatten().collect::<Vec<_>>()));
    let seat = held.seat.and_then(|seat| seat.read(held.read));
    let seat = seat.expect("a seat");
    let again = phone(Device::Talk(Box::new(seat), held.talk), None);
    assert!(matches!(again.model().stage, Stage::Late { .. }));
}

/// Someone in between sends bo their own invite in place of ada's, and takes him at once.
#[test]
fn a_changed_invite_opens_no_talk_before_its_reader_says_so() {
    let mut between = phone(empty(key("c")), None);
    between.own(Msg::Invite);
    let mut bo = phone(empty(bo()), Some(&shows(&between)));
    let numbers = Numbers::of(&genesis(), key("c").public(), people::bo().public());
    between.own(Msg::Numbers(numbers.to_string()));
    let offer = tells(&mut bo);
    exchange(&mut between, &mut bo, offer);
    assert!(is_talking(&between));
    assert!(!is_talking(&bo));
}

/// The value that only the code of the answer shows is in no letter of either phone, from the invite to the talk.
#[test]
fn no_letter_holds_what_the_code_of_the_answer_shows() {
    let (_, mut bo) = invited();
    let shown = people::bo().shown(&name_of(&genesis()));
    assert!(shows(&bo).ends_with(&shown.to_string()));
    let took = Whom::Took(
        people::bo().public().clone(),
        How::Sight(shown.read_by(ada().public())),
    );
    let mut ada = phone(seated(took), None);
    let (mut letters, mut told) = (Vec::new(), vec![tells(&mut bo)]);
    let mut to_ada = true;
    while let Some(letter) = told.pop() {
        letters.push(letter.clone());
        told = hears(if to_ada { &mut ada } else { &mut bo }, letter);
        to_ada = !to_ada;
    }
    assert!(is_talking(&bo));
    for letter in letters {
        let text = letter.print();
        assert!(!text.contains(&shown.to_string()));
    }
}

/// Someone in between who learned what proves that ada saw bo's phone cannot say it of themselves.
#[test]
fn the_word_of_a_camera_holds_for_its_owner_alone() {
    let shown = bo().shown(&name_of(&genesis()));
    for (taker, taken) in [("a", Taken::MeBySight), ("c", Taken::MeByVoice)] {
        let how = How::Sight(shown.read_by(ada().public()));
        let whom = Whom::Took(bo().public().clone(), how);
        let seat = Seat {
            key: key(taker),
            shared: shared(),
            whom,
            after: None,
        };
        let inviter = seat.key.public().clone();
        let mut reader = Talk::enter(&genesis(), bo(), inviter);
        reader.hear(vec![told(&seat.talk(bo().public()))]);
        assert_eq!(reader.taken(), taken);
    }
}

/// Ada takes bo while he is away, and a stranger who saw the invite reaches her before he is back.
#[test]
fn a_stranger_who_comes_before_him_does_not_shut_out_the_one_who_was_taken() {
    let (mut ada, mut bo) = invited();
    let mut stranger = phone(empty(key("c")), Some(&shows(&ada)));
    let offer = tells(&mut bo);
    hears(&mut ada, offer);
    ada.own(Msg::Numbers(numbers_of(&people::bo())));
    let offer = tells(&mut stranger);
    exchange(&mut ada, &mut stranger, offer);
    let back = tells(&mut bo);
    exchange(&mut ada, &mut bo, back);
    assert!(!matches!(bo.model().stage, Stage::Late { .. }));
    assert!(matches!(stranger.model().stage, Stage::Late { .. }));
}

#[test]
fn a_link_that_leads_nowhere_says_why_and_the_page_before_comes_back() {
    let other = Shared::read("1".repeat(64)).expect("64 digits");
    let (genesis, them) = (genesis(), key("c").public().clone());
    let invite = Link::Invite {
        shared: other,
        inviter: them.clone(),
    }
    .to_string();
    let answer = Link::Answer {
        genesis,
        answerer: them,
        shown: key("c").shown(&name_of(&people::genesis())),
    }
    .to_string();
    let met = || seated(Whom::Took(bo().public().clone(), How::Voice));
    for (device, link, why) in [
        (met(), invite.as_str(), Astray::Busy),
        (met(), answer.as_str(), Astray::NotMine),
        (empty(ada()), answer.as_str(), Astray::NotMine),
        (seated(Whom::Awaited), &invite[..90], Astray::Broken),
    ] {
        let mut page = phone(device, Some(link));
        let Stage::Astray(told, _) = &page.model().stage else {
            panic!("{link} was followed")
        };
        assert_eq!(*told, why);
        page.own(Msg::GoOn);
        assert!(!matches!(page.model().stage, Stage::Astray(..)));
    }
}

/// Whoever else registers, and in whatever order the letters come, only the person who invited says whom they took: he is
/// never told that another was, and no other is told that they were.
fn taken_is_what_the_inviter_said(how: How, steps: &[(usize, usize, bool)]) {
    let root = ada().public().clone();
    let whom = Whom::Took(bo().public().clone(), how);
    let seat = Seat {
        key: ada(),
        shared: shared(),
        whom,
        after: None,
    };
    let mut inviter = seat.talk(bo().public());
    let mut guests = ["b", "c", "d"].map(|digit| Talk::enter(&genesis(), key(digit), root.clone()));
    let told = match how {
        How::Sight(_) => Taken::MeBySight,
        How::Voice => Taken::MeByVoice,
    };
    let all_told = steps
        .iter()
        .copied()
        .chain((0..9).map(|step| (step % 3, 3, false)));
    for (from, to, lost) in all_told {
        let letters = guests[from].tell();
        let answers = match guests.get_mut(to) {
            Some(guest) => guest.hear(letters),
            None => inviter.hear(letters),
        };
        if !lost {
            guests[from].hear(answers);
        }
        assert!([Taken::Nobody, told].contains(&guests[0].taken()));
        for other in &guests[1..] {
            assert!([Taken::Nobody, Taken::Another].contains(&other.taken()));
        }
    }
    assert_eq!(
        guests.map(|guest| guest.taken()),
        [told, Taken::Another, Taken::Another]
    );
}

/// The phone that answered was closed after it kept the letter that took it, and before it kept that it was taken.
#[test]
fn a_phone_that_was_closed_while_it_was_taken_is_taken() {
    let (_, mut offering) = invited();
    let sight = bo().shown(&name_of(&genesis())).read_by(ada().public());
    let took = Whom::Took(bo().public().clone(), How::Sight(sight));
    let mut ada = phone(seated(took), None);
    let offer = tells(&mut offering);
    let mut told = hears(&mut ada, offer);
    let them = people::ada().public().clone();
    let mut talk = Talk::enter(&genesis(), bo(), them.clone());
    while let Some(letter) = told.pop() {
        let answers = talk.hear(vec![letter]).into_iter();
        told = answers
            .flat_map(|answer| hears(&mut ada, carried(answer)))
            .collect();
    }
    let (key, shared, whom) = (bo(), shared(), Whom::Inviter(them));
    let after = None;
    let seat = Seat {
        key,
        shared,
        whom,
        after,
    };
    let flags = Flags {
        address: String::new(),
        link: None,
        device: Device::Talk(Box::new(seat), talk.unkept()),
    };
    let (page, first) = Runtime::<Lalia>::start(flags);
    assert!(is_talking(&page));
    let sits = |effect: &_| match effect {
        Effect::Keep { roots, .. } => Held::read(&things(roots)).seat.is_some(),
        _ => false,
    };
    assert!(first.effects.iter().any(sits));
}

/// Digits that a person typed with other marks between them are the same numbers.
#[test]
fn the_numbers_are_these() {
    let numbers = Numbers::of(&genesis(), ada().public(), bo().public());
    let said = numbers.to_string();
    assert_eq!(said, "4867 7587 3586 9207");
    assert_eq!(Numbers::read(&said.replace(' ', "-")), Some(numbers));
    assert_eq!(Numbers::read(&said[..18]), None);
}

/// The stored form of a seat. A change of it is a change of every device that holds a talk.
#[test]
fn a_seat_is_kept_like_this() {
    for (whom, print) in [
        (Whom::Awaited, r#""awaited""#.to_owned()),
        (
            Whom::Took(bo().public().clone(), How::Sight(name_of(&genesis()))),
            format!(
                r#"{{"took_by_sight":{{"root":"{}","sight":"{}"}}}}"#,
                bo().public().as_str(),
                name_of(&genesis()).to_hex()
            ),
        ),
        (
            Whom::TakenBy(bo().public().clone()),
            format!(r#"{{"taken_by":"{}"}}"#, bo().public().as_str()),
        ),
        (
            Whom::Inviter(bo().public().clone()),
            format!(r#"{{"inviter":"{}"}}"#, bo().public().as_str()),
        ),
        (
            Whom::Took(bo().public().clone(), How::Voice),
            format!(r#"{{"took_by_voice":"{}"}}"#, bo().public().as_str()),
        ),
    ] {
        let seat = Seat {
            key: ada(),
            shared: shared(),
            whom: whom.clone(),
            after: None,
        };
        let text = serde_json::to_string(&Fact::Seat(Kept::from(&seat))).expect("it prints");
        let (secret, shared) = ("a".repeat(64), "0".repeat(64));
        let kept = format!(r#"{{"whom":{print},"secret":"{secret}","shared":"{shared}"}}"#);
        assert_eq!(text, format!(r#"{{"seat":{kept}}}"#));
        let read = prodrome_json::from_str::<Kept>(&kept)
            .expect("it reads")
            .read(None)
            .expect("a seat");
        assert_eq!(read.whom, whom);
    }
}

/// What the device keeps has no order of its own, and two pages can keep the same fact. The later state of the seat
/// holds, and the later letter.
#[test]
fn kept_facts_say_the_same_in_any_order() {
    let seat = |whom| Seat {
        key: ada(),
        shared: shared(),
        whom,
        after: None,
    };
    let taken = seat(Whom::TakenBy(bo().public().clone()));
    let read = |position: &str| {
        let frame = r#"{"letters":[],"unopened":0}"#;
        let delivery = Delivery::read(frame, position.to_owned());
        delivery.expect("a delivery").read
    };
    let facts: [Thing; 5] = [
        Fact::Seat(Kept::from(&taken)).into(),
        Fact::Seat(Kept::from(&seat(Whom::Inviter(bo().public().clone())))).into(),
        Fact::Read(read("1002-a")).into(),
        Fact::Read(read("1001-b")).into(),
        "a print".to_owned().into(),
    ];
    let mut turned = facts.to_vec();
    turned.reverse();
    turned.extend(facts.clone());
    for things in [facts.to_vec(), turned] {
        let held = Held::read(&things);
        assert!(held.seat == Some(Kept::from(&taken)));
        assert_eq!(held.read, Some(read("1002-a")));
        assert!(held.talk.iter().all(|thing| *thing == facts[4]));
    }
}

proptest! {
    #[test]
    fn a_link_reads_as_what_was_shown(cut in 0..136_usize, noise in ".*", invites in any::<bool>()) {
        let (genesis, root) = (genesis(), bo().public().clone());
        let link = if invites { Link::Invite { shared: shared(), inviter: root } } else { Link::Answer { genesis, answerer: root, shown: key("c").shown(&name_of(&people::genesis())) } };
        let text = link.to_string();
        prop_assert_eq!(Link::read(&text), Ok(link));
        prop_assert!(Link::read(&text[..cut]).is_err());
        prop_assert!(Link::read(&noise).is_err());
    }

    #[test]
    fn who_was_taken_is_what_the_person_who_invited_said(
        steps in prop::collection::vec((0..3_usize, 0..4_usize, any::<bool>()), 0..12),
        by_sight in any::<bool>(),
    ) {
        let shown = bo().shown(&name_of(&genesis()));
        let how = if by_sight { How::Sight(shown.read_by(ada().public())) } else { How::Voice };
        taken_is_what_the_inviter_said(how, &steps);
    }

    /// Whatever link a person opens and whatever anybody writes, the one who was taken stays the other person.
    #[test]
    fn nobody_takes_the_place_of_the_one_who_was_taken(who in 0..3_usize, answers in any::<bool>()) {
        let root = [ada(), bo(), key("c")][who].public().clone();
        let genesis = genesis();
        let link = if answers { Link::Answer { genesis, answerer: root, shown: key("c").shown(&name_of(&people::genesis())) } } else { Link::Invite { shared: shared(), inviter: root } };
        let mut page = phone(seated(Whom::Took(bo().public().clone(), How::Voice)), Some(&link.to_string()));
        page.own(Msg::Take);
        page.own(Msg::Numbers(numbers_of(&key("c"))));
        page.own(Msg::GoOn);
        let [_, bo] = people::two();
        let stranger = Talk::enter(&people::genesis(), key("c"), ada().public().clone());
        let mut others = [bo, stranger];
        for (other, text) in others.iter_mut().zip(["bo's", "a stranger's"]) {
            other.say(&words(text), at(1)).expect("said");
            hears(&mut page, told(other));
        }
        let Stage::Talking(chat) = &page.model().stage else { panic!("the talk went away") };
        let said: Vec<_> = chat.talk.said().values().map(Words::as_str).collect();
        prop_assert_eq!(said, ["bo's"]);
    }
}
