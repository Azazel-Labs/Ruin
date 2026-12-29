//! A CPU standing in for a GPU: telling that an adapter is one, and the one that Ruin's shaders crash.

use std::sync::Once;

/// Whether an adapter is a CPU standing in for a GPU, as a PC without a graphics driver has: WARP on Windows (named
/// "Microsoft Basic Render Driver") or lavapipe on Linux. Ask it of `adapter.get_info()`, or of `device.adapter_info()`.
///
/// Draw with Ruin's CPU renderer there, [`ruin::paint::cpu::Renderer`](crate::paint::cpu::Renderer), as a window of
/// `ruin::window` does by itself. A stand-in takes seconds to minutes to get the paint shader ready, and the shader
/// compiler of the WARP that's in Windows crashes on it, which ends the program. Microsoft's newer one doesn't:
/// [`headless_device`](crate::gpu::headless_device) says how to use it.
pub fn is_cpu_adapter(info: &wgpu::AdapterInfo) -> bool {
    info.device_type == wgpu::DeviceType::Cpu
}

/// The first version of the WARP that Microsoft ships apart from Windows, in its NuGet package
/// `Microsoft.Direct3D.WARP`, which draws every page.
const DRAWS_EVERY_PAGE: [u32; 4] = [1, 0, 23, 0];

/// Whether it's a WARP, Direct3D's stand-in, whose shader compiler crashes on most pages: the one in Windows, or one of
/// Microsoft's package from before [`DRAWS_EVERY_PAGE`]. An adapter's driver is the DLL that was loaded, not one that
/// lies somewhere.
// DEBT(until Windows' own d3d10warp.dll, 10.0.26100.10248 when this was written, draws every page): it writes past the
// end of a table with room for about 8,190 values, and the paint shader needs 18,887 as FXC compiles it.
pub(crate) fn crashes(info: &wgpu::AdapterInfo) -> bool {
    is_cpu_adapter(info) && info.backend == wgpu::Backend::Dx12 && !draws_every_page(&info.driver)
}

/// Whether the WARP of this version draws every page. Windows' own versions are Windows' (`10.0.26100.10248`), and the
/// package's its own (`1.0.23.0`), so a higher number isn't a newer one across the two.
fn draws_every_page(version: &str) -> bool {
    let mut parts = [0; 4];
    let mut given = version.split('.');
    for part in &mut parts {
        match given.next().map(str::parse) {
            Some(Ok(n)) => *part = n,
            Some(Err(_)) => return false,
            None => break,
        }
    }
    parts[0] < 10 && parts >= DRAWS_EVERY_PAGE
}

/// Says once that a renderer was made on a WARP that crashes. It isn't refused: what needs none of the bigger shaders
/// draws there.
pub(crate) fn warn_of_crashes(device: &wgpu::Device) {
    static SAID: Once = Once::new();
    let info = device.adapter_info();
    if crashes(&info) {
        SAID.call_once(|| {
            eprintln!(
                "ruin: {} {} is the CPU standing in for a GPU, and its shader compiler crashes on most pages: draw them \
                 with ruin::paint::cpu::Renderer there (ruin::gpu::is_cpu_adapter tells), or with Microsoft's newer WARP \
                 ({HOW})",
                info.name, info.driver
            );
        });
    }
}

/// Where a program gets a WARP that draws, for messages.
pub(crate) const HOW: &str =
    "d3d10warp.dll of the NuGet package Microsoft.Direct3D.WARP 1.0.23 or newer, in a folder WARP beside the program";

/// Has Direct3D draw with the WARP that came with the program, if one did: the file `RUIN_WARP` names in full, or
/// `WARP\d3d10warp.dll` beside the program, which is where Microsoft's package puts it. Once per process, and before
/// Direct3D 12 starts, which takes a `d3d10warp.dll` that's loaded over Windows' own.
#[cfg(windows)]
pub(crate) fn load_shipped_warp() {
    static LOADED: Once = Once::new();
    LOADED.call_once(|| {
        let named = std::env::var_os("RUIN_WARP").map(std::path::PathBuf::from);
        if let Some(path) = &named
            && !path.is_absolute()
        {
            eprintln!("ruin: RUIN_WARP={} isn't a full path: not loading it", path.display());
            return;
        }
        let beside = || Some(std::env::current_exe().ok()?.parent()?.join(r"WARP\d3d10warp.dll"));
        let Some(path) = named.or_else(beside).filter(|path| path.is_file()) else {
            return;
        };
        if let Err(e) = load::by_full_path(&path) {
            eprintln!("ruin: {} didn't load: {e}", path.display());
        }
    });
}

