// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which files of a bundle can be imported, bringing them in, removing the
//! bundle, and all of it in the background.

#![cfg(unix)]

mod bringing;
mod finding;
mod kit;
mod removing;
mod working;
