//! Windows registry read helpers for Blackmagic Davinci Resolve Studio 19.

pub const APP_KEY: &str = "Software\\Blackmagic\\Blackmagic Davinci Resolve Studio 19";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Blackmagic Davinci Resolve Studio 19";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Blackmagic Davinci Resolve Studio 19") },
        RegValue { name: "Version",     value: String::from("v4.4.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Blackmagic Davinci Resolve Studio 19") },
        RegValue { name: "Publisher",       value: String::from("Blackmagic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Blackmagic Davinci Resolve Studio 19\\uninstall.exe\"") },
    ]
}
