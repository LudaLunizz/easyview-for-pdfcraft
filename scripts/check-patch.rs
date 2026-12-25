//! Applies patches/0001-viewer-mode.patch to PdfCraft and reports whether it applies.
//!
//! Usage: cargo run -- pinned|main [DIR]
//!   pinned  the PdfCraft commit the patch was made against (must apply)
//!   main    PdfCraft's current main (early warning that the patch needs a rebase)
//!   DIR     keep the patched checkout in DIR/pdfcraft (CI builds it there); without it the
//!           check runs in a temporary folder that is removed afterwards. DIR/pdfcraft
//!           must not exist yet.
//!
//! Exit codes: 0 the patch applies, 3 it does not, 2 wrong use, 1 anything else (a failed fetch).

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

/// The PdfCraft commit the patch is made against (PdfCraft main, 9 Dec 2026); keep in step with the README.
const PINNED: &str = "5a110ea678d657344766eb77a088afb69966627b";
const PDFCRAFT: &str = "https://github.com/storytold/pdfcraft.git";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args, PDFCRAFT) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::from(failure.code())
        }
    }
}

/// Why the check stopped.
#[derive(Debug)]
enum Failure {
    /// Wrong arguments, or a DIR already in use: nothing was touched.
    Usage(String),
    /// A folder could not be made, or git could not be started.
    Io(PathBuf, std::io::Error),
    /// git ran and failed (the fetch, for one).
    Git(String),
    /// The patch does not apply: it needs a rebase.
    NoApply(String),
}

impl Failure {
    /// The exit code: 2 for wrong use, 3 for a patch that does not apply, 1 for anything else.
    fn code(&self) -> u8 {
        match self {
            Self::Usage(_) => 2,
            Self::NoApply(_) => 3,
            Self::Io(..) | Self::Git(_) => 1,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(why) | Self::Git(why) | Self::NoApply(why) => f.write_str(why),
            Self::Io(path, e) => write!(f, "{}: {e}", path.display()),
        }
    }
}

/// The whole check for `args` against `remote`.
fn run(args: &[String], remote: &str) -> Result<(), Failure> {
    // Check the argument before touching any folder.
    let reference = match args
        .first()
        .map(String::as_str)
        .filter(|arg| !arg.is_empty())
        .unwrap_or("pinned")
    {
        "pinned" => PINNED,
        "main" => "main",
        _ => {
            return Err(Failure::Usage(
                "usage: cargo run -- pinned|main [DIR]".into(),
            ));
        }
    };
    let patch = Path::new(env!("CARGO_MANIFEST_DIR")).join("patches/0001-viewer-mode.patch");
    match args.get(1).filter(|dir| !dir.is_empty()) {
        Some(dir) => {
            let work = Path::new(dir).join("pdfcraft");
            // A checkout left by an earlier run would keep its old remote, files and patch: start clean.
            if work.exists() {
                return Err(Failure::Usage(format!(
                    "{} exists already; remove it or pick another DIR",
                    work.display()
                )));
            }
            check(remote, reference, &patch, &work)?;
            apply(&work, &patch)
        }
        None => {
            let temp = TempDir::new().map_err(|e| Failure::Io(std::env::temp_dir(), e))?;
            check(remote, reference, &patch, &temp.0.join("pdfcraft"))
        }
    }
}

/// Fetches `reference` of `remote` into a new repository at `work` and checks that `patch` applies there.
fn check(remote: &str, reference: &str, patch: &Path, work: &Path) -> Result<(), Failure> {
    std::fs::create_dir_all(work).map_err(|e| Failure::Io(work.to_owned(), e))?;
    git(work, ["init", "-q"])?;
    git(work, ["remote", "add", "origin", remote])?;
    git(work, ["fetch", "-q", "--depth", "1", "origin", reference])?;
    git(work, ["checkout", "-q", "FETCH_HEAD"])?;
    println!(
        "PdfCraft {} ({reference})",
        git(work, ["rev-parse", "--short", "HEAD"])?
    );
    git(
        work,
        [
            OsStr::new("apply"),
            OsStr::new("--check"),
            patch.as_os_str(),
        ],
    )
    .map_err(|failure| match failure {
        Failure::Git(why) => Failure::NoApply(why),
        other => other,
    })?;
    println!("patch applies");
    Ok(())
}

