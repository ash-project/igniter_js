// SPDX-FileCopyrightText: 2024 igniter_js contributors <https://github.com/ash-project/igniter_js/graphs.contributors>
//
// SPDX-License-Identifier: MIT

//! A stack that fits the source.
//!
//! The parsers, their trees and the walks over them all recurse, once for each level a source
//! nests, and a chain such as `a + b + c` or `a.b.c` is a nest too. How deep that is cannot be told
//! before the source is parsed.
//!
//! What can be told is the most it could be: one level for each bracket that opens and one, smaller,
//! for each other mark or space between words. So every call runs on a thread of its own with room
//! for that. The memory is only reserved: the system hands out a page when it is touched.

/// Room for the call itself, whatever the source.
const BASE: usize = 2 * 1024 * 1024;

/// Room for one open bracket. The costliest one measured, a nested object, takes about 3.8 KiB in a
/// release build of Biome 0.7.3.
const PER_BRACKET: usize = 8 * 1024;

/// Room for one link of a chain (`a + b`, `a.b`, `a ? b : c`). The costliest one measured, a label
/// before another (`a: b: c`), takes about 1.5 KiB.
const PER_LINK: usize = 2 * 1024;

/// A debug build's frames are several times as large.
const SCALE: usize = if cfg!(debug_assertions) { 8 } else { 1 };

/// The stack `source` can need, counted in one pass that knows no JavaScript: a bracket in a string
/// or a comment counts too, so nothing can hide one. A space counts after a word only, as any other
/// one stands beside a mark that counted, and so does a character outside ASCII, which may be a
/// space.
fn needed(source: &str) -> usize {
    let is_word = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$');
    let (size, _) = source
        .bytes()
        .fold((0, false), |(size, after_word): (usize, bool), byte| {
            let more = match byte {
                b'{' | b'(' | b'[' | b'<' => PER_BRACKET * SCALE,
                0x80..0xC0 => 0,
                _ if is_word(byte) => 0,
                _ if byte.is_ascii_whitespace() && !after_word => 0,
                _ => PER_LINK * SCALE,
            };
            (size.saturating_add(more), is_word(byte))
        });
    size
}

/// Run `work`, which parses `sources`, on a thread whose stack fits them.
///
/// A system that cannot give that much answers with an error, and so does a panic in `work`.
pub fn with_stack<T: Send, E: ToString + Send>(
    sources: &[&str],
    work: impl FnOnce() -> Result<T, E> + Send,
) -> Result<T, String> {
    let size = sources
        .iter()
        .fold(BASE, |size, source| size.saturating_add(needed(source)));

    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("igniter_js".to_string())
            .stack_size(size.min(isize::MAX as usize))
            .spawn_scoped(scope, work)
            .map_err(|_| "this source is too large to be read safely".to_string())?
            .join()
            .map_err(|_| "the source could not be read".to_string())?
            .map_err(|error| error.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(brackets: usize, links: usize) -> usize {
        (brackets * PER_BRACKET + links * PER_LINK) * SCALE
    }

    #[test]
    fn a_bracket_counts_wherever_it_is_written() {
        assert_eq!(needed("f({})"), room(2, 2));
        assert_eq!(needed("/*[*/"), room(1, 4));
    }

    #[test]
    fn a_space_counts_between_words_only() {
        assert_eq!(needed("typeof a"), room(0, 1));
        assert_eq!(needed("a + b"), room(0, 2));
        assert_eq!(needed("typeof\u{a0}a"), room(0, 1));
        assert_eq!(needed("{\n    a;\n}\n"), room(1, 2));
    }

    #[test]
    fn a_panic_and_an_error_come_back_as_errors() {
        assert!(with_stack(&[], || -> Result<(), String> { panic!("on purpose") }).is_err());
        assert_eq!(
            with_stack(&[], || Err::<(), _>("no")),
            Err("no".to_string())
        );
        assert_eq!(with_stack(&["a"], || Ok::<_, String>(1)), Ok(1));
    }
}
