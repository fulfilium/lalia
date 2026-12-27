//! How two people meet, and who can take whose place.

use std::collections::{BTreeMap, BTreeSet};

use lalia::app::{Astray, Lalia, Msg, Stage};
use lalia::device::Held;
use lalia::flags::{Device, Fresh};
use lalia::key::Key;
use lalia::meeting::{How, Kept, Link, MailId, Numbers, Shared, Whom};
use lalia::room::Stands;
use lalia::talk::name_of;
use proptest::prelude::*;
use prosopon::{Facts as _, Thing};
use serde_json::{Value, json};
use simulator::{Line, Parcel, System, laws, schedules};
use viewtree::Program;
use viewtree::host::Host;
use viewtree::node::On;

mod people;
use people::world::names::*;
use people::world::{Code, Relay, Schedule, Who, arrives, meets, open, talks};
use people::{
    Phone, ada, bo, genesis, hears, is_talking, keeps, key, meet, opens, posts, room, said, seat,
    seated, see_all, shared, started, two, writes,
};

fn phone(device: Device, link: Option<&str>) -> Phone {
    started(device, link).0
}

fn empty(key: Key) -> Device {
    let shared = shared();
    Device::Empty(Fresh { key, shared })
}

/// The part after `#` of the link that a phone shows.
fn shows(phone: &Phone) -> String {
    let link = phone.model().link().expect("a code");
    link.trim_start_matches('#').to_owned()
}

/// Ada invites, and bo opens her link.
fn invited() -> (Phone, Phone) {
    let mut ada = phone(empty(ada()), None);
    ada.own(Msg::Invite);
    let bo = phone(empty(bo()), Some(&shows(&ada)));
    (ada, bo)
}

fn numbers_of(answerer: &Key) -> String {
    Numbers::of(&genesis(), ada().public(), answerer.public()).to_string()
}

/// What the device keeps of a seat of ada's.
fn sat(whom: Whom) -> Thing {
    let mut roots = Held::from(&seat(ada(), whom)).roots();
    roots.remove(0).thing
}

fn took_by_voice() -> Whom {
    Whom::Took(bo().public().clone(), How::Voice)
}

/// Ada, whose camera read bo's phone.
fn took_by_sight() -> Whom {
    let sight = bo().shown(&name_of(&genesis())).read_by(ada().public());
    Whom::Took(bo().public().clone(), How::Sight(sight))
}

/// As [`arrives`], but no write of `held`'s page reaches its device.
fn unwritten(whos: &[Who], held: Who) -> Schedule {
    let mut moves = arrives(whos, 4);
    moves.retain(|it| *it != Arrive(Keep(held)));
    moves
}

/// The device of `who`'s page does `written` more of its writes, the page closes, and no other write arrives.
fn closes_after(written: usize, who: Who) -> Schedule {
    let writes = std::iter::repeat_n(Arrive(Keep(who)), written);
    let lost = std::iter::repeat_n(Lose(Keep(who)), 4);
    writes.chain([Close(who)]).chain(lost).collect()
}

/// How many states of a seat the device of `who` holds.
fn seats(system: &System<Relay>, who: Who) -> usize {
    let held = system.held(who);
    let seat = |thing: &&Thing| Held::read(thing).is_some_and(|held| held.seat.is_some());
    held.things().iter().filter(seat).count()
}

/// A new state of a seat takes the place of the old one, also when the write of the old one is still on its way.
#[test]
fn the_device_holds_one_state_of_a_seat() {
    let bo = BoScans(AdasInvite);
    for heard in [true, false] {
        let first = heard.then_some(Arrive(Keep(Ada)));
        let system = new()
            .run([Open(Ada), Act(Ada, Invites)])
            .run(first)
            .run([Open(bo)])
            .run(unwritten(&[Ada, bo], Ada))
            .run([Act(Ada, TypesTheNumbersOf(Bo))])
            .settle();
        assert!(talks(&system, Ada));
        assert_eq!(seats(&system, Ada), 1);
    }
}

