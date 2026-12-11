//! Windows registry read helpers for Wavemetrics Igor Pro.

pub const APP_KEY: &str = "Software\\Wavemetrics\\Wavemetrics Igor Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wavemetrics Igor Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wavemetrics Igor Pro") },
        RegValue { name: "Version",     value: String::from("v4.4.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wavemetrics Igor Pro") },
        RegValue { name: "Publisher",       value: String::from("Wavemetrics") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wavemetrics Igor Pro\\uninstall.exe\"") },
    ]
}
