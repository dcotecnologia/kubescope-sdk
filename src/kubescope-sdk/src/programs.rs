//! Find a program of the person's computer, even where the app's own path does not
//! reach it, ported from `kubescope.sdk.programs`.
//!
//! An app started from the Start menu, or before an installation, has a shorter
//! path than a terminal, and the installers of these programs often put them in a
//! folder of the person that is on no path at all.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// Where Rancher Desktop keeps kubectl and helm, inside its folder.
const RANCHER_BIN: [&str; 4] = ["resources", "resources", "win32", "bin"];

/// The full path of a program found on `path_var`, like `which`.
pub fn find_program_in(program: &str, path_var: &OsStr) -> Option<PathBuf> {
    let extensions: Vec<String> = if cfg!(windows) {
        let list = std::env::var("PATHEXT").unwrap_or_else(|_| ".EXE;.CMD;.BAT".into());
        std::iter::once(String::new())
            .chain(list.split(';').map(String::from))
            .collect()
    } else {
        vec![String::new()]
    };
    for folder in std::env::split_paths(path_var) {
        for extension in &extensions {
            let candidate = folder.join(format!("{program}{extension}"));
            if is_program(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

fn is_program(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
}

/// The path of the person and of the system as Windows keeps it, which is newer
/// than the one an app started before an installation has.
#[cfg(windows)]
fn registry_path() -> Vec<String> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let keys = [
        (HKEY_CURRENT_USER, "Environment"),
        (
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
        ),
    ];
    let mut folders = Vec::new();
    for (root, name) in keys {
        let Ok(key) = RegKey::predef(root).open_subkey(name) else {
            continue;
        };
        if let Ok(value) = key.get_value::<String, _>("Path") {
            folders.extend(
                value
                    .split(';')
                    .filter(|p| !p.is_empty())
                    .map(expand_variables),
            );
        }
    }
    folders
}

/// `%NAME%` replaced by the variable, as `ntpath.expandvars` does.
#[cfg(windows)]
fn expand_variables(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(value) if !name.is_empty() => out.push_str(&value),
                    _ => out.push_str(&rest[start..start + end + 2]),
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(not(windows))]
fn registry_path() -> Vec<String> {
    Vec::new()
}

/// Where these programs may be on Windows: the path Windows keeps now and the
/// folders their installers use.
pub fn windows_folders(
    variable: &dyn Fn(&str) -> Option<String>,
    home: &Path,
    registry: &[String],
) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = registry.iter().map(PathBuf::from).collect();
    let in_home = |parts: &[&str]| {
        parts
            .iter()
            .fold(home.to_path_buf(), |path, part| path.join(part))
    };
    folders.extend([
        // the installer of Claude Code
        in_home(&[".local", "bin"]),
        // its older, local installation
        in_home(&[".claude", "local"]),
        in_home(&[".codex", "packages", "standalone", "current", "bin"]),
        in_home(&[".npm-global"]),
        in_home(&[".bun", "bin"]),
        in_home(&[".cargo", "bin"]),
        in_home(&["scoop", "shims"]),
        in_home(&["bin"]),
        in_home(&["go", "bin"]),
        // kubectl plugins
        in_home(&[".krew", "bin"]),
        in_home(&[".azure-kubelogin"]),
        // Rancher Desktop: kubectl, helm
        in_home(&[".rd", "bin"]),
        in_home(&[".docker", "bin"]),
    ]);
    let rancher =
        |base: &'static str, first: &'static [&'static str]| -> (&'static str, Vec<&'static str>) {
            let mut parts = first.to_vec();
            parts.extend(RANCHER_BIN);
            (base, parts)
        };
    let mut rules: Vec<(&str, Vec<&str>)> = vec![
        // npm install -g
        ("APPDATA", vec!["npm"]),
        ("APPDATA", vec!["pnpm"]),
        ("LOCALAPPDATA", vec!["pnpm"]),
        ("LOCALAPPDATA", vec!["Yarn", "bin"]),
        ("LOCALAPPDATA", vec!["Volta", "bin"]),
        // the Codex installer
        ("LOCALAPPDATA", vec!["Programs", "OpenAI", "Codex", "bin"]),
        ("LOCALAPPDATA", vec!["Programs", "OpenAI", "Codex"]),
        ("LOCALAPPDATA", vec!["Programs", "claude"]),
        ("LOCALAPPDATA", vec!["Programs", "Claude Code"]),
        // the AWS CLI, per user
        ("LOCALAPPDATA", vec!["Programs", "Amazon", "AWSCLIV2"]),
        (
            "LOCALAPPDATA",
            vec!["Google", "Cloud SDK", "google-cloud-sdk", "bin"],
        ),
        ("LOCALAPPDATA", vec!["Microsoft", "WinGet", "Links"]),
        ("PROGRAMDATA", vec!["chocolatey", "bin"]),
        // the AWS CLI, for everyone
        ("PROGRAMFILES", vec!["Amazon", "AWSCLIV2"]),
        ("PROGRAMFILES(X86)", vec!["Amazon", "AWSCLIV2"]),
        (
            "PROGRAMFILES",
            vec!["Google", "Cloud SDK", "google-cloud-sdk", "bin"],
        ),
        (
            "PROGRAMFILES",
            vec!["Microsoft SDKs", "Azure", "CLI2", "wbin"],
        ),
        (
            "PROGRAMFILES(X86)",
            vec!["Microsoft SDKs", "Azure", "CLI2", "wbin"],
        ),
        // kubectl
        ("PROGRAMFILES", vec!["Docker", "Docker", "resources", "bin"]),
        ("PROGRAMFILES", vec!["Kubernetes"]),
        ("PROGRAMFILES", vec!["kubectl"]),
        ("PROGRAMFILES", vec!["helm"]),
        ("PROGRAMFILES", vec!["Helm"]),
    ];
    let (base, parts) = rancher("PROGRAMFILES", &["Rancher Desktop"]);
    rules.push((base, parts));
    let (base, parts) = rancher("LOCALAPPDATA", &["Programs", "Rancher Desktop"]);
    rules.push((base, parts));
    rules.extend([
        ("LOCALAPPDATA", vec!["Programs", "kubectl"]),
        ("LOCALAPPDATA", vec!["Programs", "helm"]),
        ("PROGRAMFILES", vec!["Oracle", "OCI CLI"]),
        ("LOCALAPPDATA", vec!["Programs", "Oracle", "OCI CLI"]),
        ("PROGRAMFILES", vec!["nodejs"]),
        ("PROGRAMFILES", vec!["nodejs", "node_modules", ".bin"]),
        ("PROGRAMFILES", vec!["Claude"]),
        ("PROGRAMFILES", vec!["OpenAI", "Codex", "bin"]),
    ]);
    for (name, parts) in rules {
        if let Some(base) = variable(name).filter(|b| !b.is_empty()) {
            folders.push(
                parts
                    .iter()
                    .fold(PathBuf::from(base), |path, part| path.join(part)),
            );
        }
    }
    let mut seen = std::collections::HashSet::new();
    folders.retain(|folder| seen.insert(folder.clone()));
    folders
}

/// The full path of a program: on the path of the system or, on Windows, in the
/// folders its installers use.
pub fn find_program(program: &str) -> Option<PathBuf> {
    let on_path = std::env::var_os("PATH").and_then(|path| find_program_in(program, &path));
    if on_path.is_some() {
        return on_path;
    }
    if !cfg!(windows)
        || Path::new(program)
            .parent()
            .is_some_and(|p| !p.as_os_str().is_empty())
    {
        return None;
    }
    let folders = windows_folders(&|name| std::env::var(name).ok(), &home(), &registry_path());
    let joined: OsString = std::env::join_paths(folders).ok()?;
    find_program_in(program, &joined)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn script(dir: &Path, name: &str, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(dir.join(name), "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(mode)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_program_is_found_on_the_path_when_it_can_be_run() {
        let one = tempfile::tempdir().unwrap();
        let two = tempfile::tempdir().unwrap();
        script(one.path(), "tool", 0o644);
        script(two.path(), "tool", 0o755);
        let path = std::env::join_paths([one.path(), two.path()]).unwrap();
        assert_eq!(
            find_program_in("tool", &path),
            Some(two.path().join("tool"))
        );
        assert_eq!(find_program_in("other", &path), None);
    }

    #[test]
    fn the_folders_of_the_installers_come_from_the_variables_that_are_set() {
        let variables = |name: &str| match name {
            "LOCALAPPDATA" => Some(r"C:\Local".to_string()),
            "PROGRAMFILES" => Some(String::new()),
            _ => None,
        };
        let folders = windows_folders(
            &variables,
            Path::new("/home/me"),
            &["/registry/bin".to_string()],
        );
        assert_eq!(folders[0], PathBuf::from("/registry/bin"));
        assert!(folders.contains(&PathBuf::from("/home/me/.local/bin")));
        assert!(folders.contains(&PathBuf::from(r"C:\Local").join("Yarn").join("bin")));
        assert!(
            folders.contains(
                &PathBuf::from(r"C:\Local")
                    .join("Programs")
                    .join("Rancher Desktop")
                    .join("resources")
                    .join("resources")
                    .join("win32")
                    .join("bin")
            )
        );
        assert!(
            !folders
                .iter()
                .any(|f| f.starts_with("Helm") || f.ends_with("nodejs"))
        );
        let mut unique = folders.clone();
        unique.dedup();
        assert_eq!(unique.len(), folders.len());
    }
}
