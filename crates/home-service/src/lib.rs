//! The home service: `spectra-home serve` connects to Home Assistant
//! (port `provider`, adapter `homeassistant`), finds the room this computer
//! is in (`discovery`), keeps it live, publishes it to clients over its
//! socket (`service`), acts on it (`actions`) and lets Spectra's modes drive
//! it (`react`). The CLI is `cli`.

pub mod accounts;
pub mod actions;
pub mod cli;
pub mod dashboards;
pub mod discovery;
pub mod homeassistant;
pub mod provider;
pub mod react;
pub mod run;
pub mod service;
pub mod view;

pub use provider::HomeProvider;
