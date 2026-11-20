//! Windows registry read helpers for Vray 6 Revit.

pub const APP_KEY: &str = "Software\\Vray\\Vray 6 Revit";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vray 6 Revit";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vray 6 Revit") },
        RegValue { name: "Version",     value: String::from("v2.0.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vray 6 Revit") },
        RegValue { name: "Publisher",       value: String::from("Vray") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vray 6 Revit\\uninstall.exe\"") },
    ]
}
