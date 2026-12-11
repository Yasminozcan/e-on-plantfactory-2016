//! Windows registry read helpers for E On Plantfactory 2016.

pub const APP_KEY: &str = "Software\\E\\E On Plantfactory 2016";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\E On Plantfactory 2016";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\E On Plantfactory 2016") },
        RegValue { name: "Version",     value: String::from("v4.4.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("E On Plantfactory 2016") },
        RegValue { name: "Publisher",       value: String::from("E") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\E On Plantfactory 2016\\uninstall.exe\"") },
    ]
}
