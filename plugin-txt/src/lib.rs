use plugin_interface::{Person, ReportPlugin};
use std::error::Error;
use std::fs::File;
use std::io::Write;

pub struct TxtPlugin;

impl ReportPlugin for TxtPlugin {
    fn plugin_name(&self) -> &str {
        "TXT Report Plugin"
    }

    fn file_extension(&self) -> &str {
        "txt"
    }

    fn save_report(&self, filepath: &str, people: &[Person]) -> Result<(), Box<dyn Error>> {
        let mut file = File::create(filepath)?;

        writeln!(file, "PEOPLE REPORT")?;
        writeln!(file, "==============")?;
        writeln!(file)?;

        for (i, person) in people.iter().enumerate() {
            writeln!(
                file,
                "{}. {} {}",
                i + 1,
                person.first_name,
                person.last_name
            )?;
        }

        writeln!(file)?;
        writeln!(file, "Total: {} people", people.len())?;

        Ok(())
    }
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn _plugin_create() -> *mut dyn ReportPlugin {
    println!("  [TXT Plugin] Creating plugin instance");
    let plugin = TxtPlugin;
    Box::into_raw(Box::new(plugin))
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn _plugin_destroy(plugin: *mut dyn ReportPlugin) {
    println!("  [TXT Plugin] Destroying plugin instance");
    if !plugin.is_null() {
        unsafe {
            drop(Box::from_raw(plugin));
        }
    }
}
