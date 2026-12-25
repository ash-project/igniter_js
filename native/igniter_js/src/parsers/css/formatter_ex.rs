// SPDX-FileCopyrightText: 2024 Shahryar Tavakkoli
// SPDX-FileCopyrightText: 2024 igniter_js contributors <https://github.com/ash-project/igniter_js/graphs.contributors>
//
// SPDX-License-Identifier: MIT

use crate::atoms;
use crate::helpers::encode_response;
use crate::parsers::css::formatter::*;

use crate::stack::with_stack;
use rustler::{Env, NifResult, Term};

#[rustler::nif]
pub fn format_css_nif(env: Env, file_content: String) -> NifResult<Term> {
    let fn_atom = atoms::format_css_nif();
    let (status, result) = match with_stack(&[&file_content], || format(&file_content)) {
        Ok(updated_code) => (atoms::ok(), updated_code),
        Err(error_msg) => (atoms::error(), error_msg),
    };

    encode_response(env, status, fn_atom, result)
}

#[rustler::nif]
pub fn is_css_formatted_nif(env: Env, file_content: String) -> NifResult<Term> {
    let fn_atom = atoms::is_css_formatted_nif();
    let (status, result) = match with_stack(&[&file_content], || is_formatted(&file_content)) {
        Ok(true) => (atoms::ok(), true),
        _ => (atoms::error(), false),
    };

    encode_response(env, status, fn_atom, result)
}
