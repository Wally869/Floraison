//! Generators for the organs of a flower and for the flower itself.
//!
//! The structure (floral diagram) is separate from the geometry (organ shape),
//! as in Ijiri et al. 2005. See [`diagram`] and [`flower`].

pub mod diagram;
pub mod flower;
mod inner;
pub mod petal;
pub mod pistil;
pub mod receptacle;
mod stack;
pub mod stamen;
pub mod tube;

pub use diagram::{Arrangement, FloralDiagram, Whorl};
pub use flower::FlowerParams;
pub use petal::PetalParams;
pub use pistil::PistilParams;
pub use receptacle::ReceptacleParams;
pub use stamen::StamenParams;
pub use tube::TubeParams;
