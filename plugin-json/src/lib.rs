use plugin_interface::{Person, ReportPlugin};
use serde::Serialize;
use std::error::Error;
use std::fs::File;

pub struct JsonPlugin;

#[derive(Serialize)]
struct JsonPerson {
    first_name: String,
    last_name: String,
}

#[derive(Serialize)]
struct JsonReport {
    report_type: String,
    total_count: usize,
    people: Vec<JsonPerson>,
}

impl ReportPlugin for JsonPlugin {
    fn plugin_name(&self) -> &str {
        "JSON Report Plugin"
    }

    fn file_extension(&self) -> &str {
        "json"
    }

    fn save_report(&self, filepath: &str, people: &[Person]) -> Result<(), Box<dyn Error>> {
        let json_people: Vec<JsonPerson> = people
            .iter()
            .map(|p| JsonPerson {
                first_name: p.first_name.clone(),
                last_name: p.last_name.clone(),
            })
            .collect();

        let report = JsonReport {
            report_type: "People Report".to_string(),
            total_count: json_people.len(),
            people: json_people,
        };

        let file = File::create(filepath)?;
        serde_json::to_writer_pretty(file, &report)?;

        Ok(())
    }
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn _plugin_create() -> *mut dyn ReportPlugin {
    println!("  [JSON Plugin] Creating plugin instance");
    let plugin = JsonPlugin;
    Box::into_raw(Box::new(plugin))
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn _plugin_destroy(plugin: *mut dyn ReportPlugin) {
    println!("  [JSON Plugin] Destroying plugin instance");
    if !plugin.is_null() {
        unsafe {
            drop(Box::from_raw(plugin));
        }
    }
}
