//! Windows registry read helpers for Plex Pass Lifetime.

pub const APP_KEY: &str = "Software\\Plex\\Plex Pass Lifetime";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Plex Pass Lifetime";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Plex Pass Lifetime") },
        RegValue { name: "Version",     value: String::from("v1.9.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Plex Pass Lifetime") },
        RegValue { name: "Publisher",       value: String::from("Plex") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Plex Pass Lifetime\\uninstall.exe\"") },
    ]
}
