//! Separate test process: Lucent configures its storage once per process.
#![cfg(windows)]

use lucent_core::{storage::db, win32::apps_enum};
use std::{env, fs, path::Path, time::Duration};

#[test]
fn private_profile_keeps_windows_folders_for_launched_apps() {
    let desktop = (env::var_os("APPDATA").unwrap(), env::var_os("LOCALAPPDATA").unwrap());
    let root = env::temp_dir().join(format!("lucent-profile-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let roaming = root.join("Roaming");
    fs::create_dir(&roaming).unwrap();
    assert!(!db::use_private_profile(&root));
    fs::write(roaming.join(".lucent-test-profile"), b"").unwrap();
    assert!(db::use_private_profile(&root));
    db::set_data_folder("lucent-obsidian");
    assert_eq!(db::data_dir(), roaming.join("lucent-obsidian"));
    assert_eq!(db::runtime_dir(), Some(roaming.join("lucent")));
    assert_eq!(env::var_os("APPDATA").as_ref(), Some(&desktop.0));
    assert_eq!(env::var_os("LOCALAPPDATA").as_ref(), Some(&desktop.1));
    if env::var_os("LUCENT_TEST_SHELL_LAUNCH").is_some() {
        check_child(&root, &desktop.0, &desktop.1);
    }
    fs::remove_file(roaming.join(".lucent-test-profile")).unwrap();
    fs::remove_dir(roaming).unwrap();
    fs::remove_dir(root).unwrap();
}

// Opt-in on an interactive Windows desktop. Exercise the same ShellExecute path as a pinned app.
fn check_child(root: &Path, roaming: &std::ffi::OsStr, local: &std::ffi::OsStr) {
    let probe = root.join("check.cmd");
    let result = root.join("folders.txt");
    fs::write(&probe, concat!(
        "@echo off\r\nchcp 65001 >nul\r\n",
        "> \"%~dp0folders.txt\" set APPDATA\r\n",
        ">>\"%~dp0folders.txt\" set LOCALAPPDATA\r\n",
        ">>\"%~dp0folders.txt\" echo complete\r\n"
    )).unwrap();
    let started = apps_enum::launch(probe.to_str().unwrap());
    let mut output = String::new();
    if started.is_ok() {
        for _ in 0..100 {
            std::thread::sleep(Duration::from_millis(50));
            output = fs::read_to_string(&result).unwrap_or_default();
            if output.contains("complete") { break; }
        }
    }
    let _ = fs::remove_file(&probe);
    let _ = fs::remove_file(&result);
    started.unwrap();
    for (name, expected) in [("APPDATA", roaming), ("LOCALAPPDATA", local)] {
        let value = output.lines().filter_map(|line| line.split_once('='))
            .find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, text)| text);
        assert_eq!(value.map(std::ffi::OsStr::new), Some(expected), "{name} changed in child");
    }
}
