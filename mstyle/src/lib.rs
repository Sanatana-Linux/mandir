//! GTK stylesheet, shared design system, and runtime style management.
//! This crate owns compilation, provider order, theme reloads, and user CSS.

pub mod app_theme;
pub mod style_manager;
pub mod user_css;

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
            ".mstyle-root.mstyle-notification-card",
            ".mstyle-root.mstyle-bar-pill",
            ".mstyle-root .mstyle-card",
            ".mstyle-root .mstyle-card.mstyle-glass-card",
            ".mstyle-root .mstyle-field.mstyle-glass-field",
            ".mstyle-root .mstyle-button.mstyle-ink-button",
            ".mstyle-root .mstyle-button.mstyle-glass-button",
            ".mstyle-root .mstyle-separator",
        ] {
            assert!(css.contains(class), "missing {class}");
        }
        for broad_selector in [
            ".mstyle-root button:hover",
            ".mstyle-root modelbutton:hover",
            ".mstyle-root row:hover",
            ".mstyle-root button:checked",
            ".mstyle-root row:selected",
            ".mstyle-root checkbutton:disabled",
            ".mstyle-root separator",
        ] {
            assert!(
                !css.contains(broad_selector),
                "unmarked descendants must not match {broad_selector}"
            );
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
            "--outline-variant: #555566",
            "--shadow: #000000",
            "--sg-card: var(--surface-container-high)",
            "--sg-control: var(--surface-container)",
            "--sg-rim: rgba(247, 241, 255, 0.16)",
            "--sg-inner: rgba(247, 241, 255, 0.04)",
            "--sg-edge: rgba(247, 241, 255, 0.06)",
            "--sg-contact: color-mix(in srgb, var(--surface) 12%, transparent)",
            "--sg-shade: color-mix(in srgb, var(--surface) 70%, transparent)",
            "--sg-control-rim: rgba(247, 241, 255, 0.11)",
            "--sg-state-rim: rgba(247, 241, 255, 0.11)",
            "--sg-state-edge: rgba(247, 241, 255, 0.06)",
            "--sg-ink: #f7f1ff",
            "--sg-ink-fg: #0c0c0c",
            "--sg-ink-rim: #f7f1ff",
            "--sg-ink-under: color-mix(in srgb, var(--surface) 22%, transparent)",
            "--sg-ink-inner: color-mix(in srgb, var(--surface) 7%, transparent)",
        ] {
            assert!(css.contains(role), "missing theme mapping {role}");
        }
    }
}
