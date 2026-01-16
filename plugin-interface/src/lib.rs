use std::error::Error;

#[repr(C)]
#[derive(Debug, Clone)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

impl Person {
    pub fn new(first_name: impl Into<String>, last_name: impl Into<String>) -> Self {
        Self {
            first_name: first_name.into(),
            last_name: last_name.into(),
        }
    }
}

pub trait ReportPlugin: Send + Sync {
    fn plugin_name(&self) -> &str;
    fn file_extension(&self) -> &str;
    fn save_report(&self, filepath: &str, people: &[Person]) -> Result<(), Box<dyn Error>>;
}

#[allow(improper_ctypes_definitions)]
pub type PluginCreate = unsafe extern "C" fn() -> *mut dyn ReportPlugin;

#[allow(improper_ctypes_definitions)]
pub type PluginDestroy = unsafe extern "C" fn(*mut dyn ReportPlugin);

pub const PLUGIN_CREATE_SYMBOL: &[u8] = b"_plugin_create";
pub const PLUGIN_DESTROY_SYMBOL: &[u8] = b"_plugin_destroy";
