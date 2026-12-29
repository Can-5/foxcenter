//! What FoxCenter knows and does, without any screen: it never prints and never asks.
//! The caller shows a [`Plan`], collects the user's [`Approval`] and hands both to [`Engine::apply`].

mod catalog;
mod distro;
mod engine;
mod error;
mod method;
mod records;
mod runner;
#[cfg(feature = "testing")]
pub mod testing;

pub use catalog::{Catalog, CatalogProblem, Item};
pub use distro::Distro;
pub use engine::{Action, Approval, Engine, Mode, Outcome, Plan};
pub use error::Error;
pub use method::Method;
pub use records::{Record, Records};
pub use runner::{Cmd, Reply, Runner, SystemRunner};
