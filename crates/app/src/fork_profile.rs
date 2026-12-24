// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Import the former favorites build once, before any of the stores start reading.

use std::path::Path;
use std::{fs, io};

/// Windows directory rename fails if the destination exists. Two simultaneous
/// starts can therefore only install one profile, never a mixture of the two.
pub(super) fn import(root: &Path) -> io::Result<()> {
    let profile = root.join(crate::paths::APP_DIR);
    let old = root.join("Arke");
    if profile.try_exists()? || !old.join("settings.json").is_file() {
        return Ok(());
    }
    let bytes = fs::read(old.join("settings.json"))?;
    let mut settings: serde_json::Value = serde_json::from_slice(&bytes)?;
    if !settings["favorites_bar"].is_boolean() {
        return Ok(()); // An upstream profile does not belong to this fork.
    }
    // The old install still owns these Windows registrations. Never take
    // them over by silently importing its settings or its registry backup.
    for key in ["autostart", "open_folders_in_arke", "win_e_opens_arke"] {
        settings[key] = false.into();
    }

    let stage = root.join(format!(".mulan-import-{}", std::process::id()));
    fs::create_dir(&stage)?;
    let result = (|| {
        fs::write(
            stage.join("settings.json"),
            serde_json::to_vec_pretty(&settings)?,
        )?;
        for name in [
            "session.json",
            "folder_views.json",
            "search_history.json",
            "workspaces.json",
            "tags.jsonl",
            "shelf.json",
        ] {
            let source = old.join(name);
            if source.is_file() && !source.is_symlink() {
                fs::copy(source, stage.join(name))?;
            }
        }
        fs::rename(&stage, &profile)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "fixture failures should fail the test")]
mod tests {
    use super::*;

    #[test]
    fn imports_only_fork_data_and_never_overwrites_changes() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let old = root.join("Arke");
        let new = root.join("Mulan");
        fs::create_dir(&old).unwrap();
        let file = old.join("settings.json");
        fs::write(&file, b"{}").unwrap();
        import(root).unwrap();
        assert!(!new.exists());

        let original = br#"{"favorites_bar":false,"favorites":["D:"],"autostart":true,"open_folders_in_arke":true,"win_e_opens_arke":true}"#;
        fs::write(&file, original).unwrap();
        fs::write(old.join("session.json"), b"[]").unwrap();
        fs::write(old.join("folder-handler-backup.json"), b"{}").unwrap();
        import(root).unwrap();
        assert_eq!(fs::read(&file).unwrap(), original);
        assert_eq!(fs::read(new.join("session.json")).unwrap(), b"[]");
        assert!(!new.join("folder-handler-backup.json").exists());
        let target = new.join("settings.json");
        let data: serde_json::Value = serde_json::from_slice(&fs::read(&target).unwrap()).unwrap();
        assert_eq!(data["favorites"][0], "D:");
        for key in [
            "favorites_bar",
            "autostart",
            "open_folders_in_arke",
            "win_e_opens_arke",
        ] {
            assert_eq!(data[key], false);
        }
        fs::write(&target, b"{}").unwrap();
        import(root).unwrap();
        assert_eq!(fs::read(target).unwrap(), b"{}");
    }
}
