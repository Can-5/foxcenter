//! What FoxCenter knows and does, without any screen: it never prints and never asks.
//! The caller shows a [`Plan`], collects the user's [`Approval`] and hands both to [`Engine::apply`].

mod catalog;
mod distro;
mod dotfiles;
mod engine;
mod error;
mod hardware;
mod managers;
mod method;
mod modules;
mod records;
mod runner;
mod steps;
#[cfg(feature = "testing")]
pub mod testing;
mod update;

pub use catalog::{CATEGORIES, Catalog, CatalogProblem, Filter, Item};
pub use distro::Distro;
pub use dotfiles::{Change, DotFile, Dotfiles, Scan, Source};
pub use engine::{Action, Approval, Engine, Mode, Outcome, Plan};
pub use error::Error;
pub use hardware::Hardware;
pub use method::Method;
pub use modules::{Module, Offer};
pub use records::{Record, Records};
pub use runner::{Cmd, Reply, Runner, SystemRunner};
pub use steps::{Step, StepState};
pub use update::Updates;
