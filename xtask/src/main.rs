use std::env;
use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const DEFAULT_LOGIN: &str = "defaultuser@172.28.172.1";
const ICON_SIZES: [&str; 4] = ["86x86", "108x108", "128x128", "172x172"];

struct Manifest {
    id: String,
    name: String,
    summary: String,
    version: String,
    license: String,
    target: String,
    linker: String,
    sysroot: String,
    bin: String,
    desktop_backend: String,
    login: String,
}

impl Manifest {
    fn load() -> Result<Self, String> {
        let path = project_root().join("template.toml");
        let text =
            fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        let get = |section: &str, key: &str, default: &str| {
            field(&text, section, key).unwrap_or_else(|| default.to_string())
        };
        Ok(Self {
            id: get("app", "id", "quick-ui"),
            name: get("app", "name", "Qui example"),
            summary: get(
                "app",
                "summary",
                "Swipe-only monochrome declarative menu template for Sailfish OS",
            ),
            version: get("app", "version", "0.1.0"),
            license: get("app", "license", "MIT"),
            target: get("build", "target", "aarch64-unknown-linux-gnu"),
            linker: get("build", "linker", "aarch64-linux-gnu-gcc"),
            sysroot: get("build", "sysroot", "sysroot"),
            bin: get("build", "bin", "quick-ui"),
            desktop_backend: get("desktop", "backend", "sdl2"),
            login: get("device", "login", DEFAULT_LOGIN),
        })
    }
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask must live inside the template")
        .to_path_buf()
}

fn target_dir() -> PathBuf {
    env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| project_root().join("target"))
}

fn field(text: &str, section: &str, key: &str) -> Option<String> {
    let mut in_section = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_section = line == format!("[{section}]");
            continue;
        }
        if !in_section || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == key {
                let mut v = v.trim();
                if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 {
                    v = &v[1..v.len() - 1];
                }
                return Some(v.to_string());
            }
        }
    }
    None
}

fn option(args: &[String], names: &[&str]) -> Option<String> {
    for (i, arg) in args.iter().enumerate() {
        if names.contains(&arg.as_str()) {
            return args.get(i + 1).cloned();
        }
        for name in names {
            if let Some(value) = arg.strip_prefix(&format!("{name}=")) {
                return Some(value.to_string());
            }
        }
    }
    None
}

fn has(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn prompt(label: &str, hidden: bool, default: Option<&str>) -> String {
    if hidden {
        let _ = Command::new("stty").arg("-echo").status();
    }
    print!("{label}");
    if let Some(d) = default {
        print!(" [{d}]");
    }
    print!(": ");
    let _ = io::stdout().flush();

    let mut line = String::new();
    let _ = io::stdin().lock().read_line(&mut line);
    if hidden {
        let _ = Command::new("stty").arg("echo").status();
        println!();
    }
    let value = line.trim();
    if value.is_empty() {
        default.unwrap_or("").to_string()
    } else {
        value.to_string()
    }
}

fn run(mut cmd: Command, display: &str, dry: bool) -> Result<(), String> {
    println!("$ {display}");
    if dry {
        return Ok(());
    }
    let status = cmd.status().map_err(|e| format!("{display}: {e}"))?;
    if !status.success() {
        return Err(format!("command failed: {display} ({status})"));
    }
    Ok(())
}

fn cargo(root: &Path, args: &[&str], m: Option<&Manifest>, dry: bool) -> Result<(), String> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root);
    cmd.args(args);
    if let Some(m) = m {
        let sysroot = root.join(&m.sysroot).join("usr/lib64");
        if !dry && !sysroot.exists() {
            return Err(format!("missing sysroot lib dir: {}", sysroot.display()));
        }
        let old = env::var("RUSTFLAGS").unwrap_or_default();
        cmd.env("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER", &m.linker);
        cmd.env(
            "RUSTFLAGS",
            format!("{} -L native={}", old, sysroot.display()).trim(),
        );
    }
    run(cmd, &format!("cargo {}", args.join(" ")), dry)
}

fn scp_command(login: &str, password: Option<&str>, local: &Path, remote_dir: &str) -> Command {
    let mut cmd = if let Some(pass) = password {
        let mut cmd = Command::new("sshpass");
        cmd.args(["-p", pass]);
        cmd.arg("scp");
        cmd
    } else {
        Command::new("scp")
    };
    cmd.args(["-o", "StrictHostKeyChecking=no", "-o", "ConnectTimeout=10"])
        .arg(local)
        .arg(format!("{login}:{remote_dir}"));
    cmd
}

