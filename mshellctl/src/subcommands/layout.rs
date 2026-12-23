//! `mshellctl layout …` — saved tiling-layout snapshots, proxied to `mrandr`
//! (the layout file parser/applier).

use crate::subcommands::proxy;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum LayoutCommands {
    /// List saved layouts.
    List,
    /// Print the current layout.
    Current,
    /// Apply a saved layout by name.
    Set {
        /// Layout name.
        name: String,
    },
    /// Apply the next saved layout.
    Next,
    /// Apply the previous saved layout.
    Prev,
    /// Preview a layout without applying it.
    Preview {
        /// Layout name.
        name: String,
    },
    /// Interactive layout picker.
    Pick,
    /// Any other `mrandr` subcommand passes through — e.g.
    /// `layout new`, `layout init`, `layout suggest`, `layout outputs`.
    #[command(external_subcommand)]
    Exec(Vec<String>),
}

pub async fn execute(command: LayoutCommands) -> anyhow::Result<()> {
    match command {
        LayoutCommands::List => proxy::run("mrandr", ["list"]),
        LayoutCommands::Current => proxy::run("mrandr", ["current"]),
        LayoutCommands::Set { name } => proxy::run("mrandr", ["set", &name]),
        LayoutCommands::Next => proxy::run("mrandr", ["next"]),
        LayoutCommands::Prev => proxy::run("mrandr", ["prev"]),
        LayoutCommands::Preview { name } => proxy::run("mrandr", ["preview", &name]),
        LayoutCommands::Pick => proxy::run("mrandr", ["pick"]),
        LayoutCommands::Exec(args) => proxy::run("mrandr", &args),
    }
}