/// Applies `patch` in the checkout at `work`, which is kept.
fn apply(work: &Path, patch: &Path) -> Result<(), Failure> {
    git(work, [OsStr::new("apply"), patch.as_os_str()])?;
    println!("patched checkout kept in {}", work.display());
    Ok(())
}

/// Runs git in `work`; its messages go to the terminal, its output comes back trimmed.
fn git<S: AsRef<OsStr>>(work: &Path, args: impl IntoIterator<Item = S>) -> Result<String, Failure> {
    let args: Vec<OsString> = args
        .into_iter()
        .map(|arg| arg.as_ref().to_owned())
        .collect();
    let out = Command::new("git")
        .arg("-C")
        .arg(work)
        .args(&args)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| Failure::Io(PathBuf::from("git"), e))?;
    if !out.status.success() {
        let shown: Vec<_> = args.iter().map(|arg| arg.to_string_lossy()).collect();
        return Err(Failure::Git(format!(
            "git {} failed ({})",
            shown.join(" "),
            out.status
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// A new folder under the system's temporary folder, removed with everything in it on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> std::io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "check-patch-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let dir = std::env::temp_dir().join(name);
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // Drop cannot fail: say what is left behind.
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            eprintln!("could not remove {}: {e}", self.0.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-commit repository on branch main whose a.txt says "one", as a file:// remote, and a patch that makes
    /// it say "two".
    fn upstream(dir: &Path) -> (String, PathBuf) {
        let repo = dir.join("upstream");
        std::fs::create_dir(&repo).unwrap();
        git(&repo, ["init", "-q", "-b", "main"]).unwrap();
        std::fs::write(repo.join("a.txt"), "one\n").unwrap();
        git(&repo, ["add", "a.txt"]).unwrap();
        let quiet = [
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ];
        git(
            &repo,
            quiet.into_iter().chain(["commit", "-q", "-m", "one"]),
        )
        .unwrap();
        let patch = dir.join("two.patch");
        std::fs::write(
            &patch,
            "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-one\n+two\n",
        )
        .unwrap();
        (format!("file://{}", repo.display()), patch)
    }

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_patch_that_applies_is_checked_and_kept_only_when_asked() {
        let temp = TempDir::new().unwrap();
        let (remote, patch) = upstream(&temp.0);
        let checked = temp.0.join("checked");
        check(&remote, "main", &patch, &checked).unwrap();
        assert_eq!(
            std::fs::read_to_string(checked.join("a.txt")).unwrap(),
            "one\n",
            "only checked"
        );
        let kept = temp.0.join("kept");
        check(&remote, "main", &patch, &kept).unwrap();
        apply(&kept, &patch).unwrap();
        assert_eq!(
            std::fs::read_to_string(kept.join("a.txt")).unwrap(),
            "two\n",
            "applied"
        );
    }

    #[test]
    fn a_patch_that_does_not_apply_fails() {
        let temp = TempDir::new().unwrap();
        let (remote, _) = upstream(&temp.0);
        let stale = temp.0.join("stale.patch");
        std::fs::write(
            &stale,
            "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-zero\n+two\n",
        )
        .unwrap();
        let work = temp.0.join("work");
        assert!(matches!(
            check(&remote, "main", &stale, &work),
            Err(Failure::NoApply(_))
        ));
        assert_eq!(
            std::fs::read_to_string(work.join("a.txt")).unwrap(),
            "one\n",
            "nothing applied"
        );
    }

    #[test]
    fn a_wrong_argument_or_a_used_dir_stops_before_any_fetch() {
        // An unreachable remote: getting past the checks would fail with 1, not 2.
        assert_eq!(
            run(&strings(&["latest"]), "file:///nowhere")
                .unwrap_err()
                .code(),
            2
        );
        let temp = TempDir::new().unwrap();
        std::fs::create_dir(temp.0.join("pdfcraft")).unwrap();
        let dir = temp.0.to_string_lossy();
        assert_eq!(
            run(&strings(&["pinned", &dir]), "file:///nowhere")
                .unwrap_err()
                .code(),
            2
        );
        assert_eq!(
            run(&strings(&["main"]), "file:///nowhere")
                .unwrap_err()
                .code(),
            1
        );
    }

    #[test]
    fn the_temporary_folder_goes_on_drop() {
        let temp = TempDir::new().unwrap();
        std::fs::write(temp.0.join("f"), "x").unwrap();
        let path = temp.0.clone();
        drop(temp);
        assert!(!path.exists());
    }
}
