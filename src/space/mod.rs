//! Space quantities: length, area, volume, and angles.
//!
//! - [`Length`] - distance
//! - [`Area`] - length squared
//! - [`Volume`] - length cubed
//! - [`Angle`] - plane angle
//! - [`SolidAngle`] - solid angle
//!
//! # Example
//!
//! ```rust
//! use rquants::prelude::*;
//!
//! // Create length quantities
//! let width = Length::meters(10.0);
//! let height = Length::meters(5.0);
//!
//! // Multiply lengths to get area
//! let area = width * height;
//! assert_eq!(area.to_square_meters(), 50.0);
//! ```

pub mod angle;
pub mod area;
pub mod length;
pub mod solid_angle;
pub mod volume;

pub use angle::{Angle, AngleConversions, AngleUnit};
pub use area::{Area, AreaConversions, AreaUnit};
pub use length::{Length, LengthConversions, LengthUnit};
pub use solid_angle::{SolidAngle, SolidAngleConversions, SolidAngleUnit};
pub use volume::{Volume, VolumeConversions, VolumeUnit};
