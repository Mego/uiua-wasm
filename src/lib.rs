mod utils;

use itertools::Itertools;
use uiua::Uiua;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run(code: &str) -> Result<String, String> {
    let mut uiua = Uiua::with_safe_sys();
    uiua.run_str(code).map_err(|e| e.report().to_string())?;
    Ok(uiua.stack().iter().map(|v| v.to_string()).join("\n"))
}
