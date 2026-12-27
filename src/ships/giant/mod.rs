//! Ships of 200 metres and more. The kit makes hulls and decks from plans; each giant has a file of its own.
mod kit;
mod pilgrimage;
mod voyage;
pub use pilgrimage::build as pilgrimage;
pub use pilgrimage::{map, place};
