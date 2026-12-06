/*
 * Barracuda Engine - Commands (Brigadier-like) + Chat
 * A command tree registered once, dispatched by name. Chat broadcast with a
 * simple format. No per-command allocation in the hot path (name → handler).
 */

#![allow(missing_docs)]

use std::collections::HashMap;

/// A command handler: (args) -> response string.
pub type CommandFn = fn(&[String]) -> String;

/// A registered command node.
pub struct CommandNode {
    pub name: String,
    pub handler: CommandFn,
    pub children: Vec<String>,
}

/// The command dispatcher (Brigadier-like tree, registered once).
#[derive(Default)]
pub struct CommandRegistry {
    commands: HashMap<String, CommandNode>,
}

impl CommandRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self {
            commands: HashMap::new(),
        }
    }

    /// Register a command with a handler and optional child names.
    pub fn register(&mut self, name: &str, handler: CommandFn, children: &[&str]) {
        self.commands.insert(
            name.to_string(),
            CommandNode {
                name: name.to_string(),
                handler,
                children: children.iter().map(|s| s.to_string()).collect(),
            },
        );
    }

    /// Dispatch a command line (e.g. "/help" or "help"). Returns the response.
    pub fn dispatch(&self, line: &str) -> String {
        let line = line.trim();
        let line = line.strip_prefix('/').unwrap_or(line);
        let mut parts = line.split_whitespace();
        let cmd = match parts.next() {
            Some(c) => c,
            None => return String::new(),
        };
        let args: Vec<String> = parts.map(|s| s.to_string()).collect();
        if let Some(node) = self.commands.get(cmd) {
            (node.handler)(&args)
        } else {
            format!("Unknown command: {}", cmd)
        }
    }

    /// Tab-complete: given a partial line, return matching command names.
    pub fn tab_complete(&self, partial: &str) -> Vec<String> {
        let p = partial.strip_prefix('/').unwrap_or(partial);
        self.commands
            .keys()
            .filter(|k| k.starts_with(p))
            .cloned()
            .collect()
    }

    /// Number of registered commands.
    pub fn len(&self) -> usize {
        self.commands.len()
    }
}

/// Chat manager: broadcast + format.
#[derive(Default)]
pub struct Chat {
    pub history: Vec<String>,
}

impl Chat {
    /// Create a chat manager.
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
        }
    }

    /// Broadcast a message (formatted). Returns the formatted line.
    pub fn broadcast(&mut self, sender: &str, msg: &str) -> String {
        let line = format!("<{}> {}", sender, msg);
        self.history.push(line.clone());
        line
    }

    /// System message (no sender).
    pub fn system(&mut self, msg: &str) -> String {
        let line = format!("[server] {}", msg);
        self.history.push(line.clone());
        line
    }
}

// Built-in commands.
fn cmd_help(_args: &[String]) -> String {
    "commands: help, stop, save, reload, tps, list, mode".into()
}
fn cmd_tps(_args: &[String]) -> String {
    "TPS: 20.0".into()
}
fn cmd_list(_args: &[String]) -> String {
    "players: 0".into()
}
fn cmd_stop(_args: &[String]) -> String {
    "stopping".into()
}
fn cmd_save(_args: &[String]) -> String {
    "saved".into()
}
fn cmd_reload(_args: &[String]) -> String {
    "reloaded".into()
}
fn cmd_mode(args: &[String]) -> String {
    if args.is_empty() {
        return "usage: /mode <survival|creative|adventure|pvp|skyblock>".into();
    }
    let name = args.first().map(String::as_str).unwrap_or("");
    let valid = ["survival", "creative", "adventure", "pvp", "skyblock"];
    if valid.contains(&name) {
        format!("gamemode set to {}", name)
    } else {
        format!("unknown gamemode: {}", name)
    }
}

/// Register the built-in commands into a registry.
pub fn register_builtins(reg: &mut CommandRegistry) {
    reg.register("help", cmd_help, &[]);
    reg.register("tps", cmd_tps, &[]);
    reg.register("list", cmd_list, &[]);
    reg.register("stop", cmd_stop, &[]);
    reg.register("save", cmd_save, &[]);
    reg.register("reload", cmd_reload, &[]);
    reg.register("mode", cmd_mode, &[]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_builtin() {
        let mut r = CommandRegistry::new();
        register_builtins(&mut r);
        assert_eq!(
            r.dispatch("/help"),
            "commands: help, stop, save, reload, tps, list, mode"
        );
        assert_eq!(r.dispatch("tps"), "TPS: 20.0");
        assert!(r.dispatch("nope").contains("Unknown"));
    }

    #[test]
    fn tab_complete_works() {
        let mut r = CommandRegistry::new();
        register_builtins(&mut r);
        let c = r.tab_complete("s");
        assert!(c.contains(&"stop".to_string()));
        assert!(c.contains(&"save".to_string()));
    }

    #[test]
    fn chat_broadcast() {
        let mut c = Chat::new();
        let line = c.broadcast("Steve", "hi");
        assert_eq!(line, "<Steve> hi");
        assert_eq!(c.history.len(), 1);
    }
}
