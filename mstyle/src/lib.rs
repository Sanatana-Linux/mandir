//! Shared GTK-compatible style tokens and opt-in primitives.
//! Provider installation and precedence belong to `mshell-style`.

/// Compiled, GTK-compatible primitive stylesheet.
pub fn compiled_css() -> &'static str {
    include_str!(concat!(env!("OUT_DIR"), "/mstyle.css"))
}

#[cfg(test)]
mod tests {
    use super::compiled_css;

    #[test]
    fn compiled_styles_are_namespaced_and_complete() {
        let css = compiled_css();
        for class in [
            ".mstyle-root .mstyle-button",
            ".mstyle-root .mstyle-surface",
            ".mstyle-root .mstyle-field",
            ".mstyle-root .mstyle-badge",
            ".mstyle-root .mstyle-progress",
        ] {
            assert!(css.contains(class), "missing {class}");
        }
        assert!(css.contains(":focus-visible"));
        assert!(css.contains(":disabled"));
        for role in [
            "--mstyle-canvas: var(--surface)",
            "--mstyle-surface: var(--surface-container)",
            "--mstyle-raised: var(--surface-container-high)",
            "--mstyle-ink: var(--on-surface)",
            "--mstyle-muted: var(--on-surface-variant)",
            "--mstyle-accent: var(--primary)",
            "--mstyle-accent-ink: var(--on-primary)",
            "--mstyle-success: var(--tertiary-container)",
            "--mstyle-success-ink: var(--on-tertiary-container)",
            "--mstyle-warning: var(--secondary-container)",
            "--mstyle-warning-ink: var(--on-secondary-container)",
            "--mstyle-danger: var(--error-container)",
            "--mstyle-danger-ink: var(--on-error-container)",
            "--mstyle-border: var(--outline-variant)",
            "--mstyle-space-1: 4px",
            "--mstyle-control-radius: 11px",
        ] {
            assert!(css.contains(role), "missing theme mapping {role}");
        }
    }
}
