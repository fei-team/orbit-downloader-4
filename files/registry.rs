//! Windows registry read helpers for Orbit Downloader 4.

pub const APP_KEY: &str = "Software\\Orbit\\Orbit Downloader 4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Orbit Downloader 4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Orbit Downloader 4") },
        RegValue { name: "Version",     value: String::from("v3.4.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Orbit Downloader 4") },
        RegValue { name: "Publisher",       value: String::from("Orbit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Orbit Downloader 4\\uninstall.exe\"") },
    ]
}
