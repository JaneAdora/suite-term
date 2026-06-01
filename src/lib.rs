//! Shared TUI primitives for the dashboard widget suite: clipboard (OSC 52 +
//! wl-copy), shell quoting, and a terminal-restoring panic hook. Each is
//! feature-gated so a consumer pulls only what it uses.
pub mod quote;

#[cfg(feature = "clipboard")]
pub mod clipboard;

#[cfg(feature = "panic-hook")]
pub mod panic;
