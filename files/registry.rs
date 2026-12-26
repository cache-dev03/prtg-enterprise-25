//! Windows registry read helpers for Prtg Enterprise 25.

pub const APP_KEY: &str = "Software\\Prtg\\Prtg Enterprise 25";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Prtg Enterprise 25";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Prtg Enterprise 25") },
        RegValue { name: "Version",     value: String::from("v1.9.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Prtg Enterprise 25") },
        RegValue { name: "Publisher",       value: String::from("Prtg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Prtg Enterprise 25\\uninstall.exe\"") },
    ]
}
