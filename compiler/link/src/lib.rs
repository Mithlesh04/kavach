// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Linking an object file with the run-time library into an executable
//! or a shared library, with an app's resources, and app bundles. Both
//! backends link through this crate (decision 0164).

pub mod app_info;
pub mod bundle;
mod c_compile;
mod c_files;
mod hardening;
mod link;
pub mod opens;
pub mod resources;
mod symbols;

pub use app_info::AppInfo;
pub use c_files::{CFiles, bundled_libraries, set_c_files, shared_library};
#[cfg(windows)]
pub use link::msvc_tool;
pub use link::{Exe, build_folder, link, link_library, set_build_root};
pub use opens::FileType;
