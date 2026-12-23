//! Installs Vale and the Google style, and runs Vale over the prose.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const VALE_VERSION: &str = "3.30.0";
pub const GOOGLE_STYLE_VERSION: &str = "0.7.2";
/// SHA-256 of github.com/vale-cli/Google/archive/refs/tags/v0.7.2.tar.gz.
pub const GOOGLE_STYLE_SHA256: &str =
    "20afc689f1f46142332a464e351f3db9718024d47875394c90aac6dc48a7c0b8";
/// (`std::env::consts::OS`, `ARCH`, asset name, SHA-256 from `vale_3.30.0_checksums.txt`)
pub const VALE_ASSETS: [(&str, &str, &str, &str); 6] = [
    (
        "linux",
        "x86_64",
        "vale_3.30.0_Linux_64-bit.tar.gz",
        "7405d6da97dc2484650a96fefad003f844ff968def2d7a816e6953f001ab4819",
    ),
    (
        "linux",
        "aarch64",
        "vale_3.30.0_Linux_arm64.tar.gz",
        "0ca729cfa7bf51f92033c7524a1c8ec9dfe8f6636935de0dc87d8a77ff5b0584",
    ),
    (
        "macos",
        "x86_64",
        "vale_3.30.0_macOS_64-bit.tar.gz",
        "8e2f00a4b64a211b47ec97303c15cea6ded191d83baf3d548782194fbc4523fa",
    ),
    (
        "macos",
        "aarch64",
        "vale_3.30.0_macOS_arm64.tar.gz",
        "c8680746aef073cbb35d84b4e56de5c0d62d03e6d8b7eb6335410c145731cfdc",
    ),
    (
        "windows",
        "x86_64",
        "vale_3.30.0_Windows_64-bit.zip",
        "83d386e01822990132e40cdaa7290f72dd06622b3198b49ebfcfc6ef915dcf6d",
    ),
    (
        "windows",
        "aarch64",
        "vale_3.30.0_Windows_arm64.zip",
        "17fe9b6aadbabb75146a380591e593886b18a8eb80a68aaf548af27bfa833516",
    ),
];

/// The paths that Vale checks when the caller names none.
pub const VALE_PATHS: &[&str] = &[
    "README.md",
    "AGENTS.md",
    "CLAUDE.md",
    "CONTRIBUTING.md",
    "GOVERNANCE.md",
    "SECURITY.md",
    "CHANGELOG.md",
    ".github",
    "docs",
    "standard",
    "templates",
    "skills",
    "tools",
];

/// The paths that Vale leaves out. This is the only place that lists them.
/// Each entry has a comment with its kind and its reason. The globs start
/// with `**/`, so absolute paths match too. A star in `\x2a` form keeps `/*`
/// out of the string literal, where Vale would read it as a comment start.
pub const VALE_EXCLUDE: &[&str] = &[
    // Dated working records: a date in the file name or in the first heading,
    // and the project does not update them after the work. They keep the words
    // of their day. `docs/superpowers/remaining.md` stays in scope: it is a
    // list that the project updates.
    "**/docs/superpowers/plans/\x2a*",
    "**/docs/superpowers/specs/\x2a*",
    "**/docs/superpowers/research/\x2a*",
    "**/docs/superpowers/follow-ups.md",
    // Generated text: `uss report` writes the audit files.
    "**/.uss/audits/\x2a*",
    // Generated text: the test data of `uss` holds output that tests compare.
    "**/tools/uss/src/testdata/\x2a*",
    // Text copied word for word from the Contributor Covenant.
    "**/CODE_OF_CONDUCT.md",
];

/// The asset name and checksum of Vale for one system, or `None`.
#[must_use]
pub fn vale_asset(os: &str, arch: &str) -> Option<(&'static str, &'static str)> {
    VALE_ASSETS
        .iter()
        .find(|asset| asset.0 == os && asset.1 == arch)
        .map(|asset| (asset.2, asset.3))
}

