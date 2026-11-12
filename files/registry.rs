//! Windows registry read helpers for Fastcopy 5 Pro.

pub const APP_KEY: &str = "Software\\Fastcopy\\Fastcopy 5 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fastcopy 5 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fastcopy 5 Pro") },
        RegValue { name: "Version",     value: String::from("v1.3.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fastcopy 5 Pro") },
        RegValue { name: "Publisher",       value: String::from("Fastcopy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fastcopy 5 Pro\\uninstall.exe\"") },
    ]
}