/// The one place in `ruin::gpu` with unsafe code: a DLL loads only through a call to Windows.
#[cfg(windows)]
#[allow(unsafe_code)]
mod load {
    use std::ffi::c_void;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryExW(name: *const u16, reserved: *mut c_void, flags: u32) -> *mut c_void;
    }

    /// What the DLL needs itself is looked for beside it and in Windows' own folder, and nowhere else.
    const ONLY_BESIDE_IT_AND_WINDOWS: u32 = 0x100 | 0x800;

    /// Loads the DLL at `path`, for as long as the program runs. A path that isn't full is an error, so that Windows never
    /// goes looking for the file.
    pub(super) fn by_full_path(path: &Path) -> io::Result<()> {
        if !path.is_absolute() {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        // With `\` for `/`, which this call takes for nothing else.
        let path = std::path::absolute(path)?;
        let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: `name` is NUL-terminated and outlives the call, and the reserved handle is null, as it must be. The
        // DLL's own start-up code runs, which is as sound as the DLL that the program's maker put there: Direct3D
        // would run Windows' own just the same.
        let loaded = unsafe { LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), ONLY_BESIDE_IT_AND_WINDOWS) };
        if loaded.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_dll_loads_by_its_full_path_alone() {
            assert!(by_full_path(Path::new("d3d10warp.dll")).is_err(), "a name to look for");
            assert!(
                by_full_path(Path::new(r"WARP\d3d10warp.dll")).is_err(),
                "a path from here"
            );
            let windows = std::env::var("SystemRoot").expect("Windows");
            by_full_path(Path::new(&format!("{windows}/System32/version.dll"))).expect("one of Windows' own");
            assert!(
                by_full_path(Path::new(&format!("{windows}/no.dll"))).is_err(),
                "none there"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::{AdapterInfo, Backend, DeviceType};

    fn told(kind: DeviceType, backend: Backend, driver: &str) -> (bool, bool) {
        let mut info = AdapterInfo::new(kind, backend);
        info.driver = driver.into();
        (is_cpu_adapter(&info), crashes(&info))
    }

    #[test]
    fn only_a_warp_with_the_fault_crashes() {
        let warp = |driver| told(DeviceType::Cpu, Backend::Dx12, driver);
        for windows_own in ["10.0.26100.10248", "10.0.19041.1", "11.0.1.0"] {
            assert_eq!(warp(windows_own), (true, true), "{windows_own}");
        }
        for before in ["1.0.22.0", "1.0.9.0", "1.0", "0.9.99.0"] {
            assert_eq!(warp(before), (true, true), "{before}");
        }
        for unknown in ["", "?", "1.0.x"] {
            assert_eq!(warp(unknown), (true, true), "{unknown}");
        }
        for good in ["1.0.23.0", "1.0.23", "1.0.100.0", "1.1.0.0", "2.0.0.0"] {
            assert_eq!(warp(good), (true, false), "{good}");
        }
        // lavapipe, which draws every page.
        assert_eq!(told(DeviceType::Cpu, Backend::Vulkan, "llvmpipe"), (true, false));
        let real = "10.0.26100.10248";
        assert_eq!(told(DeviceType::DiscreteGpu, Backend::Dx12, real), (false, false));
        assert_eq!(told(DeviceType::IntegratedGpu, Backend::Vulkan, real), (false, false));
    }

    /// Every Windows has WARP, with a graphics card or without. The adapter says the version of the one loaded:
    /// Windows' own, unless `RUIN_WARP` names another.
    #[cfg(windows)]
    #[test]
    fn the_warp_that_is_loaded_is_told() {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::DX12;
        load_shipped_warp();
        let options = wgpu::RequestAdapterOptions {
            force_fallback_adapter: true,
            ..Default::default()
        };
        let found = crate::gpu::block_on(wgpu::Instance::new(desc).request_adapter(&options));
        let info = found.expect("WARP").get_info();
        let shipped = std::env::var_os("RUIN_WARP").is_some_and(|path| std::path::Path::new(&path).is_file());
        assert!(is_cpu_adapter(&info), "{info:?}");
        assert_eq!(crashes(&info), !shipped, "{info:?}");
    }
}
