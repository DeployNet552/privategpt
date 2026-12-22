//! Windows registry read helpers for Privategpt.

pub const APP_KEY: &str = "Software\\Privategpt\\Privategpt";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Privategpt";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Privategpt") },
        RegValue { name: "Version",     value: String::from("v1.8.9") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Privategpt") },
        RegValue { name: "Publisher",       value: String::from("Privategpt") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Privategpt\\uninstall.exe\"") },
    ]
}
