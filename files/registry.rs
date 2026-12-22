//! Windows registry read helpers for Outlines Dottxt.

pub const APP_KEY: &str = "Software\\Outlines\\Outlines Dottxt";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Outlines Dottxt";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Outlines Dottxt") },
        RegValue { name: "Version",     value: String::from("v3.7.27") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Outlines Dottxt") },
        RegValue { name: "Publisher",       value: String::from("Outlines") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Outlines Dottxt\\uninstall.exe\"") },
    ]
}
