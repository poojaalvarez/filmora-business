//! Windows registry read helpers for Filmora Business.

pub const APP_KEY: &str = "Software\\Filmora\\Filmora Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Filmora Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Filmora Business") },
        RegValue { name: "Version",     value: String::from("v3.1.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Filmora Business") },
        RegValue { name: "Publisher",       value: String::from("Filmora") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Filmora Business\\uninstall.exe\"") },
    ]
}
