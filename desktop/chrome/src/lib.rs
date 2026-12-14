//! The pictures the eQuanticOS compositor draws on the CPU: shapes painted by coverage, text, and the
//! titlebar that frames a window.
//!
//! Everything here is plain memory, so it is tested on the build machine. The compositor uploads a
//! picture once and draws it like any other.

pub mod bar;
pub mod picture;
pub mod text;

pub use picture::{Colour, Picture};
pub use text::Text;