/// The SHA-256 of some bytes, as lowercase hex.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0xf])
        .filter_map(|digit| char::from_digit(digit.into(), 16))
        .collect()
}

/// Turns the result of a removal into an error that names the path. A path that
/// is already gone is no error.
fn removed(result: std::io::Result<()>, path: &Path) -> Result<(), String> {
    match result {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("Cannot remove {}: {error}", path.display()))
        }
        _ => Ok(()),
    }
}

/// Removes a file, if it exists.
fn remove_file(path: &Path) -> Result<(), String> {
    removed(std::fs::remove_file(path), path)
}

/// Removes a directory with its contents, if it exists.
fn remove_dir(path: &Path) -> Result<(), String> {
    removed(std::fs::remove_dir_all(path), path)
}

/// Adds the error of a cleanup to the message of the failure before it.
fn with_cleanup(message: String, cleanup: Result<(), String>) -> String {
    match cleanup {
        Ok(()) => message,
        Err(error) => format!("{message} {error}"),
    }
}

/// Prints the error of a cleanup that the installation does not need.
fn warn(cleanup: Result<(), String>) {
    if let Err(error) = cleanup {
        eprintln!("warning: {error}");
    }
}

/// Checks the SHA-256 of a file. The error names the file and both checksums.
pub fn verify_sha256(path: &Path, expected: &str) -> Result<(), String> {
    let bytes =
        std::fs::read(path).map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let actual = sha256_hex(&bytes);
    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "Checksum mismatch for {}: expected {expected}, got {actual}.",
            path.display()
        ))
    }
}

/// The tar program. On Windows it is the system tar, which reads zip files.
fn tar_program() -> PathBuf {
    if cfg!(windows) {
        let system_root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        Path::new(&system_root).join("System32").join("tar.exe")
    } else {
        PathBuf::from("tar")
    }
}

/// Downloads a URL to a file with curl.
fn download(url: &str, file: &Path) -> Result<(), String> {
    let status = Command::new("curl")
        .args(["-sSfL", "-o"])
        .arg(file)
        .arg(url)
        .status()
        .map_err(|error| format!("Cannot run curl: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(with_cleanup(
            format!("Cannot download {url}."),
            remove_file(file),
        ))
    }
}

/// Downloads a file, and keeps it only when its checksum matches.
fn fetch_verified(url: &str, file: &Path, sha256: &str) -> Result<(), String> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Cannot create {}: {error}", parent.display()))?;
    }
    download(url, file)?;
    verify_sha256(file, sha256).map_err(|error| with_cleanup(error, remove_file(file)))
}

/// Unpacks an archive into an empty directory.
fn extract(archive: &Path, into: &Path) -> Result<(), String> {
    remove_dir(into)?;
    std::fs::create_dir_all(into)
        .map_err(|error| format!("Cannot create {}: {error}", into.display()))?;
    let flags = if archive.extension().is_some_and(|ext| ext == "zip") {
        "-xf"
    } else {
        "-xzf"
    };
    let status = Command::new(tar_program())
        .arg(flags)
        .arg(archive)
        .arg("-C")
        .arg(into)
        .status()
        .map_err(|error| format!("Cannot run tar: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(with_cleanup(
            format!("Cannot unpack {}.", archive.display()),
            remove_dir(into),
        ))
    }
}

