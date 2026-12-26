//! PullPatrol without its window: GitHub, local clones, warning signs, reviewers, triage and claimed issues.

pub mod agent;
pub mod diff;
pub mod gh;
pub mod media;
pub mod mirror;
pub mod patrol;
pub mod post;
pub mod proc;
pub mod review;
pub mod rules;
pub mod store;
pub mod triage;
pub mod tripwire;
pub mod work;

pub use ghost_core;
pub use patrol::{News, Patrol};
