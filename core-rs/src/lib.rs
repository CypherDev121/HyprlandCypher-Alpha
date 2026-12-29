//! HyprlandCypher core library: configuration, i18n, themes, IPC, tiling,
//! Windows integration, metrics and the local HTTP/SSE bridge used by the UI
//! and the companion CLI.

pub mod client;
pub mod config;
pub mod hotkeys;
pub mod i18n;
pub mod ipc;
pub mod launcher;
pub mod metrics;
pub mod paths;
pub mod sanitize;
pub mod server;
pub mod state;
pub mod theme;
pub mod tiling;
pub mod types;
pub mod win;
pub mod audio;

pub use types::VERSION;
