// SPDX-FileCopyrightText: 2024 Shahryar Tavakkoli
// SPDX-FileCopyrightText: 2024 igniter_js contributors <https://github.com/ash-project/igniter_js/graphs.contributors>
//
// SPDX-License-Identifier: MIT

use crate::atoms;
use crate::helpers::encode_response;
use crate::parsers::javascript::dialect::Dialect;
use crate::parsers::javascript::formatter::*;

use crate::stack::with_stack;
use rustler::{Env, NifResult, Term};

#[rustler::nif]
pub fn format_js_nif(env: Env, file_content: String, dialect: String) -> NifResult<Term> {
    let fn_atom = atoms::format_js_nif();

    let (status, result) = match Dialect::from_name(&dialect)
        .and_then(|dialect| with_stack(&[&file_content], || format_as(&file_content, dialect)))
    {
        Ok(updated_code) => (atoms::ok(), updated_code),
        Err(error_msg) => (atoms::error(), error_msg),
    };

    encode_response(env, status, fn_atom, result)
}

#[rustler::nif]
pub fn is_js_formatted_nif(env: Env, file_content: String, dialect: String) -> NifResult<Term> {
    let fn_atom = atoms::is_js_formatted_nif();

    let (status, result) = match Dialect::from_name(&dialect) {
        Err(_) => (atoms::error(), false),
        Ok(dialect) => {
            match with_stack(&[&file_content], || is_formatted_as(&file_content, dialect)) {
                Ok(true) => (atoms::ok(), true),
                _ => (atoms::error(), false),
            }
        }
    };

    encode_response(env, status, fn_atom, result)
}