fn credentials(args: &[String], m: &Manifest) -> Result<(String, Option<String>), String> {
    let login = option(args, &["--sshlogin", "--ssh-login"])
        .unwrap_or_else(|| prompt("SSH login", false, Some(&m.login)));
    if !login.contains('@') {
        return Err(format!("sshlogin must be user@host, got {login:?}"));
    }

    let password = if let Some(pass) = option(args, &["--sshpass", "--ssh-password", "--shhpass"]) {
        eprintln!("warning: a password on the command line is visible to other local users");
        Some(pass)
    } else {
        let pass = prompt("SSH password (empty for key auth)", true, None);
        if pass.is_empty() {
            None
        } else {
            Some(pass)
        }
    };
    Ok((login, password))
}

fn rpm_deploy(args: &[String], m: &Manifest, rpm_path: &Path, dry: bool) -> Result<(), String> {
    let (login, password) = credentials(args, m)?;
    let pass = password.as_deref();
    let remote_tmp = "/tmp";
    let name = rpm_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("bad rpm filename")?;

    let scp = scp_command(&login, pass, rpm_path, &format!("{remote_tmp}/"));
    let shown = if pass.is_some() {
        format!(
            "sshpass -p **** scp {} {login}:{remote_tmp}/",
            rpm_path.display()
        )
    } else {
        format!("scp {} {login}:{remote_tmp}/", rpm_path.display())
    };
    run(scp, &shown, dry)?;

    // Install RPM on device (explicit system package install requested by user).
    // devel-su reads password from stdin on Sailfish.
    let install = if let Some(pass) = pass {
        let escaped = pass.replace('\'', "'\\''");
        format!(
            "set -e; RPM={remote_tmp}/{name}; printf '%s\\n' '{escaped}' | devel-su rpm -Uvh --replacepkgs \"$RPM\"; rm -f \"$RPM\"; echo INSTALLED; rpm -q {id}",
            name = name,
            id = m.id,
            escaped = escaped,
        )
    } else {
        format!(
            "set -e; RPM={remote_tmp}/{name}; devel-su rpm -Uvh --replacepkgs \"$RPM\"; rm -f \"$RPM\"; echo INSTALLED; rpm -q {id}",
            name = name,
            id = m.id,
        )
    };

    let mut cmd = if let Some(pass) = pass {
        let mut cmd = Command::new("sshpass");
        cmd.args(["-p", pass, "ssh"]);
        cmd
    } else {
        Command::new("ssh")
    };
    cmd.args([
        "-o",
        "StrictHostKeyChecking=no",
        "-o",
        "ConnectTimeout=10",
        &login,
        &install,
    ]);
    let shown = format!("ssh {login} 'devel-su rpm -Uvh --replacepkgs {remote_tmp}/{name}'");
    run(cmd, &shown, dry)?;
    if dry {
        println!("dry-run: would install {} on {}", name, login);
    } else {
        println!("installed: {} on {}", name, login);
    }
    Ok(())
}

fn qui_help() {
    println!(
        "usage: do qui <command> [options]\n\n\
 commands:\n\
   documentation [opts]        generate the .qui component reference and open it\n\n\
 documentation options:\n\
   --print                     print Markdown to stdout\n\
   -o, --output FILE           write Markdown to FILE\n\n\
 On a terminal the documentation is ANSI-formatted and paged with less -R."
    );
}

fn qui_documentation(args: &[String]) -> Result<(), String> {
    let docs = quick_ui_compiler::render_markdown_documentation();
    if let Some(output) = option(args, &["--output", "-o"]) {
        let path = PathBuf::from(output);
        if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        fs::write(&path, docs).map_err(|e| format!("write {}: {e}", path.display()))?;
        println!("{}", path.display());
        return Ok(());
    }
    if has(args, "--print") || !io::stdout().is_terminal() {
        print!("{docs}");
        return Ok(());
    }
    let terminal_docs = quick_ui_compiler::render_terminal_documentation();
    let path = target_dir().join("qui-documentation.ansi");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&path, terminal_docs.as_bytes()).map_err(|e| format!("write {}: {e}", path.display()))?;
    match Command::new("less").arg("-R").arg(&path).status() {
        Ok(_) => Ok(()),
        Err(_) => {
            print!("{terminal_docs}");
            Ok(())
        }
    }
}

fn default_desktop(m: &Manifest, bin: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec=/usr/bin/{bin}\nIcon={}\nX-Nemo-Single-Instance=no\n",
        m.name, m.summary, m.id
    )
}

