//! Установка обновления в Linux.
//!
//! Из `.deb` программа стоит в `/usr`, менять её может только root: пакет ставит
//! `apt-get` через `pkexec`, который спрашивает пароль в окне. Распакованную из
//! `.tar.gz` программу заменяем на месте. Работающая копия этому не мешает:
//! она держит старый файл, пока не выйдет.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::fs;
use tokio::process::Command;

use super::{Error, disk};

const ARCH: Option<&str> = if cfg!(target_arch = "x86_64") {
    Some("amd64")
} else {
    None
};
/// Так программа называется в `.deb` и в архиве.
const PROGRAM: &str = "151w";
/// Куда `.deb` кладёт программу.
const SYSTEM_DIR: &str = "/usr/";

enum Kind {
    Deb,
    Archive,
}

fn kind() -> Kind {
    let program = std::env::current_exe().unwrap_or_default();
    if program.starts_with(SYSTEM_DIR) {
        Kind::Deb
    } else {
        Kind::Archive
    }
}

pub fn package_name(version: &str) -> Option<String> {
    let extension = match kind() {
        Kind::Deb => "deb",
        Kind::Archive => "tar.gz",
    };
    Some(format!("151W-{version}-linux-{}.{extension}", ARCH?))
}

pub fn checksums_name(version: &str) -> Option<String> {
    Some(format!("151W-{version}-linux-{}.sha256", ARCH?))
}

/// Ставит скачанный файл и запускает новую версию.
pub async fn apply(package: &Path, dir: &Path, program: &Path) -> Result<(), Error> {
    match kind() {
        Kind::Deb => install_deb(package).await?,
        Kind::Archive => replace_program(package, dir, program).await?,
    }
    // Место на диске больше не нужно. Не удалилось — уберём в следующий раз.
    let _ = fs::remove_dir_all(dir).await;
    restart(program)
}

async fn install_deb(package: &Path) -> Result<(), Error> {
    let status = Command::new("pkexec")
        .arg("/usr/bin/apt-get")
        .args(["install", "-y"])
        .arg(package)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .map_err(|error| Error::Install(format!("pkexec: {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::Install(crate::i18n::format_tr!(
            "установку отменили или она не прошла ({status})",
            "it was cancelled or did not finish ({status})"
        )))
    }
}

async fn replace_program(archive: &Path, dir: &Path, program: &Path) -> Result<(), Error> {
    let unpacked = dir.join("unpacked");
    fs::create_dir_all(&unpacked).await.map_err(disk)?;
    let output = Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(&unpacked)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|error| Error::Install(format!("tar: {error}")))?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(Error::Install(format!("tar: {}", reason.trim())));
    }
    let new_program = find_program(&unpacked).await?;
    // Копия рядом со старой программой: переименование работает только в пределах одного диска.
    let temporary = program.with_extension("new");
    fs::copy(&new_program, &temporary).await.map_err(disk)?;
    set_executable(&temporary).await?;
    fs::rename(&temporary, program).await.map_err(disk)
}

/// В архиве программа лежит в папке `151W-<версия>-linux-amd64`.
async fn find_program(unpacked: &Path) -> Result<PathBuf, Error> {
    let mut entries = fs::read_dir(unpacked).await.map_err(disk)?;
    while let Some(entry) = entries.next_entry().await.map_err(disk)? {
        let candidate = entry.path().join(PROGRAM);
        let is_file = fs::symlink_metadata(&candidate)
            .await
            .is_ok_and(|data| data.is_file());
        if is_file {
            return Ok(candidate);
        }
    }
    Err(Error::NoBuild)
}

async fn set_executable(file: &Path) -> Result<(), Error> {
    use std::os::unix::fs::PermissionsExt;
    let permissions = std::fs::Permissions::from_mode(0o755);
    fs::set_permissions(file, permissions).await.map_err(disk)
}

/// Новая копия сама просит эту выключиться и ждёт, пока та выйдет (см. `--replace`).
fn restart(program: &Path) -> Result<(), Error> {
    std::process::Command::new(program)
        .arg("--replace")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|error| Error::Install(error.to_string()))
}
