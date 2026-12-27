//! What the installer's two programs share: the page, an ordinary user's, and the worker, which is root's.

#![forbid(unsafe_code)]

#[cfg(feature = "page")]
pub mod asks;
pub mod work;
