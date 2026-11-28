//! WebKitGTK defaults for Linux desktops.
//!
//! Accelerated compositing in WebKitGTK can hang the whole window on some
//! GPU/driver combinations (reported on Linux Mint when opening large modals).
//! Software compositing is fast enough for this UI, so it is the default.
//! Setting the variable explicitly (for example to `0`) keeps the user's choice.

const COMPOSITING_VAR: &str = "WEBKIT_DISABLE_COMPOSITING_MODE";

/// Returns the value to set, or `None` when the user already chose one.
fn compositing_default(current: Option<std::ffi::OsString>) -> Option<&'static str> {
    match current {
        Some(_) => None,
        None => Some("1"),
    }
}

/// Applies the defaults. Call at the very start of `main`, before any thread exists.
pub fn apply_defaults() {
    if let Some(value) = compositing_default(std::env::var_os(COMPOSITING_VAR)) {
        std::env::set_var(COMPOSITING_VAR, value);
    }
}

#[cfg(test)]
mod tests {
    use super::compositing_default;

    #[test]
    fn disables_compositing_when_unset() {
        assert_eq!(compositing_default(None), Some("1"));
    }

    #[test]
    fn keeps_an_explicit_user_choice() {
        assert_eq!(compositing_default(Some("0".into())), None);
        assert_eq!(compositing_default(Some("1".into())), None);
    }
}
