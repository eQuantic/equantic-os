//! The pictures the eQuanticOS compositor draws on the CPU: shapes and paths painted by coverage,
//! text, the eQuantic symbol, the titlebar that frames a window, the top bar, and the model of a
//! window's shadow.
//!
//! Everything here is plain memory, so it is tested on the build machine. The compositor uploads a
//! picture once and draws it like any other.

pub mod bar;
pub mod elevation;
pub mod path;
pub mod picture;
pub mod symbol;
pub mod text;
pub mod topbar;

pub use picture::{Colour, Picture};
pub use text::Text;
