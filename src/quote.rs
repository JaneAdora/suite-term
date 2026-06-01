//! Shell quoting for emitted `cd`/`eval "$(launcher)"` commands. Std-only.
use std::path::Path;

/// Shell-quote a token for an emitted command. Shell-safe tokens stay bare;
/// anything with metacharacters (spaces, `;`, `$`, backticks, ...) is
/// single-quoted, with embedded single quotes escaped as `'\''`, so an
/// untrusted path/branch/dir/id can't inject commands under `eval`.
pub fn shell_quote(s: &str) -> String {
    let safe = !s.is_empty()
        && s.chars().all(|c| {
            c.is_alphanumeric()
                || matches!(c, '/' | '_' | '-' | '.' | '+' | '~' | ',' | ':' | '@' | '%')
        });
    if safe {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

/// Convenience: shell-quote a path via its lossy string form.
pub fn quote_path(p: &Path) -> String {
    shell_quote(&p.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_token_stays_bare() {
        assert_eq!(shell_quote("/home/jane/projects/wt"), "/home/jane/projects/wt");
        assert_eq!(shell_quote("abc-123"), "abc-123");
    }

    #[test]
    fn space_is_quoted() {
        assert_eq!(shell_quote("/home/jane/My Repo"), "'/home/jane/My Repo'");
    }

    #[test]
    fn injection_is_neutralized() {
        assert_eq!(shell_quote("foo; rm -rf ~"), "'foo; rm -rf ~'");
        assert_eq!(shell_quote("$(id)"), "'$(id)'");
    }

    #[test]
    fn apostrophe_is_escaped() {
        assert_eq!(shell_quote("/a/b's"), "'/a/b'\\''s'");
    }

    #[test]
    fn empty_is_quoted() {
        assert_eq!(shell_quote(""), "''");
    }

    #[test]
    fn quote_path_delegates() {
        assert_eq!(quote_path(Path::new("/a/b")), "/a/b");
        assert_eq!(quote_path(Path::new("/a b")), "'/a b'");
    }
}
