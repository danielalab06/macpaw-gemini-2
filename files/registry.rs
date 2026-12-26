//! Windows registry read helpers for Macpaw Gemini 2.

pub const APP_KEY: &str = "Software\\Macpaw\\Macpaw Gemini 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Macpaw Gemini 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Macpaw Gemini 2") },
        RegValue { name: "Version",     value: String::from("v3.8.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Macpaw Gemini 2") },
        RegValue { name: "Publisher",       value: String::from("Macpaw") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Macpaw Gemini 2\\uninstall.exe\"") },
    ]
}
