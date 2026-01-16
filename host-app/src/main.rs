use libloading::{Library, Symbol};
use plugin_interface::{Person, PluginCreate, PluginDestroy, ReportPlugin, PLUGIN_CREATE_SYMBOL};
use std::env;
use std::error::Error;
use std::thread;
use std::time::Duration;

struct PluginLoader {
    library: Library,
    plugin: *mut dyn ReportPlugin,
}

impl PluginLoader {
    fn load(path: &str) -> Result<Self, Box<dyn Error>> {
        println!("\n→ Loading plugin from: {}", path);

        unsafe {
            let library = Library::new(path)?;
            let constructor: Symbol<PluginCreate> = library.get(PLUGIN_CREATE_SYMBOL)?;
            let plugin = constructor();

            println!("  ✓ Plugin loaded successfully");

            Ok(PluginLoader { library, plugin })
        }
    }

    fn plugin(&self) -> &dyn ReportPlugin {
        unsafe { &*self.plugin }
    }

    /// Manually unload the plugin
    fn unload(self) {
        println!("\n← Unloading plugin");

        unsafe {
            // Try to get the destroy function - without null terminator
            match self
                .library
                .get::<Symbol<PluginDestroy>>(b"_plugin_destroy")
            {
                Ok(destroy) => {
                    destroy(self.plugin);
                    println!("  ✓ Plugin destroyed via _plugin_destroy");
                }
                Err(e) => {
                    println!("  ⚠ No _plugin_destroy found: {}", e);
                    println!("  ⚠ Memory leaked (plugin instance not freed)");
                }
            }

            // Library is dropped here, unloading the DLL
            drop(self.library);
            println!("  ✓ Library unloaded");
        }
    }
}

#[cfg(debug_assertions)]
const BUILD_MODE: &str = "debug";

#[cfg(not(debug_assertions))]
const BUILD_MODE: &str = "release";

#[cfg(target_os = "windows")]
const PLUGIN_EXT: &str = "dll";

#[cfg(target_os = "linux")]
const PLUGIN_EXT: &str = "so";

#[cfg(target_os = "macos")]
const PLUGIN_EXT: &str = "dylib";

fn get_plugin_path(plugin_name: &str) -> String {
    let exe_path = env::current_exe().expect("Failed to get current executable path");
    let exe_dir = exe_path
        .parent()
        .expect("Failed to get executable directory");
    let plugin_path = exe_dir.join(format!("{}.{}", plugin_name, PLUGIN_EXT));
    plugin_path.to_string_lossy().to_string()
}

fn use_plugin(loader: &PluginLoader, people: &[Person]) -> Result<(), Box<dyn Error>> {
    let plugin = loader.plugin();
    let output_file = format!("report.{}", plugin.file_extension());

    println!("\n  Using plugin: {}", plugin.plugin_name());
    plugin.save_report(&output_file, people)?;
    println!("  ✓ Report saved to: {}", output_file);

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    const SEPARATOR: &str = "==================================================";

    println!("╔════════════════════════════════════════════╗");
    println!("║  Dynamic Plugin Load/Unload Demo           ║");
    println!("╚════════════════════════════════════════════╝");
    println!("\nBuild mode: {}", BUILD_MODE);
    println!("Plugin extension: {}\n", PLUGIN_EXT);

    // Business data
    let people = vec![
        Person::new("Alice", "Johnson"),
        Person::new("Bob", "Smith"),
        Person::new("Charlie", "Brown"),
        Person::new("Diana", "Prince"),
        Person::new("Eve", "Anderson"),
    ];

    println!("People to process:");
    for person in &people {
        println!("  • {} {}", person.first_name, person.last_name);
    }

    // Simulate a delay to make the demo more visible
    let delay = Duration::from_millis(500);

    println!("\n{}", SEPARATOR);
    println!("PHASE 1: Load TXT plugin");
    println!("{}", SEPARATOR);

    thread::sleep(delay);

    // Load TXT plugin
    let txt_plugin = PluginLoader::load(&get_plugin_path("plugin_txt"))?;
    use_plugin(&txt_plugin, &people)?;

    thread::sleep(delay);

    // Unload TXT plugin
    txt_plugin.unload();

    println!("\n✓ TXT plugin is now completely unloaded from memory");

    thread::sleep(delay);

    println!("\n{}", SEPARATOR);
    println!("PHASE 2: Load JSON plugin");
    println!("{}", SEPARATOR);

    thread::sleep(delay);

    // Load JSON plugin (TXT is already unloaded)
    let json_plugin = PluginLoader::load(&get_plugin_path("plugin_json"))?;
    use_plugin(&json_plugin, &people)?;

    thread::sleep(delay);

    // Unload JSON plugin
    json_plugin.unload();

    println!("\n✓ JSON plugin is now completely unloaded from memory");

    thread::sleep(delay);

    println!("\n{}", SEPARATOR);
    println!("PHASE 3: Reload TXT plugin again");
    println!("{}", SEPARATOR);

    thread::sleep(delay);

    // Load TXT again (demonstrating hot-swapping)
    let txt_plugin2 = PluginLoader::load(&get_plugin_path("plugin_txt"))?;
    use_plugin(&txt_plugin2, &people)?;

    thread::sleep(delay);

    // Unload TXT plugin
    txt_plugin2.unload();

    println!("\n{}", SEPARATOR);
    println!("✓ Demo Complete - All plugins loaded and unloaded cleanly!");
    println!("{}", SEPARATOR);

    Ok(())
}