/// Installs Vale under `.tools/vale/3.30.0/` when missing; returns the binary.
pub fn install_vale(root: &Path) -> Result<PathBuf, String> {
    let dir = root.join(".tools").join("vale").join(VALE_VERSION);
    let binary = dir.join(format!("vale{}", std::env::consts::EXE_SUFFIX));
    if binary.exists() {
        return Ok(binary);
    }
    let (asset, sha256) =
        vale_asset(std::env::consts::OS, std::env::consts::ARCH).ok_or_else(|| {
            format!(
                "No Vale {VALE_VERSION} release for {} {}.",
                std::env::consts::OS,
                std::env::consts::ARCH
            )
        })?;
    let downloads = root.join(".tools").join("downloads");
    let archive = downloads.join(asset);
    println!("==> install Vale {VALE_VERSION}");
    fetch_verified(
        &format!("https://github.com/vale-cli/vale/releases/download/v{VALE_VERSION}/{asset}"),
        &archive,
        sha256,
    )?;
    let partial = dir.with_file_name(format!("{VALE_VERSION}.partial"));
    let extracted = extract(&archive, &partial);
    // Nothing reuses the archive: the binary in `dir` is the cache.
    warn(remove_file(&archive));
    extracted?;
    remove_dir(&dir)?;
    std::fs::rename(&partial, &dir)
        .map_err(|error| format!("Cannot move {}: {error}", partial.display()))?;
    if binary.exists() {
        Ok(binary)
    } else {
        Err(with_cleanup(
            format!("{asset} holds no {}.", binary.display()),
            remove_dir(&dir),
        ))
    }
}

/// Copies a directory with its contents.
fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to)
        .map_err(|error| format!("Cannot create {}: {error}", to.display()))?;
    let entries = std::fs::read_dir(from)
        .map_err(|error| format!("Cannot read {}: {error}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("Cannot read {}: {error}", from.display()))?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)
                .map_err(|error| format!("Cannot copy {}: {error}", entry.path().display()))?;
        }
    }
    Ok(())
}

/// Puts the Google style in `.vale/styles/Google/` when its `.version` file
/// does not hold `0.7.2`. Keeps the archive in `.tools/` for the CI cache.
pub fn install_google_style(root: &Path) -> Result<(), String> {
    let style = root.join(".vale").join("styles").join("Google");
    let marker = style.join(".version");
    if std::fs::read_to_string(&marker).is_ok_and(|text| text.trim() == GOOGLE_STYLE_VERSION) {
        return Ok(());
    }
    let archive = root
        .join(".tools")
        .join("downloads")
        .join(format!("google-style-{GOOGLE_STYLE_VERSION}.tar.gz"));
    if verify_sha256(&archive, GOOGLE_STYLE_SHA256).is_err() {
        println!("==> install the Google style {GOOGLE_STYLE_VERSION}");
        fetch_verified(
            &format!(
                "https://github.com/vale-cli/Google/archive/refs/tags/v{GOOGLE_STYLE_VERSION}.tar.gz"
            ),
            &archive,
            GOOGLE_STYLE_SHA256,
        )?;
    }
    let unpacked = root.join(".tools").join("google-style.partial");
    extract(&archive, &unpacked)?;
    let source = unpacked
        .join(format!("Google-{GOOGLE_STYLE_VERSION}"))
        .join("Google");
    if !source.is_dir() {
        return Err(with_cleanup(
            format!("{} holds no Google directory.", archive.display()),
            remove_dir(&unpacked),
        ));
    }
    remove_dir(&style)?;
    copy_dir(&source, &style)?;
    warn(remove_dir(&unpacked));
    std::fs::write(&marker, GOOGLE_STYLE_VERSION)
        .map_err(|error| format!("Cannot write {}: {error}", marker.display()))
}

/// The arguments of Vale: the pinned configuration and no global one, then
/// `args`, the exclusions and the paths (`VALE_PATHS` when `paths` is empty).
/// `--no-global` and `--config` keep the configuration and the styles of the
/// user (`VALE_CONFIG_PATH`, `~/.vale.ini`) out of the check.
fn vale_arguments(root: &Path, args: &[String], paths: &[String]) -> Vec<String> {
    let mut all = vec![
        "--no-global".to_string(),
        format!("--config={}", root.join(".vale.ini").display()),
    ];
    all.extend(args.iter().cloned());
    all.push(format!("--glob=!{{{}}}", VALE_EXCLUDE.join(",")));
    if paths.is_empty() {
        all.extend(VALE_PATHS.iter().map(ToString::to_string));
    } else {
        all.extend(paths.iter().cloned());
    }
    all
}

