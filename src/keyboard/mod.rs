//! Where every character sits on the keyboard, and which finger types it.

pub mod accents;
mod finger;
mod layout;
mod physical;

pub use finger::Finger;
pub use layout::{Layout, Press, SPACE_ROW};
