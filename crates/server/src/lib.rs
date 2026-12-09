pub mod accent;
pub mod accounts;
mod app;
pub mod config;
mod console;
pub mod dropboxes;
pub mod http;
pub mod locale;
pub mod mail;
pub mod models;
mod oidc;
pub mod routes;
pub mod services;
pub mod shares;
pub mod sign_in;
pub mod testing;
pub mod titles;

pub use app::{configure, create};
