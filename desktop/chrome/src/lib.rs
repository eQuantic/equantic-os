//! The pictures the eQuanticOS compositor draws on the CPU: shapes and paths painted by coverage,
//! text, the eQuantic symbol, the titlebar that frames a window, the top bar, the dock, the model of
//! a window's shadow, where a window is resized from, with the pointers it shows there, where a
//! dragged window snaps, with its preview, the snap assist's card, and the glass under the shell's
//! surfaces: their materials, fills and rims, and the window menu.
//!
//! Everything here is plain memory, so it is tested on the build machine. The compositor uploads a
//! picture once and draws it like any other.

pub mod assist;
pub mod bar;
pub mod dock;
pub mod elevation;
pub mod glass;
pub mod grip;
pub mod menu;
pub mod path;
pub mod picture;
pub mod pointer;
pub mod snap;
pub mod symbol;
pub mod text;
pub mod topbar;

pub use picture::{Colour, Picture};
pub use text::Text;
