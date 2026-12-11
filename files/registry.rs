//! Windows registry read helpers for Orchestral Tools Junkie Xl Brass.

pub const APP_KEY: &str = "Software\\Orchestral\\Orchestral Tools Junkie Xl Brass";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Orchestral Tools Junkie Xl Brass";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Orchestral Tools Junkie Xl Brass") },
        RegValue { name: "Version",     value: String::from("v4.6.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Orchestral Tools Junkie Xl Brass") },
        RegValue { name: "Publisher",       value: String::from("Orchestral") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Orchestral Tools Junkie Xl Brass\\uninstall.exe\"") },
    ]
}
