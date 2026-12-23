//! Single declarative definition of the `do` command-line interface.
//!
//! Help text and shell completion scripts (bash/zsh/fish) are generated from
//! this tree, so adding or changing commands/options/subcommands does not
//! require editing separate completion files.

pub const SHELLS: &[&str] = &["bash", "zsh", "fish"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueSpec {
    Choices(&'static [&'static str]),
    File,
    Text,
}

#[derive(Clone, Copy, Debug)]
pub struct OptionSpec {
    pub long: &'static str,
    pub short: Option<&'static str>,
    pub aliases: &'static [&'static str],
    pub value: Option<ValueSpec>,
    pub value_name: &'static str,
    pub help: &'static str,
}

impl OptionSpec {
    /// All accepted spellings: short first when present, then long, then aliases.
    pub fn names(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if let Some(short) = self.short {
            names.push(short);
        }
        names.push(self.long);
        names.extend_from_slice(self.aliases);
        names
    }

    pub fn label(&self) -> String {
        let mut names = Vec::new();
        if let Some(short) = self.short {
            names.push(short.to_string());
        }
        names.push(self.long.to_string());
        let mut label = names.join(", ");
        if !self.value_name.is_empty() {
            label.push(' ');
            label.push_str(self.value_name);
        }
        label
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ArgumentSpec {
    pub name: &'static str,
    pub choices: &'static [&'static str],
    pub help: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct CommandSpec {
    pub name: &'static str,
    pub usage: &'static str,
    pub help: &'static str,
    pub options: &'static [OptionSpec],
    pub arguments: &'static [ArgumentSpec],
    pub subcommands: &'static [CommandSpec],
    pub notes: &'static str,
    pub help_hidden: bool,
}

#[derive(Clone, Copy)]
pub struct HelpOptionGroup {
    pub label: &'static str,
    pub options: &'static [OptionSpec],
}

const HELP_GROUPS: &[HelpOptionGroup] = &[
    HelpOptionGroup {
        label: "qui documentation options",
        options: &[PRINT, OUTPUT],
    },
    HelpOptionGroup {
        label: "dev options",
        options: &[BACKEND],
    },
    HelpOptionGroup {
        label: "rpm deploy options",
        options: &[SSHLOGIN, SSHPASS, BIN],
    },
    HelpOptionGroup {
        label: "check/dev/rpm options",
        options: &[DRY_RUN],
    },
];

pub const DRY_RUN: OptionSpec = OptionSpec {
    long: "--dry-run",
    short: None,
    aliases: &[],
    value: None,
    value_name: "",
    help: "print commands without running them",
};

pub const BACKEND: OptionSpec = OptionSpec {
    long: "--backend",
    short: None,
    aliases: &[],
    value: Some(ValueSpec::Choices(&["sdl2", "sdl", "native"])),
    value_name: "NAME",
    help: "desktop backend (sdl2 default)",
};

pub const PRINT: OptionSpec = OptionSpec {
    long: "--print",
    short: None,
    aliases: &[],
    value: None,
    value_name: "",
    help: "print Markdown to stdout instead of terminal view",
};

pub const OUTPUT: OptionSpec = OptionSpec {
    long: "--output",
    short: Some("-o"),
    aliases: &[],
    value: Some(ValueSpec::File),
    value_name: "FILE",
    help: "write Markdown to FILE",
};

pub const BIN: OptionSpec = OptionSpec {
    long: "--bin",
    short: None,
    aliases: &[],
    value: Some(ValueSpec::Text),
    value_name: "NAME",
    help: "override binary name (default quick-ui)",
};

pub const SSHLOGIN: OptionSpec = OptionSpec {
    long: "--sshlogin",
    short: None,
    aliases: &["--ssh-login"],
    value: Some(ValueSpec::Text),
    value_name: "user@host",
    help: "skip interactive login prompt",
};

pub const SSHPASS: OptionSpec = OptionSpec {
    long: "--sshpass",
    short: None,
    aliases: &["--ssh-password", "--shhpass"],
    value: Some(ValueSpec::Text),
    value_name: "PASS",
    help: "skip interactive password prompt (aliases: --ssh-password, --shhpass)",
};

const SHELL_ARGUMENT: ArgumentSpec = ArgumentSpec {
    name: "shell",
    choices: SHELLS,
    help: "which shell to print (default bash)",
};

const CHECK: CommandSpec = CommandSpec {
    name: "check",
    usage: "",
    help: "backend/compiler tests and workspace static checks",
    options: &[DRY_RUN],
    arguments: &[],
    subcommands: &[],
    notes: "",
    help_hidden: false,
};

const DEV: CommandSpec = CommandSpec {
    name: "dev",
    usage: " [--backend NAME]",
    help: "build + run the app on PC (sdl2 default)",
    options: &[BACKEND, BIN, DRY_RUN],
    arguments: &[],
    subcommands: &[],
    notes: "",
    help_hidden: false,
};

const DOCUMENTATION: CommandSpec = CommandSpec {
    name: "documentation",
    usage: " [opts]",
    help: "generate the .qui component reference and open it",
    options: &[PRINT, OUTPUT],
    arguments: &[],
    subcommands: &[],
    notes: "",
    help_hidden: false,
};

const QUI_HELP: CommandSpec = CommandSpec {
    name: "help",
    usage: "",
    help: "show qui help",
    options: &[],
    arguments: &[],
    subcommands: &[],
    notes: "",
    help_hidden: true,
};

const QUI: CommandSpec = CommandSpec {
    name: "qui",
    usage: "",
    help: ".qui component documentation",
    options: &[],
    arguments: &[],
    subcommands: &[DOCUMENTATION, QUI_HELP],
    notes: "On a terminal the documentation is ANSI-formatted and paged with less -R.",
    help_hidden: false,
};

const RPM_BUILD: CommandSpec = CommandSpec {
    name: "build",
    usage: " [--bin NAME]",
    help: "build aarch64 RPM (no official SDK)",
    options: &[BIN, DRY_RUN],
    arguments: &[],
    subcommands: &[],
    notes: "",
    help_hidden: false,
};

const RPM_DEPLOY: CommandSpec = CommandSpec {
    name: "deploy",
    usage: " [opts]",
    help: "build RPM, copy to phone, install via devel-su/rpm",
    options: &[SSHLOGIN, SSHPASS, BIN, DRY_RUN],
    arguments: &[],
    subcommands: &[],
    notes: "",
    help_hidden: false,
};

const RPM: CommandSpec = CommandSpec {
    name: "rpm",
    usage: "",
    help: "build or deploy an aarch64 RPM",
    options: &[],
    arguments: &[],
    subcommands: &[RPM_BUILD, RPM_DEPLOY],
    notes: "",
    help_hidden: false,
};

const COMPLETION: CommandSpec = CommandSpec {
    name: "completion",
    usage: " [bash|zsh|fish]",
    help: "print shell completion script (default bash)",
    options: &[],
    arguments: &[SHELL_ARGUMENT],
    subcommands: &[],
    notes: "",
    help_hidden: false,
};

const HELP: CommandSpec = CommandSpec {
    name: "help",
    usage: "",
    help: "show help",
    options: &[],
    arguments: &[],
    subcommands: &[],
    notes: "",
    help_hidden: true,
};

const DOCUMENTATION_ALIAS: CommandSpec = CommandSpec {
    name: "documentation",
    usage: " [opts]",
    help: "generate the .qui component reference and open it",
    options: &[PRINT, OUTPUT],
    arguments: &[],
    subcommands: &[],
    notes: "",
    help_hidden: true,
};

pub const ROOT: CommandSpec = CommandSpec {
    name: "do",
    usage: "",
    help: "Quick UI project tool",
    options: &[],
    arguments: &[],
    subcommands: &[CHECK, DEV, QUI, DOCUMENTATION_ALIAS, RPM, COMPLETION, HELP],
    notes: "Without --sshlogin/--sshpass, deploy prompts for both. Empty password means SSH key auth.\nThe RPM is installed with devel-su on the phone (system package install).",
    help_hidden: false,
};

#[derive(Debug)]
pub struct Context {
    /// Space-separated path from the root, e.g. `qui documentation`; empty for root.
    pub path: String,
    pub command: &'static CommandSpec,
}

impl Context {
    pub fn depth(&self) -> usize {
        if self.path.is_empty() {
            0
        } else {
            self.path.split(' ').count()
        }
    }

    pub fn parent_path(&self) -> &str {
        match self.path.rsplit_once(' ') {
            Some((parent, _)) => parent,
            None => "",
        }
    }

    pub fn name(&self) -> &str {
        match self.path.rsplit_once(' ') {
            Some((_, name)) => name,
            None => &self.path,
        }
    }
}

fn collect_contexts(
    command: &'static CommandSpec,
    path: &str,
    out: &mut Vec<Context>,
) {
    out.push(Context {
        path: path.to_string(),
        command,
    });
    for sub in command.subcommands {
        let next = if path.is_empty() {
            sub.name.to_string()
        } else {
            format!("{path} {}", sub.name)
        };
        collect_contexts(sub, &next, out);
    }
}

pub fn contexts() -> Vec<Context> {
    let mut out = Vec::new();
    collect_contexts(&ROOT, "", &mut out);
    out
}

fn collect_help_commands(
    command: &'static CommandSpec,
    prefix: &str,
    out: &mut Vec<(String, &'static str)>,
) {
    for sub in command.subcommands {
        if sub.help_hidden {
            continue;
        }
        if sub.subcommands.is_empty() {
            let label = if prefix.is_empty() {
                format!("{}{}", sub.name, sub.usage)
            } else {
                format!("{prefix} {}{}", sub.name, sub.usage)
            };
            out.push((label, sub.help));
        } else {
            let next_prefix = if prefix.is_empty() {
                sub.name.to_string()
            } else {
                format!("{prefix} {}", sub.name)
            };
            collect_help_commands(sub, &next_prefix, out);
        }
    }
}

fn render_help_option_groups(out: &mut String, groups: &[HelpOptionGroup]) {
    let max_label = groups
        .iter()
        .flat_map(|group| group.options.iter().map(|option| option.label().len()))
        .max()
        .unwrap_or(0)
        .max(24);
    for group in groups {
        out.push_str(&format!("{}:\n", group.label));
        for option in group.options {
            let label = option.label();
            let padding = max_label.saturating_sub(label.len()) + 2;
            out.push_str(&format!(
                "  {label}{:padding$}{}\n",
                "",
                option.help,
                padding = padding
            ));
        }
        out.push('\n');
    }
}

pub fn render_help() -> String {
    render_help_for(&ROOT, "do", HELP_GROUPS)
}

pub fn render_qui_help() -> String {
    let qui_groups = [HelpOptionGroup {
        label: "documentation options",
        options: &[PRINT, OUTPUT],
    }];
    render_help_for(&QUI, "do qui", &qui_groups)
}

fn render_help_for(
    command: &'static CommandSpec,
    usage_path: &str,
    groups: &[HelpOptionGroup],
) -> String {
    let mut out = String::new();
    out.push_str(&format!("usage: {usage_path} <command> [options]\n\n"));
    out.push_str("commands:\n");
    let mut entries = Vec::new();
    collect_help_commands(command, "", &mut entries);
    let max_width = entries
        .iter()
        .map(|(label, _)| label.len())
        .max()
        .unwrap_or(0)
        .max(28);
    for (label, help) in entries {
        let padding = max_width.saturating_sub(label.len()) + 2;
        out.push_str(&format!(
            "  {label}{:padding$}{help}\n",
            "",
            padding = padding
        ));
    }
    out.push('\n');
    render_help_option_groups(&mut out, groups);
    if !command.notes.is_empty() {
        out.push_str(command.notes);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_help_lists_commands_and_options_concisely() {
        let help = render_help();
        assert!(help.contains("qui documentation [opts]"));
        assert!(help.contains("rpm build [--bin NAME]"));
        assert!(help.contains("completion [bash|zsh|fish]"));
        assert!(help.contains("qui documentation options:"));
        assert!(help.contains("rpm deploy options:"));
        assert!(help.contains("check/dev/rpm options:"));
        assert!(!help.contains("qui <command>"));
        for context in contexts().into_iter().skip(1) {
            if context.path == "documentation" || context.name() == "help" {
                continue;
            }
            for option in context.command.options {
                assert!(
                    help.contains(&option.label()),
                    "help missing option {} for {}",
                    option.label(),
                    context.path
                );
            }
        }
    }

    #[test]
    fn qui_help_is_generated_from_tree() {
        let help = render_qui_help();
        assert!(help.starts_with("usage: do qui <command> [options]"));
        assert!(help.contains("documentation [opts]"));
        assert!(help.contains("documentation options:"));
        assert!(help.contains("--print"));
    }

    #[test]
    fn contexts_contain_nested_commands() {
        let paths: Vec<String> = contexts().into_iter().map(|c| c.path).collect();
        assert!(paths.contains(&"qui documentation".to_string()));
        assert!(paths.contains(&"rpm deploy".to_string()));
    }
}