/// One write holds the seat, the talk and the place in the mailbox. So wherever the page closes between two writes, its
/// device has no talk without a seat and no place past a letter that it lacks: the offer is there when it opens again.
#[test]
fn a_page_that_closes_between_two_writes_of_an_offer_has_it_when_it_opens_again() {
    let bo = BoScans(AdasInvite);
    for written in 1..3 {
        let system = new()
            .run([Open(Ada), Act(Ada, Invites), Open(bo)])
            .run(unwritten(&[Ada, bo], Ada))
            .run(closes_after(written, Ada));
        seats_are_kept(&system, &BTreeSet::new());
        // The phone that answered is gone, so the offer is on the device or still to be read.
        let system = system.run([Close(bo), Open(Ada)]).settle();
        assert!(
            matches!(stands(&system, Ada), Stands::Inviting { offered: true }),
            "after {written} writes"
        );
    }
}

/// The phone that answered closes wherever it is between hearing that it was taken and keeping that.
#[test]
fn a_phone_that_closes_while_it_is_taken_is_taken() {
    let (bo, answered) = (BoScans(AdasInvite), AdaScans(BosAnswer));
    for written in 0..3 {
        let system = offered()
            .run([Open(answered), Act(answered, SaysYes)])
            .run(unwritten(&[answered, bo], bo))
            .run(closes_after(written, bo));
        seats_are_kept(&system, &BTreeSet::new());
        let system = system.run([Open(Bo)]).settle();
        assert!(talks(&system, Bo), "after {written} writes");
    }
}

/// Ada's device keeps nothing of the talk here, so the talk that begins when she takes bo does not hold the third phone.
/// That phone hears from another run, and says again that it is there.
#[test]
fn a_third_phone_is_still_told_after_somebody_is_taken_on_a_device_that_kept_nothing() {
    let mut ada = phone(empty(ada()), None);
    ada.own(Msg::Invite);
    let link = shows(&ada);
    let mut third = phone(empty(key("c")), Some(&link));
    let mut bo = phone(empty(people::bo()), Some(&link));
    meet(&mut ada, &mut third);
    opens(&mut bo);
    let offer = posts(&mut bo);
    hears(&mut ada, offer);
    ada.own(Msg::Typed(numbers_of(&people::bo())));
    assert!(is_talking(&ada));
    meet(&mut ada, &mut third);
    assert!(Lalia::view(ada.model()).words().contains("Another phone"));
}

/// The relay says that the letters up to `last` were delivered to `talk`.
fn delivers(phone: &mut Phone, talk: &MailId, last: &str) {
    let place = json!({ "talk": talk, "read": last, "unopened": 0 }).to_string();
    let place = prodrome_json::from_str(&place).expect("a delivery");
    assert_eq!(phone.own(Msg::Delivered(place)).effects, []);
}

/// A letter takes bo, so another talk begins, and that one has not heard the letter: it reads its mailbox from the start,
/// and what is said of the delivery to the talk before is not for it.
#[test]
fn a_talk_that_begins_is_not_told_the_place_of_a_letter_that_it_never_heard() {
    let (mut ada, mut bo) = invited();
    let heard = |phone: &Phone| {
        let held = room(phone).talk().facts().expect("the talk began");
        held.heard.keys().cloned().collect::<Vec<_>>()
    };
    let before = room(&ada).seat.id();
    delivers(&mut ada, &before, "1001-a");
    assert_eq!(heard(&ada), std::slice::from_ref(&before));
    let mut device = Vec::new();
    keeps(&mut ada, &mut device);
    ada.own(Msg::Typed(numbers_of(&people::bo())));
    hears(&mut ada, posts(&mut bo));
    assert!(is_talking(&ada));
    assert_eq!(json!(room(&ada).mail)["after"], Value::Null);
    delivers(&mut ada, &before, "1002-a");
    assert_eq!(json!(room(&ada).mail)["after"], Value::Null);
    let talk = room(&ada).seat.id();
    assert!(!heard(&ada).contains(&talk));
    // The page that opens on the device has the place of the talk before, and reads this talk's mailbox from the start.
    keeps(&mut ada, &mut device);
    assert_eq!(json!(room(&reopened(&device)).mail)["after"], Value::Null);
    delivers(&mut ada, &talk, "1003-a");
    assert!(heard(&ada).contains(&talk));
}