/// The Markdown and Rust files in `git ls-files -z` output (NUL-separated)
/// for which `exists` is true. Git still lists a tracked file that was
/// deleted but not staged, and Vale stops with error E100 on a path that does
/// not exist.
fn lintable_files(listing: &[u8], exists: impl Fn(&str) -> bool) -> Vec<String> {
    String::from_utf8_lossy(listing)
        .split_terminator('\0')
        .filter(|path| {
            Path::new(path)
                .extension()
                .is_some_and(|ext| ext == "md" || ext == "rs")
        })
        .filter(|path| exists(path))
        .map(ToString::to_string)
        .collect()
}

/// The files of `VALE_PATHS` that Git tracks and that exist. The check reads
/// only what the repository holds, so a file that Git does not track, such as
/// a private note on one computer, never changes the result.
fn tracked_files(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z", "--"])
        .args(VALE_PATHS)
        .output()
        .map_err(|error| format!("Cannot run git: {error}"))?;
    if !output.status.success() {
        return Err("git ls-files failed.".to_string());
    }
    let files = lintable_files(&output.stdout, |path| root.join(path).is_file());
    if files.is_empty() {
        return Err("git ls-files lists no file of VALE_PATHS.".to_string());
    }
    Ok(files)
}

/// Installs both, then runs Vale with `.vale.ini` over `paths`, or over the
/// tracked files of `VALE_PATHS` when `paths` is empty, minus `VALE_EXCLUDE`,
/// with `args` before the paths. Returns Vale's exit status and its standard
/// output.
pub fn vale(root: &Path, args: &[String], paths: &[String]) -> Result<(i32, String), String> {
    let binary = install_vale(root)?;
    install_google_style(root)?;
    let listed;
    let paths = if paths.is_empty() {
        listed = tracked_files(root)?;
        &listed[..]
    } else {
        paths
    };
    let mut command = Command::new(&binary);
    command
        .current_dir(root)
        .env_remove("VALE_CONFIG_PATH")
        .env_remove("VALE_STYLES_PATH")
        .env_remove("VALE_GRAMMARS_PATH")
        .args(vale_arguments(root, args, paths));
    let output = command
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|error| format!("Cannot run {}: {error}", binary.display()))?;
    Ok((
        output.status.code().unwrap_or(1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    ))
}

/// True when the prose check fails: Vale exited with a status other than 0,
/// or printed a line.
fn prose_failed(status: i32, output: &str) -> bool {
    status != 0 || output.lines().any(|line| !line.trim().is_empty())
}

