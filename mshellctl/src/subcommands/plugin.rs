use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum PluginCommands {
    /// List installed plugins with their version, enabled state, keybinds.
    /// `--names` prints just the composite keys, one per line — useful for
    /// shell completions.
    List {
        /// Print only the composite keys (machine-friendly).
        #[arg(long)]
        names: bool,
        /// Only show enabled plugins.
        #[arg(long)]
        enabled: bool,
    },
}

pub async fn execute(command: PluginCommands) -> anyhow::Result<()> {
    match command {
        PluginCommands::List { names, enabled } => list_plugins(names, enabled),
    }
    Ok(())
}

fn list_plugins(names_only: bool, enabled_only: bool) {
    let store = mshell_plugins::PluginStore::new();
    let state = store.load_state();
    let installed = store.installed();
    let resolved = mshell_plugins::keybinds::resolve_all(&store);

    // Build a `key -> Vec<binding-summary>` map so the human view can show
    // every binding (winning *or* losing) inline with the plugin row.
    let mut binds_by_plugin: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    for r in &resolved {
        let combo = if r.disabled {
            "disabled".to_string()
        } else if r.keybind.combo.is_empty() {
            "—".to_string()
        } else {
            r.keybind.combo.clone()
        };
        let marker = if let Some(winner) = &r.conflict {
            format!(" (conflict with {winner})")
        } else {
            String::new()
        };
        binds_by_plugin
            .entry(r.plugin_key.clone())
            .or_default()
            .push(format!("{combo} → {}{marker}", r.keybind.id));
    }

    let rows: Vec<_> = installed
        .iter()
        .filter(|p| !enabled_only || state.is_enabled(&p.key))
        .collect();

    if names_only {
        for p in rows {
            println!("{}", p.key);
        }
        return;
    }
    if rows.is_empty() {
        println!("No plugins installed.");
        return;
    }

    // Header.
    println!("{:<22} {:<9} {:<9} KEYBINDS", "KEY", "VERSION", "STATUS");
    for p in rows {
        let status = if state.is_enabled(&p.key) {
            "enabled"
        } else {
            "disabled"
        };
        let binds = binds_by_plugin
            .get(&p.key)
            .map(|v| v.join("; "))
            .unwrap_or_else(|| "—".to_string());
        println!(
            "{:<22} {:<9} {:<9} {}",
            p.key, p.manifest.version, status, binds
        );
    }
}
