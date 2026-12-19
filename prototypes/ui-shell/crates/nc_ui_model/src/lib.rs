//! Toolkit-free view-models for the Nodecraft UI prototype.
//!
//! PROTOTYPE ONLY. The real engine (roadmap R-005/R-006) does not exist yet.
//! [`scene::PrototypeScene`] stands in for it: it applies [`scene::SceneCommand`]
//! values with undo and redo so the shell can demonstrate the intended
//! "UI emits commands, engine owns the data" flow. It is not a document model.

#![forbid(unsafe_code)]

pub mod i18n;
pub mod paint;
pub mod path;
pub mod scene;
pub mod selection;
pub mod timeline;
pub mod tools;
pub mod workspace;
