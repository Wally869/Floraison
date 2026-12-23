//! Inflorescences: arrangements of flowers on a branched stem
//! (Ijiri et al. 2005, sections 4.2 and 5.2, figure 13).
//!
//! `tree` adds woody plants that carry these inflorescences
//! (space colonization, Runions et al. 2007).
//!
//! [`layout`] converts the parameters to stems, flower sites and foliage.
//! [`assemble`] converts that layout to one mesh.

mod assemble;
mod foliage;
mod layout;
mod params;
mod spacing;
mod tree;

pub use assemble::assemble;
pub use layout::{layout, Layout, Site, Stem};
pub use params::{InflorescenceParams, LeafParams, Pattern, RingParams};
pub use spacing::Blooms;
pub use tree::{Crown, TreeParams};
