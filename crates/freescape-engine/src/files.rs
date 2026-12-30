//! The files of the original game, by name (`CMEDF`, `CMLE`, `CME.EXE`, `CME.DAT`). They are never
//! part of the program: the player has them.

/// One file, or None when it is not there.
#[cfg(not(target_family = "wasm"))]
pub fn read(name: &str) -> Option<Vec<u8>> {
    std::fs::read(dir().join(name)).ok()
}

/// Where the files are, so that a deployed program does not depend on where it was built:
/// `data` next to it, then `tests/data` of the checkout it was built in.
#[cfg(not(target_family = "wasm"))]
fn dir() -> std::path::PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
        && let Some(found) = [dir.join("data"), dir.join("../../tests/data")]
            .into_iter()
            .find(|d| d.join("CMEDF").exists())
    {
        return found;
    }
    let of_checkout = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data");
    of_checkout.canonicalize().unwrap_or(of_checkout)
}

/// In a browser the page (web/boot.js) puts them in `window.castleFiles` before it starts the game.
#[cfg(target_family = "wasm")]
pub fn read(name: &str) -> Option<Vec<u8>> {
    use wasm_bindgen::{JsCast, JsValue};
    let of = |object: &JsValue, key: &str| js_sys::Reflect::get(object, &key.into()).ok();
    let file = of(&of(&js_sys::global(), "castleFiles")?, name)?;
    Some(file.dyn_into::<js_sys::Uint8Array>().ok()?.to_vec())
}
