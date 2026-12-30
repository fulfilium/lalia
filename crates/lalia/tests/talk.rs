//! The laws of a talk, over a relay and people that behave badly.

use std::collections::{BTreeMap, BTreeSet};

use lalia::key::Key;
use lalia::said::{Event, Says, Unfit, Words};
use lalia::talk::{Place as Said, name_of};
use prodrome::change::mk_change;
use prodrome::event::{Actor, Envelope, Hash, canonical_envelope, seal_hash};
use prodrome::exchange::{self, Place, Report, SignedReport};
use prodrome::fpl::datetime_of;
use prodrome::sign::{KeyAdded, mk_key_revoked};
use proptest::prelude::*;
use prosopon::{Keeping, Thing};
use simulator::{Move, Parcel, System, laws, schedules};

mod people;
use people::world::{Action, Event as Happens, Relay, Schedule, Who, arrives, going, met, open};
use people::{
    Phone, ada, bo, genesis, hears, meet, opens, posts, room, said, secret, shared, two, words,
    writes,
};

type Letter = exchange::Letter<SignedReport>;

fn read(phone: &Phone) -> Vec<String> {
    said(&phone.model().stage)
}

/// What bo can write to harm ada, each signed by bo's own key.
fn harm(which: usize, target: Hash) -> Vec<String> {
    let genesis = name_of(&genesis());
    let name = |key: &Key| key.actor().clone();
    let said = |actor: Actor, message: &str| {
        let time = datetime_of(chrono::DateTime::UNIX_EPOCH.naive_utc()).expect("a time");
        let text = words("a lie");
        let event = Event::of(message.to_owned(), time, actor, Says::Said { text });
        Envelope::Change(mk_change(genesis, Vec::new(), event).expect("a change"))
    };
    let object = match which {
        0 => said(name(&ada()), "forged"),
        // Ada's key for a message, so that the two would be one entity.
        1 => said(name(&bo()), &format!("k{}-0", ada().public().as_str())),
        2 => Envelope::KeyAdded(KeyAdded {
            genesis,
            actor: name(&ada()),
            key: bo().public().clone(),
        }),
        _ => Envelope::KeyRevoked(
            mk_key_revoked(genesis, vec![target], name(&ada()), ada().public().clone())
                .expect("a revocation"),
        ),
    };
    let signature = Envelope::<Event>::Signed(secret("b").sign(&seal_hash(&object)));
    vec![canonical_envelope(&object), canonical_envelope(&signature)]
}

