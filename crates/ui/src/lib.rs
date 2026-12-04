//! `ui`: shared TUI design framework. Tokens in `theme`, chrome in `pane`,
//! screen splitting in `layout`. Tools draw through these and never compute
//! their own borders, colors or gaps.

pub mod anim;
pub mod ansi;
pub mod bigtext;
pub mod clipboard;
pub mod components;
pub mod config;
pub mod dim;
pub mod exit;
pub mod highlight;
pub mod icons;
pub mod job;
pub mod keys;
pub mod layout;
pub mod logging;
pub mod multi;
pub mod nav;
pub mod pill;
pub mod popup;
pub mod prompt;
pub mod recent;
pub mod scroll;
pub mod subject;
pub mod symbol;
pub mod tabs;
pub mod text;
pub mod theme;
pub mod time;
pub mod tree;
pub mod watch;

pub use components::pane::Pane;
pub use components::{Component, Context};
pub use theme::{Theme, mix};
