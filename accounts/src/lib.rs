//! The accounts of the players of Ferrumland: the service that the game asks,
//! and the page where people create and manage them.
//!
//! The protocol, and the design of the service, come from the auth server of
//! Veloren: <https://gitlab.com/veloren/auth>.
#![forbid(unsafe_code)]

pub mod dates;
mod error;
pub mod limits;
mod names;
mod page;
pub mod secret;
pub mod service;
pub mod store;
mod texts;
pub mod web;
