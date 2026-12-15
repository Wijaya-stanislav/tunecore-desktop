//! Windows registry read helpers for Tunecore Desktop.

pub const APP_KEY: &str = "Software\\Tunecore\\Tunecore Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tunecore Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tunecore Desktop") },
        RegValue { name: "Version",     value: String::from("v2.7.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tunecore Desktop") },
        RegValue { name: "Publisher",       value: String::from("Tunecore") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tunecore Desktop\\uninstall.exe\"") },
    ]
}
