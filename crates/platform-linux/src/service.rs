//! Installs `quietboxd` as a service of the running init system. Everything here needs root,
//! except `installed`.
use std::{fs, io, os::unix::fs::PermissionsExt, path::Path, process::{Command, Stdio}};

/// Root must not run a program from a folder the user can write to, so it gets its own copy. The second place is for
/// systems with a read-only /usr, like SteamOS, which also keeps /opt and systemd services when it updates.
const DAEMONS: [&str; 2] = ["/usr/local/bin/quietboxd", "/opt/quietbox/quietboxd"];

/// Only root can write to the copy of a distribution package, and upgrades replace it, so it runs from where it is.
const PACKAGED: &str = "/usr/bin/quietboxd";

/// NixOS takes services only from its configuration; the module in flake.nix adds ours.
fn declarative() -> bool {
    Path::new("/etc/NIXOS").exists()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Init {
    Systemd,
    OpenRc,
    Runit(&'static str, &'static str),
    S6,
    Dinit,
}

fn detect() -> Option<Init> {
    let has = |p| Path::new(p).exists();
    Some(if has("/run/systemd/system") {
        Init::Systemd
    } else if has("/run/openrc") {
        Init::OpenRc
    } else if has("/run/dinitctl") {
        Init::Dinit
    } else if has("/run/s6-rc") {
        Init::S6
    } else if has("/run/runit/service") {
        Init::Runit("/etc/runit/sv", "/run/runit/service") // Artix
    } else if has("/var/service") {
        Init::Runit("/etc/sv", "/var/service") // Void
    } else {
        return None;
    })
}

fn sh(commands: &[&str]) -> io::Result<()> {
    for c in commands {
        let mut words = c.split(' ');
        let out = Command::new(words.next().unwrap_or_default()).args(words).stdin(Stdio::null()).output()?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(io::Error::other(format!("{c}: {}", err.lines().next().unwrap_or("failed"))));
        }
    }
    Ok(())
}

impl Init {
    /// Path, content and mode. The first one tells whether the service is installed.
    fn files(self, config: &str, daemon: &str) -> io::Result<Vec<(String, String, u32)>> {
        if !config.starts_with('/') || !config.bytes().all(|c| c.is_ascii_alphanumeric() || b"/._-+".contains(&c)) {
            return Err(io::Error::other(format!("'{config}' cannot be used in a service file")));
        }
        let run = format!("{daemon} run --config {config}");
        let script = format!("#!/bin/sh\nexec {run} 2>&1\n");
        Ok(match self {
            Init::Systemd => vec![(
                "/etc/systemd/system/quietbox.service".into(),
                format!(
                    "[Unit]
Description=quietbox DPI bypass
After=network.target

[Service]
ExecStart={run}
Restart=on-failure
RestartSec=2
CapabilityBoundingSet=CAP_NET_ADMIN CAP_NET_RAW CAP_DAC_READ_SEARCH
RestrictAddressFamilies=AF_NETLINK AF_UNIX AF_INET AF_INET6
NoNewPrivileges=true
ProtectSystem=full
ProtectHome=read-only
PrivateTmp=true
ProtectKernelLogs=true
ProtectControlGroups=true
MemoryDenyWriteExecute=true
LockPersonality=true
RestrictRealtime=true

[Install]
WantedBy=multi-user.target
"
                ),
                0o644,
            )],
            Init::OpenRc => vec![(
                "/etc/init.d/quietbox".into(),
                format!(
                    "#!/sbin/openrc-run
description=\"quietbox DPI bypass\"
supervisor=supervise-daemon
command=\"{daemon}\"
command_args=\"run --config {config}\"

depend() {{
	after firewall
}}
"
                ),
                0o755,
            )],
            Init::Runit(sv, _) => vec![(format!("{sv}/quietbox/run"), script, 0o755)],
            Init::S6 => vec![
                ("/etc/s6/adminsv/quietbox/run".into(), script, 0o755),
                ("/etc/s6/adminsv/quietbox/type".into(), "longrun\n".into(), 0o644),
            ],
            Init::Dinit => vec![("/etc/dinit.d/quietbox".into(), format!("type = process\ncommand = {run}\nrestart = true\n"), 0o644)],
        })
    }

