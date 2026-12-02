//! What clients see: the room's entities trimmed for the shell
//! (`entity`), sorted into sections with the headline facts, and the whole
//! `state.home` (`info`).

mod entity;
mod fold;
mod info;
mod room;

pub use entity::entity;
pub use fold::clutter;
pub use info::{Conn, info, sorted};
pub use room::{fact_of, house, person, room};

#[cfg(test)]
mod tests;
