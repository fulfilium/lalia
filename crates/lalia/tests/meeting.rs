//! How two people meet, and who can take whose place.

use lalia::key::Key;
use lalia::meeting::{Link, Numbers};
use prodrome::genesis::{Genesis, mk_genesis};
use proptest::prelude::*;

fn genesis() -> Genesis {
    mk_genesis("", &"0".repeat(32)).expect("a nonce")
}

fn ada() -> Key {
    Key::read("a".repeat(64)).expect("64 digits")
}

fn bo() -> Key {
    Key::read("b".repeat(64)).expect("64 digits")
}

/// Digits that a person typed with other marks between them are the same numbers.
#[test]
fn the_numbers_are_these() {
    let numbers = Numbers::of(&genesis(), ada().public(), bo().public());
    let said = numbers.to_string();
    assert_eq!(said, "8977 3162 8782 2634");
    assert_eq!(Numbers::read(&said.replace(' ', "-")), Some(numbers));
    assert_eq!(Numbers::read(&said[..18]), None);
}

proptest! {
    #[test]
    fn a_link_reads_as_what_was_shown(cut in 0..104_usize, noise in ".*", invites in any::<bool>()) {
        let (genesis, root) = (genesis(), bo().public().clone());
        let link = if invites { Link::Invite { genesis, inviter: root } } else { Link::Answer { genesis, answerer: root } };
        let text = link.to_string();
        prop_assert_eq!(Link::read(&text), Ok(link));
        prop_assert!(Link::read(&text[..cut]).is_err());
        prop_assert!(Link::read(&noise).is_err());
    }
}