/// A page starts again when another page of the person kept a later seat, whether it has a seat itself or not.
#[test]
fn a_page_starts_again_from_the_later_seat_of_another() {
    let leaves = |system: &System<Relay>, who| {
        let left = |line: &Line| matches!(line, Line::Shown { effect } if effect.contains("Leave"));
        system.log(who).iter().any(left)
    };
    let answered = AdaScans(BosAnswer);
    let system = offered().run([Open(answered)]).settle();
    assert!(!leaves(&system, Ada));
    let system = system.run([Act(answered, SaysYes)]).settle();
    assert!(leaves(&system, Ada) && !leaves(&system, answered));

    let system = new().run([Open(Bo), Open(BoScans(AdasInvite))]).settle();
    assert!(leaves(&system, Bo) && !leaves(&system, BoScans(AdasInvite)));
}

/// Ada typed a stranger's numbers in one tab, and her camera read bo's phone in another. The stranger's offer reaches
/// the first tab after that, and it does not take the stranger.
#[test]
fn a_tab_with_typed_numbers_takes_nobody_once_another_tab_has_taken() {
    let (cy, answered) = (CyScans(AdasInvite), AdaScans(BosAnswer));
    let system = new()
        .run([
            Open(Ada),
            Act(Ada, Invites),
            Act(Ada, TypesTheNumbersOf(Cy)),
        ])
        .settle()
        .run([Open(BoScans(AdasInvite))])
        .settle()
        .run([Open(answered), Act(answered, SaysYes)])
        .settle()
        .run([Open(cy)])
        .settle();
    let taken = Kept::from(&seat(ada(), took_by_sight()));
    assert!(Held::of(system.held(Ada).things()).seat == Some(taken));
}

/// The relay, with every page closed and nothing on any device.
fn new() -> System<Relay> {
    System::new(Relay::default())
}

/// Ada invites, bo opens the invite, and all of it arrives.
fn offered() -> System<Relay> {
    new()
        .run([Open(Ada), Act(Ada, Invites), Open(BoScans(AdasInvite))])
        .settle()
}

fn stands(system: &System<Relay>, who: Who) -> Stands<'_> {
    let room = system.model(who).stage.room().expect("a seat");
    room.stands()
}

fn late(system: &System<Relay>, who: Who) -> bool {
    matches!(stands(system, who), Stands::Late)
}

/// What the page of `who` says.
fn page(system: &System<Relay>, who: Who) -> String {
    Lalia::view(system.model(who)).words()
}

#[test]
fn the_camera_reads_the_answer_and_both_are_in_the_talk() {
    let system = offered();
    // Each code of this test is the one that a page shows.
    let shown = |code: Code| Some(format!("#{}", code.link()));
    assert_eq!(system.model(Ada).link(), shown(AdasInvite));
    assert_eq!(system.model(BoScans(AdasInvite)).link(), shown(BosAnswer));
    let answered = AdaScans(BosAnswer);
    let system = system.run([Open(answered)]);
    assert!(
        matches!(system.model(answered).stage, Stage::Answered { .. }),
        "it waits for a yes"
    );
    let system = system.run([Act(answered, SaysYes)]).settle();
    assert!(talks(&system, answered) && talks(&system, BoScans(AdasInvite)));
}

#[test]
fn the_numbers_open_the_talk_when_they_are_those_of_the_phone_that_answered() {
    // A stranger who saw the invite answers it too, and first.
    let system = new()
        .run([Open(Ada), Act(Ada, Invites), Open(CyScans(AdasInvite))])
        .settle()
        .run([Act(Ada, TypesTheNumbersOf(Bo))]);
    assert!(!talks(&system, Ada), "bo has not answered yet");
    let bo = BoScans(AdasInvite);
    let system = system.run([Open(bo)]).settle();
    assert!(talks(&system, Ada));
    assert!(!talks(&system, bo), "the page asks him first");
    assert!(talks(&system.run([Act(bo, SaysTheirsOpened)]), bo));
}

#[test]
fn an_offer_alone_takes_nobody() {
    let system = offered();
    assert!(matches!(
        stands(&system, Ada),
        Stands::Inviting { offered: true }
    ));
    assert!(matches!(
        stands(&system, BoScans(AdasInvite)),
        Stands::Answering(_)
    ));
}

