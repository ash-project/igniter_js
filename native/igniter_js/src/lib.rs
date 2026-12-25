// SPDX-FileCopyrightText: 2024 Shahryar Tavakkoli
// SPDX-FileCopyrightText: 2024 igniter_js contributors <https://github.com/ash-project/igniter_js/graphs.contributors>
//
// SPDX-License-Identifier: MIT

pub mod atoms;
pub mod helpers;
pub mod stack;
pub mod parsers {
    pub mod css;
    pub mod javascript;
}

rustler::init!("Elixir.IgniterJs.Native");