fn rpm_build(args: &[String], m: &Manifest, dry: bool) -> Result<PathBuf, String> {
    let bin = option(args, &["--bin"]).unwrap_or_else(|| m.bin.clone());
    cargo(
        &project_root(),
        &["build", "--release", "--target", &m.target, "--bin", &bin],
        Some(m),
        dry,
    )?;
    let local = target_dir().join(&m.target).join("release").join(&bin);
    if !dry && !local.exists() {
        return Err(format!("built binary not found: {}", local.display()));
    }

    let rpm_root = {
        let r = target_dir().join("rpm");
        if r.is_absolute() {
            r
        } else {
            project_root().join(r)
        }
    };
    let stage = rpm_root
        .join("BUILDROOT")
        .join(format!("{}-{}-1", m.id, m.version));
    let spec_dir = rpm_root.join("SPECS");
    let rpm_dir = rpm_root.join("RPMS/aarch64");
    let mut dirs = vec![
        stage.join("usr/bin"),
        stage.join("usr/share/applications"),
        spec_dir.clone(),
        rpm_dir.clone(),
    ];
    for size in ICON_SIZES {
        dirs.push(stage.join("usr/share/icons/hicolor").join(size).join("apps"));
    }
    for dir in dirs {
        if !dry {
            fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        }
    }

    let desktop_src = project_root().join(format!("{}.desktop", m.id));
    let desktop = fs::read_to_string(&desktop_src)
        .unwrap_or_else(|_| default_desktop(m, &bin))
        .lines()
        .map(|line| {
            if line.starts_with("Exec=") {
                format!("Exec=/usr/bin/{bin}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let desktop_path = stage
        .join("usr/share/applications")
        .join(format!("{}.desktop", m.id));
    let spec_path = spec_dir.join(format!("{}.spec", m.id));

    let icon_root = project_root().join("assets/icons/hicolor");
    let mut icon_install = String::new();
    let mut icon_files = String::new();
    for size in ICON_SIZES {
        let relative = format!("usr/share/icons/hicolor/{size}/apps/{}.png", m.id);
        let source = icon_root.join(size).join("apps").join(format!("{}.png", m.id));
        if !source.exists() {
            return Err(format!("icon not found: {}", source.display()));
        }
        if !dry {
            fs::copy(&source, stage.join(&relative))
                .map_err(|e| format!("stage icon {}: {e}", source.display()))?;
        }
        icon_install.push_str(&format!(
            "install -D -m 0644 %{{_stage}}/{relative} %{{buildroot}}/{relative}\n"
        ));
        icon_files.push_str(&format!("/{relative}\n"));
    }

    let stage_abs = if stage.is_absolute() {
        stage.clone()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(&stage)
    };
    let spec = format!(
        "%global debug_package %{{nil}}\n%global __strip /bin/true\n%define _build_id_links none\n%define _stage {stage}\n\nName: {id}\nVersion: {version}\nRelease: 1\nSummary: {summary}\nLicense: {license}\nExclusiveArch: aarch64\n\n%description\n{summary}\n\n%prep\n\n%build\n\n%install\nmkdir -p %{{buildroot}}/usr/bin\nmkdir -p %{{buildroot}}/usr/share/applications\ninstall -m 0755 %{{_stage}}/usr/bin/{bin} %{{buildroot}}/usr/bin/{bin}\ninstall -m 0644 %{{_stage}}/usr/share/applications/{id}.desktop %{{buildroot}}/usr/share/applications/{id}.desktop\n{icon_install}\n%files\n/usr/bin/{bin}\n/usr/share/applications/{id}.desktop\n{icon_files}",
        stage = stage_abs.display(),
        id = m.id,
        version = m.version,
        summary = m.summary,
        license = m.license,
        bin = bin,
        icon_install = icon_install,
        icon_files = icon_files,
    );

    if !dry {
        fs::copy(&local, stage.join("usr/bin").join(&bin))
            .map_err(|e| format!("stage binary: {e}"))?;
        fs::write(&desktop_path, desktop).map_err(|e| format!("write desktop: {e}"))?;
        fs::write(&spec_path, spec).map_err(|e| format!("write spec: {e}"))?;
        let check = Command::new("rpmbuild")
            .arg("--version")
            .output()
            .map_err(|e| format!("rpmbuild is required: {e}"))?;
        if !check.status.success() {
            return Err(
                "rpmbuild is required (install rpm tooling; no Sailfish SDK needed)".into(),
            );
        }
    }

    let mut cmd = Command::new("rpmbuild");
    cmd.arg("--target")
        .arg("aarch64")
        .arg("--define")
        .arg(format!("_topdir {}", rpm_root.display()))
        .arg("-ba")
        .arg(&spec_path);
    run(
        cmd,
        &format!(
            "rpmbuild --target aarch64 --define '_topdir {}' -ba {}",
            rpm_root.display(),
            spec_path.display()
        ),
        dry,
    )?;
    let out = rpm_dir.join(format!("{}-{}-1.aarch64.rpm", m.id, m.version));
    println!("rpm output: {}", out.display());
    Ok(out)
}

fn help() {
    println!(
        "usage: do <command> [options]\n\n\
 commands:\n\
   check                       backend/compiler tests and workspace static checks\n\
   dev [--backend NAME]        build + run the app on PC (sdl2 default)\n\
   qui documentation [opts]    generate the .qui component reference and open it\n\
   rpm build [--bin NAME]      build aarch64 RPM (no official SDK)\n\
   rpm deploy [opts]           build RPM, copy to phone, install via devel-su/rpm\n\
   completion [bash|zsh|fish]  print shell completion script (default bash)\n\n\
 qui documentation options:\n\
   --print                     print Markdown to stdout instead of terminal view\n\
   -o, --output FILE           write Markdown to FILE\n\n\
 rpm deploy options:\n\
   --sshlogin user@host        skip interactive login prompt\n\
   --sshpass PASS              skip interactive password prompt (alias: --shhpass)\n\
   --bin NAME                  override binary name (default: quick-ui)\n\n\
 check/dev/rpm options:\n\
   --dry-run                   print commands without running them\n\n\
 Without --sshlogin/--sshpass, deploy prompts for both. Empty password means SSH key auth.\n\
 The RPM is installed with devel-su on the phone (system package install)."
    );
}

fn main_run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some((first, rest)) = args.split_first() else {
        help();
        return Ok(());
    };
    if first == "help"
        || first == "--help"
        || first == "-h"
        || has(rest, "--help")
        || has(rest, "-h")
    {
        help();
        return Ok(());
    }
    let cmd = first.as_str();
    let m = Manifest::load()?;
    let dry = has(rest, "--dry-run");
    match cmd {
        "check" => {
            cargo(
                &project_root(),
                &["test", "-p", "quick-ui-backend", "--lib"],
                None,
                dry,
            )?;
            cargo(
                &project_root(),
                &["test", "-p", "quick-ui-compiler"],
                None,
                dry,
            )?;
            cargo(
                &project_root(),
                &["check", "--workspace", "--all-targets"],
                None,
                dry,
            )
        }
        "qui" => {
            let Some(sub) = rest.first() else {
                qui_help();
                return Ok(());
            };
            let subrest = &rest[1..];
            match sub.as_str() {
                "documentation" => qui_documentation(subrest),
                "help" | "--help" | "-h" => {
                    qui_help();
                    Ok(())
                }
                other => Err(format!(
                    "unknown qui subcommand {other:?}; use 'qui help' or 'qui documentation'"
                )),
            }
        }
        "completion" => {
            let shell = rest.first().map(String::as_str).unwrap_or("bash");
            let script = match shell {
                "bash" => include_str!("../../completions/do.bash"),
                "zsh" => include_str!("../../completions/do.zsh"),
                "fish" => include_str!("../../completions/do.fish"),
                other => {
                    return Err(format!(
                        "unsupported shell {other:?}; use bash, zsh, or fish"
                    ))
                }
            };
            print!("{script}");
            Ok(())
        }
        "dev" => {
            let backend = option(rest, &["--backend"]).unwrap_or_else(|| m.desktop_backend.clone());
            let bin = option(rest, &["--bin"]).unwrap_or_else(|| m.bin.clone());
            match backend.as_str() {
                "sdl2" | "sdl" | "native" => {
                    cargo(&project_root(), &["run", "--bin", &bin], None, dry)
                }
                other => Err(format!("backend {other:?} is not supported; use sdl2")),
            }
        }
        "rpm" => {
            let sub = rest.first().map(String::as_str).unwrap_or("build");
            let subrest = if rest.is_empty() {
                &[] as &[String]
            } else {
                &rest[1..]
            };
            match sub {
                "build" => {
                    rpm_build(rest, &m, dry)?;
                    Ok(())
                }
                "deploy" => {
                    let rpm_path = rpm_build(subrest, &m, dry)?;
                    rpm_deploy(subrest, &m, &rpm_path, dry)
                }
                other => Err(format!(
                    "unknown rpm subcommand {other:?}; use 'rpm build' or 'rpm deploy'"
                )),
            }
        }
        other => Err(format!("unknown command {other:?}; try 'do help'")),
    }
}

fn main() -> ExitCode {
    match main_run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
