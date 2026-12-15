//! Windows registry read helpers for Blackmagic Atem Software Control.

pub const APP_KEY: &str = "Software\\Blackmagic\\Blackmagic Atem Software Control";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Blackmagic Atem Software Control";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Blackmagic Atem Software Control") },
        RegValue { name: "Version",     value: String::from("v2.0.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Blackmagic Atem Software Control") },
        RegValue { name: "Publisher",       value: String::from("Blackmagic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Blackmagic Atem Software Control\\uninstall.exe\"") },
    ]
}
