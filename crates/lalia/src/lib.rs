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

/// The picture of `link` as a code for a camera, in SVG, with the empty edge that a camera needs.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn code(link: &str) -> Result<String, wasm_bindgen::JsError> {
    use qrcodegen::{QrCode, QrCodeEcc};
    const EDGE: i32 = 4;
    let code = QrCode::encode_text(link, QrCodeEcc::Medium)
        .map_err(|_| wasm_bindgen::JsError::new("the link is too long for a code"))?;
    let cells = (0..code.size()).flat_map(|y| (0..code.size()).map(move |x| (x, y)));
    let dark = cells.filter(|(x, y)| code.get_module(*x, *y));
    let path: String = dark
        .map(|(x, y)| format!("M{} {}h1v1h-1z", x + EDGE, y + EDGE))
        .collect();
    let side = code.size() + 2 * EDGE;
    Ok(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}" shape-rendering="crispEdges"><path fill="white" d="M0 0h{side}v{side}H0z"/><path d="{path}"/></svg>"#
    ))
}