    fn start(self) -> io::Result<()> {
        match self {
            Init::Systemd => sh(&["systemctl daemon-reload", "systemctl enable quietbox", "systemctl restart quietbox"]),
            Init::OpenRc => sh(&["rc-update add quietbox default", "rc-service quietbox restart"]),
            Init::Runit(sv, enabled) => {
                let link = Path::new(enabled).join("quietbox");
                if link.exists() { sh(&["sv restart quietbox"]) } else { std::os::unix::fs::symlink(Path::new(sv).join("quietbox"), link) }
            }
            Init::S6 => {
                sh(&["s6 repo sync", "s6 set enable quietbox", "s6 set commit", "s6 live install"])?;
                let _ = sh(&["s6 live stop quietbox"]); // an older version may be running
                sh(&["s6 live start quietbox"])
            }
            Init::Dinit => {
                // fails when it was not loaded yet
                let _ = sh(&["dinitctl stop quietbox"]);
                let _ = sh(&["dinitctl reload quietbox"]);
                sh(&["dinitctl enable quietbox", "dinitctl start quietbox"])
            }
        }
    }

    fn stop(self) -> io::Result<()> {
        match self {
            Init::Systemd => sh(&["systemctl disable --now quietbox"]),
            Init::OpenRc => sh(&["rc-service quietbox stop", "rc-update del quietbox default"]),
            Init::Runit(_, enabled) => {
                sh(&["sv down quietbox"])?;
                fs::remove_file(Path::new(enabled).join("quietbox"))
            }
            Init::S6 => sh(&["s6 live stop quietbox", "s6 set disable quietbox"]),
            Init::Dinit => sh(&["dinitctl stop quietbox", "dinitctl disable quietbox"]),
        }
    }
}

fn supported() -> io::Result<Init> {
    detect().ok_or_else(|| io::Error::other("this init system is not supported"))
}

pub fn installed() -> bool {
    detect().and_then(|i| i.files("/x", "").ok()).is_some_and(|f| Path::new(&f[0].0).exists())
        && (declarative() || DAEMONS.iter().chain([&PACKAGED]).any(|d| Path::new(d).exists()))
}

/// Fails early where `install` could not work.
pub fn check() -> io::Result<()> {
    supported()?;
    if declarative() && !installed() {
        return Err(io::Error::other("add services.quietbox to your NixOS configuration first"));
    }
    Ok(())
}

/// Replaces the file instead of writing into it: it may be a running program.
fn put(path: &str, content: &[u8], mode: u32) -> io::Result<()> {
    if let Some(dir) = Path::new(path).parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = format!("{path}.new");
    fs::write(&tmp, content)?;
    fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))?;
    fs::rename(tmp, path)
}

fn copy_daemon() -> io::Result<&'static str> {
    let program = fs::read("/proc/self/exe")?;
    let [first, second] = DAEMONS;
    match put(first, &program, 0o755) {
        Ok(()) => Ok(first),
        Err(e) if e.kind() == io::ErrorKind::ReadOnlyFilesystem => put(second, &program, 0o755).map(|_| second),
        Err(e) => Err(e),
    }
}

pub fn install(config: &str) -> io::Result<()> {
    let init = supported()?;
    if declarative() {
        return sh(&["systemctl restart quietbox"]);
    }
    let daemon = if std::env::current_exe()? == Path::new(PACKAGED) { PACKAGED } else { copy_daemon()? };
    let files = init.files(config, daemon)?;
    for (path, content, mode) in files {
        put(&path, content.as_bytes(), mode)?;
    }
    init.start()
}

pub fn uninstall() -> io::Result<()> {
    let init = supported()?;
    if declarative() {
        return Err(io::Error::other("remove services.quietbox from your NixOS configuration"));
    }
    init.stop()?;
    for (path, ..) in init.files("/x", "")? {
        fs::remove_file(&path)?;
        let dir = Path::new(&path).parent().expect("has a directory");
        if dir.ends_with("quietbox") {
            let _ = fs::remove_dir(dir); // not empty yet, or the supervisor keeps state in it
        }
    }
    match init {
        Init::Systemd => sh(&["systemctl daemon-reload"])?,
        Init::S6 => sh(&["s6 repo sync", "s6 set commit", "s6 live install"])?,
        _ => {}
    }
    for d in DAEMONS.iter().filter(|d| Path::new(d).exists()) {
        fs::remove_file(d)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_init_runs_the_daemon() {
        for i in [Init::Systemd, Init::OpenRc, Init::Runit("/etc/sv", "/var/service"), Init::S6, Init::Dinit] {
            let files = i.files("/home/a/quietbox.toml", DAEMONS[1]).unwrap();
            assert!(files[0].1.contains(DAEMONS[1]) && files[0].1.contains("run --config /home/a/quietbox.toml"));
            assert!(files.iter().all(|f| f.1.starts_with("#!") == (f.2 == 0o755)));
            assert!(i.files("/x\nExecStart=/bin/evil", DAEMONS[0]).is_err());
        }
    }
}
