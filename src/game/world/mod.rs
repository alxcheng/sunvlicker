//! The world map system: area types (forest, dungeon floor, room, stairwell,
//! elevator), each with its own structures and generator, all built on one
//! 3/4-view cell model with portals between maps. Maps are generated from
//! their id, so sub-maps behind doors cost nothing until entered.
//! Spec: docs/spec/world.md. Design: docs/design/traversal.md.

pub mod dungeon;
pub mod forest;
pub mod map;
pub mod rng;
pub mod rooms;
pub mod shape;
pub mod town;
pub mod validate;
#[allow(clippy::module_inception)]
pub mod world;

#[cfg(test)]
mod tests;