/// The word that another was taken is kept, so the page says it after a reload too.
#[test]
fn a_second_phone_finds_the_invite_used_and_the_first_two_are_told() {
    let third = CyScans(AdasInvite);
    let system = offered()
        .run([Act(Ada, TypesTheNumbersOf(Bo))])
        .settle()
        .run([Open(third)])
        .settle();
    assert!(late(&system, third));
    let Stands::Talking(read) = stands(&system, Ada) else {
        panic!("ada is in the talk")
    };
    let room = system.model(Ada).stage.room().expect("a seat");
    assert!(room.has_another(read));
    assert!(late(&system.run([Close(third), Open(Cy)]), Cy));
}

/// Someone in between sends bo their own invite in place of ada's, and takes him at once.
#[test]
fn a_changed_invite_opens_no_talk_before_its_reader_says_so() {
    let bo = BoScans(CysInvite);
    let system = new()
        .run([Open(Cy), Act(Cy, Invites), Open(bo)])
        .settle()
        .run([Act(Cy, TypesTheNumbersOf(Bo))])
        .settle();
    assert!(talks(&system, Cy));
    assert!(matches!(stands(&system, bo), Stands::Asked(_)));
}

/// The value that only the code of the answer shows is in no letter of either phone, from the invite to the talk.
#[test]
fn no_letter_holds_what_the_code_of_the_answer_shows() {
    let answered = AdaScans(BosAnswer);
    let system = offered()
        .run([Open(answered), Act(answered, SaysYes)])
        .settle();
    assert!(talks(&system, BoScans(AdasInvite)));
    let shown = people::bo().shown(&name_of(&genesis())).to_string();
    assert!(BosAnswer.link().to_string().ends_with(&shown));
    let letters = &system.world().letters;
    assert!(!letters.is_empty());
    for letter in letters {
        let text = letter.sealed.as_ref().expect("a letter").text();
        assert!(!text.expect("a text").contains(&shown));
    }
}

