//! Triggering a browser file download for the edited save.

/// Offers `bytes` as a download named `filename`. WebAssembly only; on other
/// targets this is a no-op.
#[cfg(target_arch = "wasm32")]
pub fn trigger(filename: &str, bytes: &[u8]) {
    use eframe::wasm_bindgen::JsCast as _;
    use eframe::wasm_bindgen::JsValue;

    let run = || -> Result<(), JsValue> {
        let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
        let document = window
            .document()
            .ok_or_else(|| JsValue::from_str("no document"))?;

        let array = js_sys::Array::new();
        array.push(&js_sys::Uint8Array::from(bytes));
        let blob = web_sys::Blob::new_with_u8_array_sequence(&array)?;

        let url = web_sys::Url::create_object_url_with_blob(&blob)?;
        let anchor = document
            .create_element("a")?
            .dyn_into::<web_sys::HtmlAnchorElement>()
            .map_err(|_| JsValue::from_str("anchor cast failed"))?;
        anchor.set_href(&url);
        anchor.set_download(filename);
        anchor.click();
        web_sys::Url::revoke_object_url(&url)?;
        Ok(())
    };

    if let Err(err) = run() {
        log::error!("download failed: {err:?}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn trigger(_filename: &str, _bytes: &[u8]) {}
