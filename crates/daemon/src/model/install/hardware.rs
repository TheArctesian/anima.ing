//! Check the native requirements of the pinned binaries before download and
//! again before replacing an existing router. Local sources target other ABIs.
use daemon_core::model_work::{cause::Cause, names::Backend, releases::catalog::Bundle};
use std::time::Duration;

pub(in crate::model) async fn check(backend: Backend, bundle: Option<Bundle>) -> Result<(), Cause> {
    if bundle.is_none() || compatible(backend).await {
        return Ok(());
    }
    Err(Cause::RuntimeNotConfigured)
}

async fn compatible(backend: Backend) -> bool {
    // Minimum OS from the arm64 Mach-O LC_BUILD_VERSION: the Metal build, and the speech runtime on the processor.
    let mac = match backend {
        Backend::Metal => Some((13, 3)),
        Backend::Cpu if cfg!(target_os = "macos") => Some((11, 0)),
        _ => None,
    };
    if let Some(minimum) = mac {
        return cfg!(all(target_os = "macos", target_arch = "aarch64"))
            && version("/usr/bin/sw_vers", "-productVersion", "", minimum).await;
    }
    // Highest glibc symbol versions in the Linux builds, including plugins.
    let minimum = if backend == Backend::Cuda {
        (2, 38)
    } else {
        (2, 34)
    };
    if !cfg!(all(target_os = "linux", target_arch = "x86_64"))
        || !version("/usr/bin/getconf", "GNU_LIBC_VERSION", "glibc ", minimum).await
    {
        return false;
    }
    match backend {
        Backend::Cpu => true,
        Backend::Cuda => compatible_driver().await,
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        Backend::Vulkan => super::vulkan::supported().await,
        _ => false,
    }
}

async fn version(program: &str, arg: &str, prefix: &str, minimum: (u32, u32)) -> bool {
    let mut command = tokio::process::Command::new(program);
    command.env_clear().kill_on_drop(true).arg(arg);
    let Ok(Ok(out)) = tokio::time::timeout(Duration::from_secs(3), command.output()).await else {
        return false;
    };
    out.status.success()
        && std::str::from_utf8(&out.stdout).is_ok_and(|s| meets(s, prefix, minimum))
}

fn meets(text: &str, prefix: &str, minimum: (u32, u32)) -> bool {
    let Some(value) = text.trim().strip_prefix(prefix) else {
        return false;
    };
    let mut parts = value.split('.');
    let mut component = || parts.next()?.parse::<u32>().ok();
    let (Some(major), Some(minor)) = (component(), component()) else {
        return false;
    };
    (major, minor) >= minimum && parts.all(|p| p.parse::<u32>().is_ok())
}

// CUDA 12.x minor compatibility on Linux x86_64 starts with 525.60.13.
// Probe the driver before fetching the default archive and CUDA libraries.
// Locally configured releases can target different drivers.
async fn compatible_driver() -> bool {
    let mut command = tokio::process::Command::new("/usr/bin/nvidia-smi");
    command.env_clear().kill_on_drop(true).args([
        "--query-gpu=driver_version",
        "--format=csv,noheader,nounits",
    ]);
    let Ok(Ok(out)) = tokio::time::timeout(Duration::from_secs(4), command.output()).await else {
        return false;
    };
    let driver = out.status.success() && std::str::from_utf8(&out.stdout).is_ok_and(supports_cuda);
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    return driver && crate::model::magnitude::cards().await.is_some();
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    driver
}

fn supports_cuda(versions: &str) -> bool {
    !versions.is_empty()
        && versions.lines().all(|line| {
            let mut parts = line.trim().split('.');
            let mut component = || parts.next()?.parse::<u32>().ok();
            let (Some(major), Some(minor)) = (component(), component()) else {
                return false;
            };
            let patch = match parts.next() {
                Some(n) => n.parse::<u32>().ok(),
                None => Some(0),
            };
            parts.next().is_none() && patch.is_some_and(|n| (major, minor, n) >= (525, 60, 13))
        })
}

#[cfg(test)]
mod tests {
    use super::{meets, supports_cuda};

    #[test]
    fn native_abi_minima_are_per_bundle() {
        assert!(meets("13.3.1\n", "", (13, 3)));
        assert!(!meets("13.2.9", "", (13, 3)));
        assert!(meets("glibc 2.35\n", "glibc ", (2, 34)));
        assert!(!meets("glibc 2.35", "glibc ", (2, 38)));
        assert!(!meets("musl 2.40", "glibc ", (2, 34)));
        assert!(!meets("glibc unknown", "glibc ", (2, 34)));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[tokio::test]
    async fn voc_044_a_mac_takes_the_speech_runtime_and_no_cuda_build() {
        use daemon_core::model_work::names::Backend;
        assert!(super::compatible(Backend::Cpu).await);
        assert!(!super::compatible(Backend::Cuda).await);
    }

    #[test]
    fn check_cuda_compatibility_before_the_first_download() {
        assert!(supports_cuda("525.60.13\n"));
        assert!(supports_cuda("595.45\n595.45\n"));
        assert!(!supports_cuda("525.60.12"));
        assert!(!supports_cuda("535.10.1\nN/A\n"));
        assert!(!supports_cuda(""));
    }
}
