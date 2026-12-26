//! Windows registry read helpers for F Secure Id Protection Pro.

pub const APP_KEY: &str = "Software\\F\\F Secure Id Protection Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\F Secure Id Protection Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\F Secure Id Protection Pro") },
        RegValue { name: "Version",     value: String::from("v2.8.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("F Secure Id Protection Pro") },
        RegValue { name: "Publisher",       value: String::from("F") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\F Secure Id Protection Pro\\uninstall.exe\"") },
    ]
}
