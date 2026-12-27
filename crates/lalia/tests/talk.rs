//! The laws of a talk, over a relay and people that behave badly.

use std::collections::BTreeSet;

use lalia::key::Key;
use lalia::said::{Event, Says, Unfit, Words};
use prodrome::change::mk_change;
use prodrome::event::{Actor, Envelope, Hash, canonical_envelope, seal_hash};
use prodrome::exchange::{self, Report, SignedReport};
use prodrome::fpl::datetime_of;
use prodrome::sign::{KeyAdded, Secret, mk_key_revoked};
use proptest::prelude::*;
use prosopon::Thing;

mod people;
use people::{
    Phone, ada, bo, genesis, hears, meet, opens, posts, room, said, shared, two, words, writes,
};

type Letter = exchange::Letter<SignedReport>;

/// What happens while the relay is bad.
#[derive(Clone, Debug)]
enum Turn {
    Say {
        who: usize,
        second: i64,
    },
    /// The line of one phone opens, and it tells the other what it holds.
    Open {
        who: usize,
    },
    /// One letter under way arrives. It may stay under way, to arrive again, and it may arrive with prints cut out or
    /// cut short.
    Arrive {
        which: prop::sample::Index,
        stays: bool,
        cut: Vec<prop::sample::Index>,
        short: bool,
    },
    Lose {
        which: prop::sample::Index,
    },
}

fn turn() -> impl Strategy<Value = Turn> {
    let which = any::<prop::sample::Index>;
    prop_oneof![
        3 => (0..2_usize, 0..50_i64).prop_map(|(who, second)| Turn::Say { who, second }),
        2 => (0..2_usize).prop_map(|who| Turn::Open { who }),
        4 => (which(), any::<bool>(), prop::collection::vec(which(), 0..3), any::<bool>())
            .prop_map(|(which, stays, cut, short)| Turn::Arrive { which, stays, cut, short }),
        1 => which().prop_map(|which| Turn::Lose { which }),
    ]
}

/// `letter` without the prints at `cut`, or with those cut short.
fn torn(letter: &Thing, cut: &[prop::sample::Index], short: bool) -> Thing {
    let mut letter = Letter::parse(letter.text().expect("a text")).expect("a letter");
    for index in cut {
        if !letter.prints.is_empty() {
            let print = index.index(letter.prints.len());
            let whole = letter.prints.swap_remove(print);
            if short {
                letter.prints.push(whole[..whole.len() / 2].to_owned());
            }
        }
    }
    letter.print().into()
}

/// Plays the turns, and answers how many messages were written.
fn play(phones: &mut [Phone; 2], turns: Vec<Turn>) -> usize {
    let mut under_way: Vec<(usize, Thing)> = Vec::new();
    let mut written = 0;
    for turn in turns {
        match turn {
            Turn::Say { who, second } => {
                written += 1;
                writes(&mut phones[who], &format!("message {written}"), second);
            }
            Turn::Open { who } => opens(&mut phones[who]),
            Turn::Arrive {
                which,
                stays,
                cut,
                short,
            } if !under_way.is_empty() => {
                let which = which.index(under_way.len());
                let (to, letter) = under_way[which].clone();
                if !stays {
                    under_way.swap_remove(which);
                }
                let before = room(&phones[to]).talk().unanswered();
                hears(&mut phones[to], vec![torn(&letter, &cut, short)]);
                let after = room(&phones[to]).talk().unanswered();
                assert!(after.is_subset(&before), "a mark went away");
            }
            Turn::Lose { which } if !under_way.is_empty() => {
                under_way.swap_remove(which.index(under_way.len()));
            }
            Turn::Arrive { .. } | Turn::Lose { .. } => {}
        }
        for (who, phone) in phones.iter_mut().enumerate() {
            under_way.extend(posts(phone).into_iter().map(|letter| (1 - who, letter)));
        }
    }
    written
}

fn read(phone: &Phone) -> Vec<String> {
    said(&phone.model().stage)
}

/// What bo can write to harm ada, each signed by bo's own key.
fn harm(which: usize, target: Hash) -> Vec<String> {
    let genesis = seal_hash(&Envelope::<Event>::Genesis(genesis()));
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
    let signature = Envelope::<Event>::Signed(bo().sign(&seal_hash(&object)));
    vec![canonical_envelope(&object), canonical_envelope(&signature)]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn both_read_the_same_talk_after_they_connect_once(turns in prop::collection::vec(turn(), 0..30)) {
        let mut phones = two();
        let written = play(&mut phones, turns);
        let [ada, bo] = &mut phones;
        let letters = meet(ada, bo);
        prop_assert!(letters.len() <= 8, "{} letters", letters.len());
        for phone in [ada, bo] {
            phone.apply();
            prop_assert_eq!(read(phone).len(), written);
            prop_assert!(room(phone).talk().unanswered().is_empty());
        }
        prop_assert_eq!(read(&phones[0]), read(&phones[1]));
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
        let target = room(&ada).talk().unanswered().pop_first().expect("a message").0;
        let target = Hash::new(target).expect("a name");
        meet(&mut ada, &mut bo);
        let before = read(&ada);
        let prints = harms.iter().flat_map(|which| harm(*which, target)).collect();
        let report = Report::Begin { both: BTreeSet::new(), more: BTreeSet::new() };
        let secret = Secret::new(&"b".repeat(64)).expect("64 digits");
        let letter = exchange::Letter { report, prints }.sign(&secret, people::ada().public());
        let letter = Thing::from(letter.print());
        for phone in [&mut ada, &mut bo] {
            hears(phone, vec![letter.clone()]);
        }
        meet(&mut ada, &mut bo);
        prop_assert!(room(&ada).talk().unanswered().is_empty());
        for phone in [&mut ada, &mut bo] {
            phone.apply();
            let mine: Vec<_> = read(phone).into_iter().filter(|it| it != "a lie").collect();
            prop_assert_eq!(&mine, &before);
        }
        prop_assert_eq!(read(&ada), read(&bo));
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
