# Rust Dynamic Plugin System Demo

Demonstrates dynamic loading/unloading of plugins (DLLs on Windows, .so on Linux, .dylib on macOS) in Rust using `libloading`.

> **Warning (Linux/macOS users):** The `.cargo/` folder contains configuration specific to Windows 11 with OneDrive (custom `target-dir` and CPU flags). Delete or rename this folder before building on Linux/macOS:
> ```bash
> rm -rf .cargo   # or: mv .cargo .cargo.bak
> ```


## Project Structure

```
plugin-demo/
├── plugin-interface/   # Shared trait + FFI types
├── plugin-txt/         # TXT report plugin (cdylib)
├── plugin-json/        # JSON report plugin (cdylib)
└── host-app/           # Host application that loads plugins
```

## Key Features

- **Dependency Inversion**: Plugins implement `ReportPlugin` trait defined by host
- **Proper Memory Management**: Each plugin frees its own memory via `_plugin_destroy`
- **Hot-swapping**: Load/unload plugins at runtime
- **Cross-platform**: Windows (.dll), Linux (.so), macOS (.dylib)

## How It Works

1. Host calls `_plugin_create()` exported by plugin DLL
2. Plugin allocates instance with `Box::into_raw()` and returns raw pointer
3. Host uses plugin via trait object
4. Host calls `_plugin_destroy()` - plugin frees memory with `Box::from_raw()`
5. Host unloads DLL

This pattern solves the cross-allocator problem on Windows where each DLL has its own heap.

## Build

```powershell
cargo build --release
```

This builds all workspace members. Plugin DLLs are output alongside the executable.

## Run

```powershell
cargo run
cargo run --release
```

Expected output:
```
╔════════════════════════════════════════════╗
║  Dynamic Plugin Load/Unload Demo           ║
╚════════════════════════════════════════════╝

Build mode: release
Plugin extension: dll

People to process:
  • Alice Johnson
  • Bob Smith
  • Charlie Brown
  • Diana Prince
  • Eve Anderson

==================================================
PHASE 1: Load TXT plugin
==================================================
...

==================================================
PHASE 2: Load JSON plugin
==================================================
...

==================================================
PHASE 3: Reload TXT plugin again
==================================================
...

==================================================
✓ Demo Complete - All plugins loaded and unloaded cleanly!
==================================================
```

## Output Files

After running, two report files are generated:
- `report.txt` - Plain text format
- `report.json` - JSON format

## Creating a New Plugin

1. Create new crate with `crate-type = ["cdylib"]`
2. Depend on `plugin-interface`
3. Implement `ReportPlugin` trait
4. Export `_plugin_create` and `_plugin_destroy` functions:

```rust
#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn _plugin_create() -> *mut dyn ReportPlugin {
    Box::into_raw(Box::new(MyPlugin))
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn _plugin_destroy(plugin: *mut dyn ReportPlugin) {
    if !plugin.is_null() {
        unsafe { drop(Box::from_raw(plugin)); }
    }
}
```

## Requirements

- Tested with Rust 2024 edition
- `libloading` crate

## Documentation

See [docs/notes.md](docs/notes.md) for detailed development notes, problems encountered, and solutions.

## License

MIT License - see [LICENSE](LICENSE) for details
