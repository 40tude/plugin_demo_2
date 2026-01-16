# Development Notes

## Key Concepts

- **Dependency Inversion**: Plugins implement the trait defined by the host application
- **Clean Memory Management**: Each plugin manages its own memory via `_plugin_destroy`
- **Hot-swapping**: Plugins can be loaded/unloaded at runtime
- **Portable**: Works on Windows, Linux, and macOS

## Possible Next Steps

- Add automatic plugin discovery
- Create plugin versioning system
- Add lifecycle hooks (`on_load`, `on_unload`)
- Implement plugin manager with hot-reload during execution

---

# Problems and Solutions

## Problem 1: Incorrect DLL Paths

**Symptom:**
```
LoadLibraryExW failed
```

**Cause:** DLLs were in a custom folder (`rust_builds/`) due to `.cargo/config.toml` configuration with `target-dir`, but the code was looking in `./target/release/`

**Solution:**
```rust
// Use env::current_exe() to find the executable's directory
let exe_path = env::current_exe()?;
let exe_dir = exe_path.parent()?;
let plugin_path = exe_dir.join(format!("{}.{}", plugin_name, PLUGIN_EXT));
```

---

## Problem 2: Cross-Allocator Deallocation (STATUS_ACCESS_VIOLATION)

**Symptom:**
```
error: process didn't exit successfully (exit code: 0xc0000005, STATUS_ACCESS_VIOLATION)
```

**Cause:** The plugin allocates memory in its own heap (via `Box::into_raw()` in the DLL), but the host application was trying to free this memory from its own heap. On Windows, each DLL has its own allocator.

### Solution 1 (temporary): Intentional memory leak
```rust
// In main()
mem::forget(loaders); // Never call Drop
```
This worked but was not clean (memory leak).

### Solution 2 (final): Destruction function in the plugin

**plugin-interface/src/lib.rs:**
```rust
pub type PluginDestroy = unsafe extern "C" fn(*mut dyn ReportPlugin);
pub const PLUGIN_DESTROY_SYMBOL: &[u8] = b"_plugin_destroy";
```

**In each plugin:**
```rust
#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn _plugin_destroy(plugin: *mut dyn ReportPlugin) {
    if !plugin.is_null() {
        unsafe {
            drop(Box::from_raw(plugin)); // Free in the plugin's allocator
        }
    }
}
```

**In PluginLoader:**
```rust
impl Drop for PluginLoader {
    fn drop(&mut self) {
        unsafe {
            if let Ok(destroy) = self.library.get::<Symbol<PluginDestroy>>(b"_plugin_destroy") {
                destroy(self.plugin); // The plugin destroys itself
            }
        }
    }
}
```

---

## Problem 3: `_plugin_destroy` Symbol Not Found

**Symptom:**
```
_plugin_destroy not found: GetProcAddress failed
```

**Multiple causes:**

### 3a. Incompatible `#[export_name]` attempt
```rust
// Does NOT work with the new syntax
#[unsafe(no_mangle)]
#[export_name = "_plugin_destroy"]
pub extern "C" fn plugin_destroy() { ... }
```

### 3b. Compilation cache
DLLs were not recompiled with new symbols.

**Solution:**
```powershell
cargo clean
cargo build --release -p plugin-txt
cargo build --release -p plugin-json
```

### 3c. Modern Rust syntax
Your Rust version requires `#[unsafe(no_mangle)]` instead of `#[no_mangle]`.

**Final solution:**
```rust
#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn _plugin_destroy(plugin: *mut dyn ReportPlugin) {
    // ...
}
```

---

## Problem 4: FFI-safe Warnings

**Symptom:**
```
warning: `extern` fn uses type `dyn ReportPlugin`, which is not FFI-safe
```

**Cause:** Trait objects (`dyn Trait`) have no C equivalent, so Rust warns.

**Solution:**
```rust
#[allow(improper_ctypes_definitions)]
pub type PluginCreate = unsafe extern "C" fn() -> *mut dyn ReportPlugin;

#[allow(improper_ctypes_definitions)]
pub extern "C" fn _plugin_create() -> *mut dyn ReportPlugin { ... }
```

---

# Key Concepts Summary

## 1. Dynamic Loading on Windows

- Each DLL has its own allocator
- Memory MUST be freed in the same allocator that created it
- Solution: `_plugin_destroy` function exported by each plugin

## 2. Symbol Export

- `#[unsafe(no_mangle)]` prevents name mangling
- `#[allow(improper_ctypes_definitions)]` for trait objects
- Symbols must be `extern "C"` for FFI compatibility

## 3. Memory Management

```
+-------------+                    +-------------+
|  Host App   |                    |   Plugin    |
|             |  -- load --------> |             |
|             |                    | Box::into_raw  <- Alloc in plugin
|             |  <- *mut dyn ----- |             |
|             |                    |             |
|             |  -- use ---------> |             |
|             |                    |             |
|             |  -- destroy -----> |             |
|             |                    | Box::from_raw  <- Free in plugin
|             |  <- ok ----------- |             |
+-------------+                    +-------------+
```

