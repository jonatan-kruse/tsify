#![allow(deprecated)]

use serde::{Deserialize, Serialize};
use tsify::Tsify;
use wasm_bindgen::prelude::*;

/// The colour of a kit.
#[derive(Tsify, Serialize, Deserialize)]
#[tsify(value_enum, into_wasm_abi, from_wasm_abi)]
#[serde(rename_all = "snake_case")]
pub enum KitColor {
    /// Worn at home.
    Red,
    DarkBlue,
}

#[derive(Tsify, Serialize, Deserialize)]
#[tsify(value_enum)]
pub enum NeverCrossesTheBoundary {
    Only,
}

#[wasm_bindgen]
pub fn away_color(home: KitColor) -> KitColor {
    match home {
        KitColor::Red => KitColor::DarkBlue,
        KitColor::DarkBlue => KitColor::Red,
    }
}
