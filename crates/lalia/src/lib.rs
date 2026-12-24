//! A talk between two people. Each one's program holds the whole of it, works with no network, and trusts nobody in
//! the middle.

pub mod app;
pub mod chat;
pub mod device;
pub mod flags;
pub mod key;
pub mod letter;
pub mod meeting;
pub mod said;
pub mod talk;
mod view;

#[cfg(target_arch = "wasm32")]
viewtree::export_element!(LaliaPage = app::Lalia);
