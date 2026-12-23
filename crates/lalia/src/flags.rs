//! What a page starts with, read once.

use chrono::FixedOffset;
use prodrome::genesis::mk_genesis;
use prodrome::sign::{PublicKey, Secret};
use prodrome_json::{At, FromJson, Refused};

use crate::talk::Talk;

/// A talk with nothing said, and where its person's clock stands.
pub struct Flags {
    pub talk: Talk,
    pub zone: FixedOffset,
}

/// The flags as the page prints them: `zone` is in minutes east of UTC.
#[derive(FromJson)]
struct Wire {
    nonce: String,
    secret: String,
    them: String,
    zone: i32,
}

impl FromJson for Flags {
    /// A refusal names the field and never its text, which may be a secret.
    fn read(at: At<'_>) -> Result<Self, Refused> {
        let wire = Wire::read(at)?;
        let bad = |field: &str| Refused::message(&format!("the page's {field} cannot be read"));
        let genesis = mk_genesis("", &wire.nonce).map_err(|_| bad("nonce"))?;
        let me = Secret::new(&wire.secret).map_err(|_| bad("secret"))?;
        let them = PublicKey::new(wire.them).map_err(|_| bad("them"))?;
        let talk = Talk::enter(genesis, me, them).map_err(|_| bad("talk"))?;
        let zone = wire.zone.checked_mul(60).and_then(FixedOffset::east_opt);
        Ok(Self {
            talk,
            zone: zone.ok_or_else(|| bad("zone"))?,
        })
    }
}
