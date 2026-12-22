//! Inflorescences: arrangements of flowers on a branched stem
//! (Ijiri et al. 2005, sections 4.2 and 5.2, figure 13).
//!
//! [`layout`] converts the parameters to stems, flower sites and foliage.
//! [`assemble`] converts that layout to one mesh.

mod assemble;
mod layout;
mod params;

pub use assemble::assemble;
pub use layout::{layout, Layout, Site, Stem};
pub use params::{InflorescenceParams, LeafParams, Pattern};
