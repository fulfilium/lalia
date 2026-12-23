//! A talk between two people. Each one's program holds the whole of it, works with no network, and trusts nobody in
//! the middle.

pub mod chat;
pub mod flags;
pub mod key;
pub mod letter;
pub mod meeting;
pub mod said;
pub mod talk;
mod view;

#[cfg(target_arch = "wasm32")]
viewtree::export_element!(TalkPage = chat::Chat);

/// The public key of a secret one, for a page that gives each of its two programs its own secret and not the other's.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn public_key(secret: &str) -> Result<String, wasm_bindgen::JsError> {
    let secret = prodrome::sign::Secret::new(secret);
    secret
        .map(|secret| secret.public().as_str().to_owned())
        .map_err(|_| wasm_bindgen::JsError::new("a secret key is 64 hexadecimal digits"))
}