/// Checks the prose with Vale at the warning level and above. Fails on a
/// nonzero exit status or on any output line, and prints the lines first.
///
/// Vale 3.30.0 exits with 1 only when it finds an error, and with 2 on a
/// document error (`cmd/vale/main.go`, the `exit` closure near line 208:
/// `hasErrors` with no `NoExit` flag gives 1). A run with only warnings exits with
/// 0, so the output decides. Vale prints its W101 warning (no Rust grammar)
/// on standard error, so standard output stays empty when the prose is clean.
pub fn check_prose(root: &Path) -> Result<(), String> {
    let args = ["--output=line", "--minAlertLevel=warning"].map(String::from);
    let (status, output) = vale(root, &args, &[])?;
    if prose_failed(status, &output) {
        print!("{output}");
        Err(format!(
            "Vale found problems in the prose (exit status {status})."
        ))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        lintable_files, prose_failed, remove_dir, remove_file, sha256_hex, vale_arguments,
        vale_asset, verify_sha256, with_cleanup,
    };
    use std::path::Path;

    #[test]
    fn prose_failed_judges_status_and_output() {
        assert!(!prose_failed(0, ""));
        assert!(!prose_failed(0, "\n  \n"));
        assert!(prose_failed(1, ""));
        assert!(prose_failed(2, ""));
        assert!(prose_failed(
            0,
            "a.md:1:1:Google.Will:Avoid using 'will'.\n"
        ));
    }

    #[test]
    fn vale_arguments_pin_the_configuration() {
        let all = vale_arguments(Path::new("/r"), &["--output=line".to_string()], &[]);
        assert_eq!(all[0], "--no-global");
        assert!(all[1].starts_with("--config=") && all[1].ends_with(".vale.ini"));
        assert_eq!(all[2], "--output=line");
        assert!(all[3].starts_with("--glob=!{**/docs/superpowers/plans"));
        assert!(all.contains(&"README.md".to_string()));
        let named = vale_arguments(Path::new("/r"), &[], &["x.md".to_string()]);
        assert_eq!(named.last().map(String::as_str), Some("x.md"));
        assert!(!named.contains(&"README.md".to_string()));
    }

    #[test]
    fn lintable_files_splits_on_nul_and_keeps_prose_and_rust() {
        let listing = b"README.md\0docs/a b.md\0tools/x.rs\0.github/ci.yml\0LICENSE\0";
        assert_eq!(
            lintable_files(listing, |_| true),
            ["README.md", "docs/a b.md", "tools/x.rs"]
        );
        assert_eq!(lintable_files(b"", |_| true).len(), 0);
        assert_eq!(lintable_files(b"LICENSE\0", |_| true).len(), 0);
    }

    #[test]
    fn lintable_files_drops_paths_that_do_not_exist() {
        let listing = b"README.md\0docs/gone.md\0tools/x.rs\0";
        assert_eq!(
            lintable_files(listing, |path| path != "docs/gone.md"),
            ["README.md", "tools/x.rs"]
        );
    }

    #[test]
    fn vale_asset_covers_ci_systems() {
        assert_eq!(
            vale_asset("linux", "x86_64").map(|a| a.0),
            Some("vale_3.30.0_Linux_64-bit.tar.gz")
        );
        assert_eq!(
            vale_asset("linux", "aarch64").map(|a| a.0),
            Some("vale_3.30.0_Linux_arm64.tar.gz")
        );
        assert_eq!(
            vale_asset("macos", "x86_64").map(|a| a.0),
            Some("vale_3.30.0_macOS_64-bit.tar.gz")
        );
        assert_eq!(
            vale_asset("macos", "aarch64").map(|a| a.0),
            Some("vale_3.30.0_macOS_arm64.tar.gz")
        );
        assert_eq!(
            vale_asset("windows", "x86_64").map(|a| a.0),
            Some("vale_3.30.0_Windows_64-bit.zip")
        );
        assert_eq!(
            vale_asset("windows", "aarch64").map(|a| a.0),
            Some("vale_3.30.0_Windows_arm64.zip")
        );
        assert_eq!(vale_asset("freebsd", "x86_64"), None);
    }

    #[test]
    fn sha256_of_abc() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn sha256_of_empty() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn removal_of_a_missing_path_is_no_error() {
        let path = std::env::temp_dir().join("xtask-vale-no-such-path");
        assert_eq!(remove_file(&path), Ok(()));
        assert_eq!(remove_dir(&path), Ok(()));
    }

    #[test]
    fn a_failed_removal_names_the_path() {
        let path = std::env::temp_dir().join("xtask-vale-not-a-file-test");
        std::fs::create_dir_all(&path).expect("make the test directory");
        let error = remove_file(&path).expect_err("a directory is not a file");
        std::fs::remove_dir(&path).expect("remove the test directory");
        assert!(error.contains("xtask-vale-not-a-file-test"));
        assert_eq!(
            with_cleanup("Cannot download x.".to_string(), Err(error.clone())),
            format!("Cannot download x. {error}")
        );
    }

    #[test]
    fn verify_sha256_rejects_mismatch() {
        let path = std::env::temp_dir().join("xtask-vale-mismatch-test.txt");
        std::fs::write(&path, b"abc").expect("write the test file");
        let wrong = "0".repeat(64);
        let error = verify_sha256(&path, &wrong).expect_err("a wrong checksum fails");
        std::fs::remove_file(&path).expect("remove the test file");
        assert!(error.contains(&wrong));
        assert!(error.contains("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
        assert!(error.contains("xtask-vale-mismatch-test.txt"));
    }
}
