//! OSC 52 clipboard (works over SSH / mobile) + best-effort local Wayland copy.
use base64::Engine;

/// Raw-byte cap before base64. Termux's pty and Blink's clipboard handler choke
/// on OSC 52 sequences much larger than this.
pub const OSC52_CAP: usize = 4096;

/// Result of building/emitting an OSC 52 payload. `sent_bytes` is EXACT: the
/// builder backs off to a UTF-8 char boundary, so it may be a few bytes below
/// the cap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc52 {
    pub sequence: String,
    pub sent_bytes: usize,
    pub total_bytes: usize,
}

impl Osc52 {
    pub fn truncated(&self) -> bool {
        self.sent_bytes < self.total_bytes
    }
}

/// Pure: build the OSC 52 sequence for `data`, capped at a char boundary <= cap.
pub fn osc52_sequence(data: &str) -> Osc52 {
    let mut end = data.len().min(OSC52_CAP);
    while end > 0 && !data.is_char_boundary(end) {
        end -= 1;
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(&data[..end]);
    Osc52 {
        sequence: format!("\x1b]52;c;{b64}\x07"),
        sent_bytes: end,
        total_bytes: data.len(),
    }
}

/// Write the sequence to `out` (testable; surfaces io::Result).
pub fn emit_osc52_to<W: std::io::Write>(out: &mut W, data: &str) -> std::io::Result<Osc52> {
    let built = osc52_sequence(data);
    out.write_all(built.sequence.as_bytes())?;
    out.flush()?;
    Ok(built)
}

/// Write to locked stdout (best-effort; clipboard writes are not worth crashing over).
pub fn emit_osc52(data: &str) -> Osc52 {
    use std::io::Write;
    let built = osc52_sequence(data);
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(built.sequence.as_bytes());
    let _ = out.flush();
    built
}

/// Best-effort copy to the local Wayland clipboard. stdout/stderr nulled so a
/// "Failed to connect to a Wayland server" error (over SSH / no WAYLAND_DISPLAY)
/// can never land on the alt-screen. No-op-safe if wl-copy is absent. Not capped.
pub fn wl_copy(data: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    if let Ok(mut child) = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(data.as_bytes());
        }
        let _ = child.wait();
    }
}

/// Clear the local Wayland clipboard (`wl-copy --clear`), stdout/stderr nulled.
pub fn wl_clear() {
    use std::process::{Command, Stdio};
    let _ = Command::new("wl-copy")
        .arg("--clear")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Schedule a clear of the local Wayland clipboard after `secs` seconds, in a
/// DETACHED child (via `sh`) so it survives the calling process exiting. stdin/
/// stdout/stderr nulled. Used for secret auto-clear (onepw), where the launcher
/// exits before the timer fires, so an in-process thread would never run.
pub fn wl_clear_after_secs(secs: u64) {
    use std::process::{Command, Stdio};
    let _ = Command::new("sh")
        .args(["-c", &format!("sleep {secs} && wl-copy --clear")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// OSC 52 + local Wayland clipboard (panel-side path for glance/launchers).
pub fn copy(data: &str) -> Osc52 {
    let built = emit_osc52(data);
    wl_copy(data);
    built
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_input_not_truncated() {
        let r = osc52_sequence("hello");
        assert!(!r.truncated());
        assert_eq!(r.sent_bytes, 5);
        assert_eq!(r.total_bytes, 5);
        assert!(r.sequence.starts_with("\x1b]52;c;"));
        assert!(r.sequence.ends_with('\x07'));
    }

    #[test]
    fn envelope_round_trips() {
        let r = osc52_sequence("hello");
        let body = &r.sequence[7..r.sequence.len() - 1];
        let decoded = base64::engine::general_purpose::STANDARD.decode(body).unwrap();
        assert_eq!(decoded, b"hello");
    }

    #[test]
    fn multibyte_straddling_cap_does_not_panic_and_sent_is_exact() {
        // 4095 ASCII bytes + a 2-byte 'é' => byte 4096 lands mid-char.
        let mut s = "a".repeat(OSC52_CAP - 1);
        s.push('é');
        let r = osc52_sequence(&s);
        assert!(r.truncated());
        // Backs off below the cap to the char boundary: exact, not OSC52_CAP.
        assert_eq!(r.sent_bytes, OSC52_CAP - 1);
        assert_eq!(r.total_bytes, OSC52_CAP + 1);
        // The decoded payload is valid UTF-8 (no split codepoint).
        let body = &r.sequence[7..r.sequence.len() - 1];
        let decoded = base64::engine::general_purpose::STANDARD.decode(body).unwrap();
        assert!(std::str::from_utf8(&decoded).is_ok());
    }

    #[test]
    fn emit_to_writes_sequence_and_reports() {
        let mut buf: Vec<u8> = Vec::new();
        let r = emit_osc52_to(&mut buf, "hi").unwrap();
        assert_eq!(buf, r.sequence.as_bytes());
        assert!(!r.truncated());
    }
}