/// Someone in between who learned what proves that ada saw bo's phone cannot say it of themselves.
#[test]
fn the_word_of_a_camera_holds_for_its_owner_alone() {
    for (taker, opens) in [("a", true), ("c", false)] {
        let inviter = Whom::Inviter(key(taker).public().clone());
        let mut reader = phone(seated(bo(), inviter, Vec::new()), None);
        let mut taker = phone(seated(key(taker), took_by_sight(), Vec::new()), None);
        meet(&mut taker, &mut reader);
        assert_eq!(is_talking(&reader), opens);
        assert_eq!(matches!(room(&reader).stands(), Stands::Asked(_)), !opens);
    }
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
    let met = || seated(ada(), took_by_voice(), Vec::new());
    let awaited = seated(ada(), Whom::Awaited, Vec::new());
    for (device, link, why) in [
        (met(), invite.as_str(), Astray::Busy),
        (met(), answer.as_str(), Astray::NotMine),
        (empty(ada()), answer.as_str(), Astray::NotMine),
        (awaited, &invite[..90], Astray::Broken),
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
        let thing = sat(whom.clone());
        let text = thing.text().expect("a text");
        let (secret, shared) = ("a".repeat(64), "0".repeat(64));
        let kept = format!(r#"{{"secret":"{secret}","shared":"{shared}","whom":{print}}}"#);
        assert_eq!(text, format!(r#"{{"seat":{kept}}}"#));
        let read = prodrome_json::from_str::<Kept>(&kept)
            .expect("it reads")
            .read()
            .expect("a seat");
        assert_eq!(read.whom, whom);
    }
}

/// The page that opens on `device`, read from flags as a browser gives them.
fn reopened(device: &[Thing]) -> Phone {
    let fresh = "1".repeat(64);
    let flags = json!({
        "address": "",
        "link": "",
        "fresh": {"secret": fresh, "shared": fresh},
        "device": {"type": "Lasting", "things": device},
        "run": people::run(9),
    });
    let flags = prodrome_json::from_str(&flags.to_string()).expect("flags");
    let (mut page, _) = Phone::start(flags);
    see_all(&mut page);
    page
}

/// A device that an older build wrote holds a place that names no talk. The talk goes on: the seat is there, so nobody
/// meets again, the mailbox is read from the start, so no letter is passed over, and the next write removes the old place.
#[test]
fn a_talk_that_an_older_build_kept_goes_on() {
    let [mut ada, mut bo] = two();
    writes(&mut bo, "one", 1);
    meet(&mut ada, &mut bo);
    let mut device = Vec::new();
    keeps(&mut ada, &mut device);
    let old = Thing::from(json!({ "read": "9999-z" }).to_string());
    device.push(old.clone());
    writes(&mut bo, "two", 2);
    let unheard = posts(&mut bo);

    let mut ada = reopened(&device);
    assert!(is_talking(&ada));
    assert_eq!(said(&ada.model().stage), ["one"]);
    assert_eq!(json!(room(&ada).mail)["after"], Value::Null);
    hears(&mut ada, unheard);
    assert_eq!(said(&ada.model().stage), ["one", "two"]);
    let talk = room(&ada).seat.id();
    delivers(&mut ada, &talk, "1001-a");
    keeps(&mut ada, &mut device);
    assert!(!device.contains(&old));
    assert_eq!(said(&reopened(&device).model().stage), ["one", "two"]);
}

/// What the device keeps has no order of its own, and two pages can keep the same fact. The later state of the seat
/// holds, and the later letter.
#[test]
fn kept_facts_say_the_same_in_any_order() {
    let them = || bo().public().clone();
    let id = |whom| seat(ada(), whom).id();
    let (first, second) = (id(Whom::Awaited), id(took_by_voice()));
    let read = |talk: &MailId, last: &str| {
        Thing::from(json!({ "heard": { "talk": talk, "last": last } }).to_string())
    };
    let facts: [Thing; 6] = [
        sat(Whom::TakenBy(them())),
        read(&first, "1002-a"),
        read(&second, "1001-a"),
        sat(Whom::Inviter(them())),
        read(&first, "1001-b"),
        "a print".to_owned().into(),
    ];
    let mut turned = facts.to_vec();
    turned.reverse();
    turned.extend(facts.clone());
    for things in [facts.to_vec(), turned] {
        let roots = Held::of(&things).roots().into_iter();
        let says: BTreeSet<Thing> = roots.map(|root| root.thing).collect();
        assert_eq!(says, facts[..3].iter().cloned().collect());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn a_link_reads_as_what_was_shown(cut in 0..136_usize, noise in ".*", invites in any::<bool>()) {
        let (genesis, root) = (genesis(), bo().public().clone());
        let link = if invites { Link::Invite { shared: shared(), inviter: root } } else { Link::Answer { genesis, answerer: root, shown: key("c").shown(&name_of(&people::genesis())) } };
        let text = link.to_string();
        prop_assert_eq!(Link::read(&text), Ok(link));
        prop_assert!(Link::read(&text[..cut]).is_err());
        prop_assert!(Link::read(&noise).is_err());
    }

    /// Whoever else registers, and in whatever order the phones connect, only the person who invited says whom they
    /// took: he is never told that another was, and no other is told that they were.
    #[test]
    fn who_was_taken_is_what_the_person_who_invited_said(
        steps in prop::collection::vec(0..3_usize, 0..8),
        by_sight in any::<bool>(),
    ) {
        let guests = [BoScans(AdasInvite), CyScans(AdasInvite), DeeScans(AdasInvite)];
        // She takes bo before any phone has connected: by the camera, or by the numbers, which wait in her box for him.
        let take = if by_sight {
            let answered = AdaScans(BosAnswer);
            vec![Close(Ada), Open(answered), Act(answered, SaysYes)]
        } else {
            vec![Act(Ada, TypesTheNumbersOf(Bo))]
        };
        let mut system = new().run([Open(Ada), Act(Ada, Invites)]).settle().run(take).settle();
        for guest in steps.into_iter().chain(0..3) {
            system = system.run([Open(guests[guest])]).settle();
            prop_assert!(!open(&system, guests[0]) || !late(&system, guests[0]));
            for &other in guests[1..].iter().filter(|&&other| open(&system, other)) {
                prop_assert!(matches!(stands(&system, other), Stands::Answering(_) | Stands::Late));
            }
        }
        prop_assert_eq!(talks(&system, guests[0]), by_sight);
        prop_assert_eq!(matches!(stands(&system, guests[0]), Stands::Asked(_)), !by_sight);
        prop_assert!(late(&system, guests[1]) && late(&system, guests[2]));
    }

    /// Whatever link a person opens and whatever anybody writes, the one who was taken stays the other person.
    #[test]
    fn nobody_takes_the_place_of_the_one_who_was_taken(
        code in prop::sample::select(&[AdasInvite, BosInvite, CysInvite, AdasAnswer, BosAnswer, CysAnswer][..]),
    ) {
        let (bo, stranger, opened) = (BoScans(AdasInvite), CyScans(AdasInvite), AdaScans(code));
        let system = offered()
            .run([Act(Ada, TypesTheNumbersOf(Bo))])
            .settle()
            .run([Act(bo, SaysTheirsOpened)])
            .settle()
            .run([Open(opened), Act(opened, SaysYes), Act(opened, TypesTheNumbersOf(Cy)), Act(opened, GoesOn)])
            .run([Act(bo, Writes(1, "bo's")), Open(stranger)])
            .settle()
            // A stranger's program says that theirs opened, whatever its page shows.
            .run([Act(stranger, SaysTheirsOpened), Act(stranger, Writes(1, "a stranger's"))])
            .settle();
        for page in [Ada, opened] {
            prop_assert_eq!(said(&system.model(page).stage), ["bo's"]);
        }
    }
}

/// The pages of the two while they meet: each person's own tab, and the one that their camera or a message opens.
const TABS: &[Who] = &[Ada, Bo, AdaScans(BosAnswer), BoScans(AdasInvite)];

/// What happens between two steps of a meeting: the network is bad, a page closes or opens again, and whoever is in the
/// talk writes.
fn between() -> impl Strategy<Value = Schedule> {
    let words = prop::sample::select(&["Hi", "Tea?"][..]);
    let writes = (prop::sample::select(TABS), 0..10_i64, words)
        .prop_map(|(who, second, words)| Act(who, Writes(second, words)));
    schedules(TABS, writes, 12)
}

/// No device has a talk with no seat. A device also has the seat that its page stands on, or a later one, unless a write
/// is on its way to it, or that person's device has refused and the page says that it is not kept.
fn seats_are_kept(system: &System<Relay>, refused: &BTreeSet<Who>) {
    for who in [Ada, Bo] {
        let held = system.held(who);
        let things = held.things();
        assert!(
            things.is_empty() || Held::of(things).seat.is_some(),
            "the device of {who:?} has a talk with no seat"
        );
    }
    for (who, model) in system.pages() {
        let Some(room) = model.stage.room() else {
            continue;
        };
        let seat = Held::of(&system.things(who)).seat;
        let writing = system
            .on_their_way()
            .any(|parcel| parcel == Parcel::Keep(who));
        assert!(
            seat >= Some(Kept::from(&room.seat))
                || writing
                || refused.contains(&who.person())
                    && page(system, who).contains("gone when you close"),
            "{who:?} shows a seat that its device lacks, and does not say so"
        );
    }
}

/// The steps of a meeting, with what happens before, between and after them.
fn a_meeting() -> impl Strategy<Value = (bool, Schedule)> {
    let bad = prop::array::uniform5(between());
    (any::<bool>(), bad).prop_map(|(by_sight, bad)| {
        let steps = meets(by_sight).into_iter().chain([Vec::new()]);
        let so_far = bad.into_iter().zip(steps);
        (
            by_sight,
            so_far
                .flat_map(|(bad, step)| [bad, step].concat())
                .collect(),
        )
    })
}

/// After `so_far`, the network is back and both devices keep again. Whoever has the invite's link and both devices does
/// the steps of the meeting again, and gets in.
/// `seats_are_kept` holds after every move, and nothing that a page had is lost.
fn still_gets_in(by_sight: bool, mut so_far: Schedule) {
    so_far.extend(TABS.iter().flat_map(|&who| [Back(who), Device(who, Kept)]));
    for step in meets(by_sight) {
        so_far.extend(step.into_iter().chain(arrives(TABS, 6)));
    }
    so_far.extend([Open(Ada), Open(Bo)].into_iter().chain(arrives(TABS, 6)));
    let mut refused = BTreeSet::new();
    let end = so_far.iter().cloned().fold(new(), |system, happens| {
        if let Device(who, Unkept(_)) = happens {
            refused.insert(who.person());
        }
        let system = system.run([happens]);
        seats_are_kept(&system, &refused);
        system
    });
    let end = end.settle();
    assert!(
        talks(&end, Ada) && talks(&end, Bo),
        "they are not in the talk"
    );
    laws::keeps(&Relay::default(), &so_far);
    laws::holds_still(new(), &so_far);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// A page can close anywhere on the way from the invite to the talk.
    #[test]
    fn a_page_that_closes_at_any_point_loses_nothing((by_sight, so_far) in a_meeting()) {
        still_gets_in(by_sight, so_far);
    }
}

/// The handles of the lines of a talk that start now, by their holder.
fn lines(host: &mut Host<Lalia>) -> BTreeMap<String, Value> {
    let subs = host.subs().expect("subs write");
    let subs: Vec<Value> = serde_json::from_str(&subs).expect("subs read");
    let started = subs.iter().filter(|sub| sub["type"] == "Start");
    let holder = |sub: &Value| (sub["source"]["holder"].to_string(), sub["slot"].clone());
    let talks = started.filter(|sub| sub["source"]["mail"].is_object());
    talks.map(holder).collect()
}

/// The talk that begins when somebody is taken has the name and the device of the talk before it. What the first one asked
/// for is not for the second.
#[test]
fn a_late_answer_to_the_talk_before_is_heard_by_nobody() {
    let fresh = "1".repeat(64);
    let flags = json!({
        "address": "",
        "link": shows(&invited().1),
        "fresh": {"secret": fresh, "shared": fresh},
        "device": {"type": "Lasting", "things": [sat(Whom::Awaited)]},
        "run": people::run(0),
    });
    let (mut host, _) = Host::<Lalia>::start(&flags.to_string()).expect("flags");
    let before = lines(&mut host);
    assert_eq!(before.len(), 2, "the device and the relay");

    // Only one press on this page begins another talk: "Yes, open the talk".
    let takes = |id| {
        host.event(id, On::Click.code(), String::new(), None);
        Some(lines(&mut host)).filter(|lines| !lines.is_empty())
    };
    let after = (1..100).find_map(takes).expect("a talk begins");
    assert_eq!(after.len(), 2);

    let mut hears = |line: &Value| {
        let lost = json!({"type": "Unreached", "ask": line});
        host.input(&lost.to_string()).expect("it reads").is_some()
    };
    assert!(!before.values().any(&mut hears), "the talk before");
    assert!(after.values().all(hears), "the talk that runs");
}

/// Another talk begins when somebody is taken. The same one goes on when a person learns that they were.
#[test]
fn a_talk_is_named_by_whom_it_is_with() {
    let id = |whom| seat(ada(), whom).id();
    let them = || bo().public().clone();
    assert_ne!(id(Whom::Awaited), id(took_by_voice()));
    assert_eq!(id(Whom::Inviter(them())), id(Whom::TakenBy(them())));
}

/// A browser that keeps nothing loses the talk. One that kept a seat, and refuses the next one, loses what is new.
#[test]
fn a_browser_that_bars_the_page_says_what_is_lost() {
    let bars = Device(Ada, Unkept(Barred));
    let system = new()
        .run([Open(Ada), bars.clone(), Act(Ada, Invites)])
        .settle();
    assert!(page(&system, Ada).contains("does not keep what you do here"));
    let system = new()
        .run([
            Open(Ada),
            Act(Ada, Invites),
            bars,
            Open(BoScans(AdasInvite)),
        ])
        .settle()
        .run([Act(Ada, TypesTheNumbersOf(Bo))])
        .settle();
    assert!(talks(&system, Ada));
    assert!(page(&system, Ada).contains("What is new here is gone"));
}
