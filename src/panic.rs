//! A panic hook that restores the terminal before printing the panic.

/// Install BEFORE terminal setup (enable_raw_mode / EnterAlternateScreen) so a
/// panic during setup is also covered. On panic: disable mouse capture, leave
/// the alternate screen, disable raw mode, then run the default hook. The mouse
/// disable is a harmless no-op where capture was never enabled.
pub fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let mut out = std::io::stdout();
        let _ = crossterm::execute!(
            out,
            crossterm::event::DisableMouseCapture,
            crossterm::terminal::LeaveAlternateScreen
        );
        let _ = crossterm::terminal::disable_raw_mode();
        default(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_runs_without_panicking() {
        install_panic_hook();
    }
}
