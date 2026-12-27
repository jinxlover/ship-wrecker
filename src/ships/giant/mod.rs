//! Ships of 200 metres and more. The kit makes hulls and decks from plans; each giant has a file of its own.
mod casing;
mod craft;
mod kit;
mod outside;
mod passage;
mod vigil;
mod voyage;
pub use vigil::build as vigil;
pub use vigil::{map, place};