/// The person writes some words at a second of their clock, or the relay drops a letter, or one arrives torn.
fn happens() -> impl Strategy<Value = Move<Who, Action, Happens>> {
    let who = prop::sample::select(&[Who::Ada, Who::Bo] as &'static [_]);
    let words = prop::sample::select(&["Hi", "Tea?", "At five"] as &'static [_]);
    let writes = (who, 0..50_i64, words)
        .prop_map(|(who, second, words)| Move::Act(who, Action::Writes(second, words)));
    let drops = (0..64_usize).prop_map(|place| Move::Happens(Happens::Drops(place)));
    let torn = (0..64_usize, 0..8_usize, any::<bool>()).prop_map(|(letter, print, short)| {
        Move::Happens(Happens::ArrivesTorn {
            letter,
            print,
            short,
        })
    });
    prop_oneof![3 => writes, 1 => drops, 2 => torn]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// The laws of the library hold, and what the two write is read, at most 12 letters carry what they lack after a bad
    /// time, and no mark of a message comes back or stays. A letter leaves once the device has signed what it holds, so
    /// what one letter could hold may go in several (entry 76 of `docs/what-was-missing.md`).
    #[test]
    fn both_read_the_same_talk(turns in schedules(&[Who::Ada, Who::Bo], happens(), 40)) {
        let both = [Who::Ada, Who::Bo];
        // Both pages are open, and then each one's line opens anew. Without it nothing sends again what the relay dropped.
        let keep = both.map(|who| Move::Device(who, Keeping::Kept));
        let anew = [keep.clone(), both.map(Move::Open), both.map(Move::Cut)].concat();
        let schedule = [met(), turns.clone(), anew.clone()].concat();
        laws::converges(&Relay::default(), &schedule);
        laws::keeps(&Relay::default(), &schedule);

        let mut system = System::new(Relay::default()).run(met());
        // Where both pages stay open, every write is read, whatever a device refused.
        let stays = |happens: &_| !matches!(happens, Move::Open(_) | Move::Close(_));
        let stayed: Vec<_> = turns.iter().filter(|happens| stays(happens)).cloned().collect();
        let writes = |happens: &&_| matches!(happens, Move::Act(_, Action::Writes(..)));
        let writes = stayed.iter().filter(writes).count();
        let anew_in_place = [keep, both.map(Move::Cut)].concat();
        let schedule = [met(), stayed, anew_in_place].concat();
        let open_still = System::new(Relay::default()).run(schedule).settle();
        for who in both {
            prop_assert_eq!(said(&open_still.model(who).stage).len(), writes);
        }

        // A device that refuses loses what nobody else holds when its page reloads, as its page says. So after a reload
        // each write is counted only where every device keeps and no page went while its device wrote. What any page holds
        // at the end, both read (`laws::converges`).
        let refuses = |happens: &_| matches!(happens, Move::Device(_, Keeping::Unkept(_)));
        let all_kept = !turns.iter().any(refuses);
        // A page that goes while its device writes can take with it what nobody else had yet.
        let (mut written, mut cut_short) = (BTreeMap::new(), BTreeSet::new());
        for happens in turns {
            if let Move::Open(who) | Move::Close(who) = happens
                && system.on_their_way().any(|it| it == Parcel::Keep(who))
            {
                cut_short.insert(who);
            }
            if let Move::Act(who, Action::Writes(..)) = happens
                && open(&system, who)
            {
                *written.entry(who).or_insert(0) += 1;
            }
            let hears = match happens {
                Move::Arrive(Parcel::Frame(who)) | Move::Again(Parcel::Frame(who)) => Some(who),
                _ => None,
            };
            let before = hears.filter(|who| open(&system, *who));
            let before = before.map(|who| (who, going(&system, who)));
            system = system.run([happens]);
            if let Some((who, before)) = before {
                prop_assert!(going(&system, who).is_subset(&before), "a mark came back");
            }
        }
        // The last writes of the turns land before the pages open again.
        let landed = both.map(|who| [(); 8].map(|()| Move::Arrive(Parcel::Keep(who))));
        let system = system.run(landed.into_iter().flatten()).run(anew);
        let posted = system.world().posted;
        let system = system.settle();
        let letters = system.world().posted - posted;
        prop_assert!(letters <= 12, "{} letters", letters);
        for who in both {
            for author in both {
                let written = written.get(&author).copied().unwrap_or(0);
                let read = written_by(&system, who, author).len();
                let whole = all_kept && !cut_short.contains(&author);
                prop_assert!(read <= written && (!whole || read == written), "{:?}: {} of {}", author, read, written);
            }
            prop_assert!(going(&system, who).is_empty());
        }
    }

    #[test]
    fn nothing_that_bo_writes_changes_what_is_read_as_adas(
        count in 1..5_u8,
        harms in prop::collection::vec(0..4_usize, 1..6),
    ) {
        let [mut ada, mut bo] = two();
        for second in 0..count {
            writes(&mut ada, &format!("mine {second}"), second.into());
        }
        let target = room(&ada).talk().sealed().unanswered.pop_first().expect("a message").0;
        let target = Hash::new(target).expect("a name");
        meet(&mut ada, &mut bo);
        let before = read(&ada);
        let prints = harms.iter().flat_map(|which| harm(*which, target)).collect();
        let place = Place { run: name_of(&genesis()), at: 0 };
        let (heard, both, more) = (BTreeMap::new(), BTreeSet::new(), BTreeSet::new());
        let report = Report::Begin { place, heard, both, more };
        let letter = exchange::Letter { report, prints }.sign(&secret("b"), people::ada().public());
        let letter = Thing::from(letter.print());
        for phone in [&mut ada, &mut bo] {
            hears(phone, vec![letter.clone()]);
        }
        meet(&mut ada, &mut bo);
        prop_assert!(room(&ada).talk().sealed().unanswered.is_empty());
        for phone in [&mut ada, &mut bo] {
            phone.apply();
            let mine: Vec<_> = read(phone).into_iter().filter(|it| it != "a lie").collect();
            prop_assert_eq!(&mine, &before);
        }
        prop_assert_eq!(read(&ada), read(&bo));
    }
}

/// Ada and bo have met, and each has had a message of the other. So a page has rows that a person can have in view from
/// the first move: from an empty talk a schedule seldom comes to that.
fn talked() -> Schedule {
    let said = |who, second, words| {
        let both = arrives(&[Who::Ada, Who::Bo], 4);
        [vec![Move::Act(who, Action::Writes(second, words))], both].concat()
    };
    [met(), said(Who::Ada, 2, "Hi"), said(Who::Bo, 40, "Tea?")].concat()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Nothing but their own move takes a row that a person has in view, or moves it. The two tests
    /// at the end of this file are orders that these strategies seldom draw.
    #[test]
    fn what_a_person_has_in_view_holds_still(turns in schedules(&[Who::Ada, Who::Bo], happens(), 40)) {
        laws::holds_still(System::new(Relay::default()).run(talked()), &turns);
    }
}

/// The messages of `author` on `who`'s page, each by its place in the talk.
fn written_by(system: &System<Relay>, who: Who, author: Who) -> BTreeSet<(Said, String)> {
    // A page that its device was barred to has no seat, and has read nothing.
    let Some(room) = system.model(who).stage.room() else {
        return BTreeSet::new();
    };
    let read = &room.talk().known().expect("the talk goes on").said.value;
    let key = author.key();
    let said = read
        .said
        .iter()
        .filter(|(place, _)| place.root == *key.public());
    said.map(|(place, words)| (place.clone(), words.as_str().to_owned()))
        .collect()
}

/// The two write, and what they write is on its way: to the relay, to the other page, and from a page to its device.
fn busy() -> impl Strategy<Value = Vec<Move<Who, Action, Happens>>> {
    let who = || prop::sample::select(&[Who::Ada, Who::Bo] as &'static [_]);
    let words = prop::sample::select(&["Hi", "Tea?", "At five"] as &'static [_]);
    let writes = (who(), 0..50_i64, words)
        .prop_map(|(who, second, words)| Move::Act(who, Action::Writes(second, words)));
    let one = prop_oneof![
        2 => writes,
        2 => who().prop_map(|who| Move::Arrive(Parcel::Request(who, 0))),
        1 => who().prop_map(|who| Move::Arrive(Parcel::Answer(who, 0))),
        3 => who().prop_map(|who| Move::Arrive(Parcel::Frame(who))),
        2 => who().prop_map(|who| Move::Arrive(Parcel::Keep(who))),
    ];
    prop::collection::vec(one, 0..40)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// A device keeps no place past a letter that it lacks: what a page had read of the other person, it reads when it
    /// opens again and the other person never comes back. The other laws judge what stands once both are back, and then
    /// the other program sends again what a page lacks.
    #[test]
    fn what_a_page_read_it_reads_with_the_other_gone(
        turns in busy(),
    ) {
        for (who, other) in [(Who::Ada, Who::Bo), (Who::Bo, Who::Ada)] {
            let system = System::new(Relay::default()).run(met()).run(turns.clone());
            if !open(&system, who) {
                continue;
            }
            let had = written_by(&system, who, other);
            let lost = std::iter::repeat_n(Move::Lose(Parcel::Keep(who)), 8);
            let alone = [Move::Close(other), Move::Close(who)]
                .into_iter()
                .chain(lost)
                .chain([Move::Back(who), Move::Device(who, Keeping::Kept), Move::Open(who)]);
            let after = system.run(alone).settle();
            let has = written_by(&after, who, other);
            prop_assert!(had.is_subset(&has), "{:?} had {:?} and has {:?}", who, had, has);
        }
    }
}

/// A letter fits in what the relay takes, however its words are printed.
#[test]
fn a_talk_that_fits_in_no_letter_crosses_in_many() {
    let [mut ada, mut bo] = two();
    for n in 0..30 {
        writes(&mut ada, &format!("{n}{}", "é".repeat(9_000)), n);
    }
    for letter in meet(&mut ada, &mut bo) {
        let bytes = letter.bytes().len();
        assert!(bytes < 200 << 10, "{bytes} bytes");
    }
    assert_eq!(read(&bo).len(), 30);
}

#[test]
fn a_message_that_fits_in_no_letter_is_no_message() {
    assert!(Words::try_from("é".repeat(10_000)).is_ok());
    assert_eq!(Words::try_from("é".repeat(10_001)), Err(Unfit::TooLong));
    assert_eq!(Words::try_from(" \n".to_owned()), Err(Unfit::Blank));
}

#[test]
fn a_clock_that_goes_back_keeps_my_messages_in_the_order_written() {
    let [mut ada, _] = two();
    for (text, second) in [("first", 9), ("second", 3), ("third", 9)] {
        writes(&mut ada, text, second);
    }
    assert_eq!(read(&ada), ["first", "second", "third"]);
}

/// The stored form of a message. A change of it is a change of every store that a person has.
#[test]
fn the_print_of_a_message_is_this() {
    let [mut talk, _] = two();
    writes(&mut talk, "  it's late\ngood night ", 1);
    opens(&mut talk);
    let letter = posts(&mut talk).remove(0);
    let prints = Letter::parse(letter.text().expect("a text"))
        .expect("a letter")
        .prints;
    let change = prints
        .iter()
        .find(|print| print.starts_with("Change("))
        .expect("a change");
    let key = format!("k{}", ada().public().as_str());
    let genesis = seal_hash(&Envelope::<Event>::Genesis(shared().genesis().clone())).to_hex();
    assert_eq!(
        change.replace(&key, "KEY").replace(&genesis, "GENESIS"),
        r#"Change(genesis='GENESIS', deps=(), event=Said(message='KEY-1000000', at=datetime(1970, 1, 1, 0, 0, 1), actor='KEY', text="it's late\ngood night"))"#
    );
}

/// `who` writes, and their device keeps the message, signs it, and keeps what it signed.
fn signed(who: Who, second: i64) -> Schedule {
    let keeps = std::iter::repeat_n(Move::Arrive(Parcel::Keep(who)), 3);
    [Move::Act(who, Action::Writes(second, "Hi"))]
        .into_iter()
        .chain(keeps)
        .collect()
}

#[test]
fn a_letter_that_brings_arrived_moves_no_row_in_view() {
    use people::world::names::*;
    let steps = [
        signed(Ada, 0),
        signed(Bo, 35),
        vec![Arrive(Request(Ada, 0)), Arrive(Request(Bo, 0))],
        signed(Ada, 0),
        vec![
            Arrive(Frame(Ada)),
            Arrive(Answer(Ada, 0)),
            Arrive(Request(Ada, 0)),
        ],
        vec![Look(Bo, 0..1), Arrive(Frame(Bo)), Arrive(Frame(Bo))],
    ];
    laws::holds_still(System::new(Relay::default()).run(met()), &steps.concat());
}

#[test]
fn rows_that_a_person_was_not_told_of_are_not_held_as_in_view() {
    use people::world::names::*;
    let steps = [
        signed(Ada, 33),
        signed(Bo, 0),
        signed(Bo, 0),
        signed(Bo, 0),
        vec![Arrive(Request(Bo, 0)), Arrive(Answer(Bo, 0))],
        signed(Bo, 0),
        vec![Arrive(Frame(Ada)), Look(Ada, 0..2), Arrive(Request(Bo, 0))],
        vec![Arrive(Answer(Bo, 0)), Arrive(Frame(Ada)), Look(Ada, 2..4)],
        vec![Arrive(Request(Bo, 0)), Arrive(Frame(Ada))],
    ];
    laws::holds_still(System::new(Relay::default()).run(met()), &steps.concat());
}
