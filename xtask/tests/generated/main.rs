//! What the checks of a generated project must refuse. Each test breaks one
//! rule in a project `cargo xtask combinations` has created and installed.

mod broken;
mod deployment;
mod desktop;
mod mobile;
mod service;
mod tenancy;
mod web;
mod workspace;
