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
    pub help: &'static str,
    pub options: &'static [OptionSpec],
    pub arguments: &'static [ArgumentSpec],
    pub subcommands: &'static [CommandSpec],
    pub notes: &'static str,
}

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
    help: "backend/compiler tests and workspace static checks",
    options: &[DRY_RUN],
    arguments: &[],
    subcommands: &[],
    notes: "",
};

const DEV: CommandSpec = CommandSpec {
    name: "dev",
    help: "build + run the app on PC (sdl2 default)",
    options: &[BACKEND, BIN, DRY_RUN],
    arguments: &[],
    subcommands: &[],
    notes: "",
};

const DOCUMENTATION: CommandSpec = CommandSpec {
    name: "documentation",
    help: "generate the .qui component reference and open it",
    options: &[PRINT, OUTPUT],
    arguments: &[],
    subcommands: &[],
    notes: "",
};

const QUI_HELP: CommandSpec = CommandSpec {
    name: "help",
    help: "show qui help",
    options: &[],
    arguments: &[],
    subcommands: &[],
    notes: "",
};

const QUI: CommandSpec = CommandSpec {
    name: "qui",
    help: ".qui component documentation",
    options: &[],
    arguments: &[],
    subcommands: &[DOCUMENTATION, QUI_HELP],
    notes: "On a terminal the documentation is ANSI-formatted and paged with less -R.",
};

const RPM_BUILD: CommandSpec = CommandSpec {
    name: "build",
    help: "build aarch64 RPM (no official SDK)",
    options: &[BIN, DRY_RUN],
    arguments: &[],
    subcommands: &[],
    notes: "",
};

const RPM_DEPLOY: CommandSpec = CommandSpec {
    name: "deploy",
    help: "build RPM, copy to phone, install via devel-su/rpm",
    options: &[SSHLOGIN, SSHPASS, BIN, DRY_RUN],
    arguments: &[],
    subcommands: &[],
    notes: "",
};

const RPM: CommandSpec = CommandSpec {
    name: "rpm",
    help: "build or deploy an aarch64 RPM",
    options: &[],
    arguments: &[],
    subcommands: &[RPM_BUILD, RPM_DEPLOY],
    notes: "",
};

const COMPLETION: CommandSpec = CommandSpec {
    name: "completion",
    help: "print shell completion script (default bash)",
    options: &[],
    arguments: &[SHELL_ARGUMENT],
    subcommands: &[],
    notes: "",
};

const HELP: CommandSpec = CommandSpec {
    name: "help",
    help: "show help",
    options: &[],
    arguments: &[],
    subcommands: &[],
    notes: "",
};

pub const ROOT: CommandSpec = CommandSpec {
    name: "do",
    help: "Quick UI project tool",
    options: &[],
    arguments: &[],
    subcommands: &[CHECK, DEV, QUI, RPM, COMPLETION, HELP],
    notes: "Without --sshlogin/--sshpass, deploy prompts for both. Empty password means SSH key auth.\nThe RPM is installed with devel-su on the phone (system package install).",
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

fn command_synopsis(command: &CommandSpec) -> String {
    let mut synopsis = command.name.to_string();
    if let Some(argument) = command.arguments.first() {
        synopsis.push_str(&format!(" [{}]", argument.choices.join("|")));
    }
    if !command.options.is_empty() {
        synopsis.push_str(" [options]");
    } else if !command.subcommands.is_empty() {
        synopsis.push_str(" <command>");
    }
    synopsis
}

fn collect_command_lines(
    command: &CommandSpec,
    indent: usize,
    out: &mut Vec<(usize, String, &'static str)>,
) {
    for sub in command.subcommands {
        out.push((indent, command_synopsis(sub), sub.help));
        collect_command_lines(sub, indent + 2, out);
    }
}

fn render_options_section(out: &mut String, command: &CommandSpec, prefix: &str) {
    let mut list = Vec::new();
    fn walk(
        command: &CommandSpec,
        rel_path: &str,
        out: &mut Vec<(String, &'static [OptionSpec])>,
    ) {
        if !command.options.is_empty() {
            out.push((rel_path.to_string(), command.options));
        }
        for sub in command.subcommands {
            let next = if rel_path.is_empty() {
                sub.name.to_string()
            } else {
                format!("{rel_path} {}", sub.name)
            };
            walk(sub, &next, out);
        }
    }
    walk(command, "", &mut list);
    let max_label = list
        .iter()
        .flat_map(|(_, options)| options.iter().map(|option| option.label().len()))
        .max()
        .unwrap_or(0)
        .max(24);
    for (rel_path, options) in list {
        let path_label = if rel_path.is_empty() {
            prefix.to_string()
        } else if prefix.is_empty() {
            rel_path
        } else {
            format!("{prefix} {rel_path}")
        };
        out.push_str(&format!("{path_label} options:\n"));
        for option in options {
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
    render_help_for(&ROOT, "do", "")
}

pub fn render_qui_help() -> String {
    render_help_for(&QUI, "do qui", "qui")
}

fn render_help_for(command: &'static CommandSpec, usage_path: &str, option_prefix: &str) -> String {
    let mut out = String::new();
    if command.subcommands.is_empty() {
        out.push_str(&format!("usage: {usage_path} [options]\n\n"));
    } else {
        out.push_str(&format!("usage: {usage_path} <command> [options]\n\n"));
    }

    if !command.subcommands.is_empty() {
        out.push_str("commands:\n");
        let mut lines = Vec::new();
        collect_command_lines(command, 0, &mut lines);
        let max_width = lines
            .iter()
            .map(|(indent, synopsis, _)| indent + synopsis.len())
            .max()
            .unwrap_or(0)
            .max(28);
        for (indent, synopsis, help) in lines {
            let width = indent + synopsis.len();
            let padding = max_width.saturating_sub(width) + 2;
            out.push_str(&format!(
                "{:indent$}{synopsis}{:padding$}{help}\n",
                "",
                "",
                indent = indent + 2,
                padding = padding
            ));
        }
        out.push('\n');
    }

    let mut options = String::new();
    render_options_section(&mut options, command, option_prefix);
    if !options.is_empty() {
        out.push_str(&options);
    }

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
    fn root_help_lists_all_commands_and_options() {
        let help = render_help();
        for command in ROOT.subcommands {
            assert!(
                help.contains(command.name),
                "missing command {}",
                command.name
            );
        }
        assert!(help.contains("qui documentation options:"));
        assert!(help.contains("--backend NAME"));
        assert!(help.contains("--sshlogin user@host"));
        assert!(help.contains("completion [bash|zsh|fish]"));
    }

    #[test]
    fn qui_help_is_generated_from_tree() {
        let help = render_qui_help();
        assert!(help.starts_with("usage: do qui <command> [options]"));
        assert!(help.contains("documentation [options]"));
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