## 4. Cross-Platform Support

```rust
#[cfg(target_os = "windows")]
const PLUGIN_EXT: &str = "dll";

#[cfg(target_os = "linux")]
const PLUGIN_EXT: &str = "so";

#[cfg(target_os = "macos")]
const PLUGIN_EXT: &str = "dylib";
```

The system now works correctly with clean dynamic loading/unloading.

---

# Deep Dive: `PluginLoader::unload(self)`

## Memory Structure

```
+------------------------------------------------+
|              PluginLoader                       |
+------------------------------------------------+
|  library: Library  --+                          |
|                      |                          |
|  plugin: *mut -------+------------------+       |
+-----------------------+-----------------+-------+
                       |                  |
                       v                  v
              +----------------+  +--------------+
              | plugin_txt.dll |  | TxtPlugin    |
              |                |  | instance     |
              | Code:          |  | (allocated   |
              | - _plugin_create|  |  in the DLL)|
              | - _plugin_destroy| +--------------+
              | - save_report  |
              +----------------+
```

## Call Sequence

```rust
// 1. Call unload()
txt_plugin.unload();
```

**Step 1: Retrieve the destroy function**
```rust
match self.library.get::<Symbol<PluginDestroy>>(b"_plugin_destroy") {
    Ok(destroy) => {
        // Found the _plugin_destroy function IN the DLL
```

**Step 2: Call destroy(self.plugin)**
```rust
        destroy(self.plugin);
        // This calls the function in the DLL:
        //
        // #[unsafe(no_mangle)]
        // pub extern "C" fn _plugin_destroy(plugin: *mut dyn ReportPlugin) {
        //     if !plugin.is_null() {
        //         unsafe {
        //             drop(Box::from_raw(plugin)); // <- MEMORY IS FREED HERE
        //         }
        //     }
        // }
        //
        // At this point: TxtPlugin is destroyed and its memory freed
```

**Step 3: Unload the DLL**
```rust
        drop(self.library);
        // This unloads the DLL from memory
        // The plugin_txt.dll code is removed from memory
```

## Why Order Matters

### CORRECT ORDER: destroy then drop(library)

```
Time ->

1. destroy(self.plugin)          <- Frees TxtPlugin (data memory)
   |
   +-> Calls _plugin_destroy in the DLL
       +-> drop(Box::from_raw(plugin))
           +-> TxtPlugin destroyed [OK]

2. drop(self.library)            <- Unloads the DLL (code)
   |
   +-> Unloads plugin_txt.dll from memory
       +-> Code for _plugin_destroy disappears (but no longer needed)
```

### WRONG ORDER: drop(library) then destroy

```
Time ->

1. drop(self.library)            <- Unloads the DLL
   |
   +-> plugin_txt.dll is no longer in memory
       +-> The _plugin_destroy function no longer exists!

2. destroy(self.plugin)          <- CRASH!
   |
   +-> Tries to call a function that no longer exists
       +-> Segmentation fault / Access violation
```

## Fully Commented Code

```rust
fn unload(self) {
    println!("\n<- Unloading plugin");

    unsafe {
        // STEP 1: Get a pointer to the _plugin_destroy function
        // which is located IN the DLL
        match self.library.get::<Symbol<PluginDestroy>>(b"_plugin_destroy") {
            Ok(destroy) => {
                // destroy is now a function pointer
                // pointing to code in plugin_txt.dll

                // STEP 2: Call this function
                // This executes code in the DLL that does:
                //   drop(Box::from_raw(plugin))
                // TxtPlugin memory is freed IN the DLL's allocator
                destroy(self.plugin);
                println!("  Plugin destroyed via _plugin_destroy");

                // AT THIS POINT:
                // - self.plugin (TxtPlugin) is destroyed
                // - Memory is freed
                // - self.library (the DLL) is STILL loaded in memory
            }
            Err(e) => {
                // If _plugin_destroy not found, memory is leaked
                println!("  No _plugin_destroy found: {}", e);
                println!("  Memory leaked (plugin instance not freed)");
            }
        }

        // STEP 3: Unload the DLL
        // Now that we're done using the DLL code,
        // we can unload it from memory
        drop(self.library);
        println!("  Library unloaded");

        // AT THIS POINT:
        // - TxtPlugin destroyed (step 2)
        // - plugin_txt.dll unloaded from memory
        // - No memory leak
    }
}
```

## Summary

**Why destroy THEN drop?**
- `destroy(self.plugin)` = Destroy the **data** (the TxtPlugin instance)
- `drop(self.library)` = Unload the **code** (the DLL itself)

You must destroy the data BEFORE unloading the code that knows how to destroy that data.
