//! C3-INSTALL. Source and unpacked contents pinned by the signed daemon release.
//! Never add the dependency bundle to a locally supplied source, even at the same URL.
use super::{SourceEntry, Sources};
use crate::model_work::names::{Backend, Runtime, Word as _};

pub const VERSION: &str = "b13146";
/// The release of `anima_speech` that `deploy/speech/archive.ts` built, with the entries that it wrote.
pub const SPEECH_VERSION: &str = "v1";
const BASE: &str = "https://github.com/ggml-org/llama.cpp/releases/download";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bundle {
    pub directory: &'static str,
    pub bytes: u64,
    pub digest: &'static str,
    pub dependency: Option<Dependency>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dependency {
    pub directory: &'static str,
    pub bytes: u64,
    pub digest: &'static str,
    pub files: &'static [&'static str],
}

impl Dependency {
    #[must_use]
    pub fn address(self) -> String {
        format!("{BASE}/{VERSION}/{}.tar.gz", self.directory)
    }
}

const DIRECTORY: &str = "llama-b13146";
const CUDART: Dependency = Dependency {
    directory: "cudart-llama-b13146-bin-ubuntu-cuda-12.8-x64",
    bytes: 594_373_579,
    digest: "413ff751602f8c267e48c8836a08092123f1173ef3d1d93e52b673f029908d23",
    files: &["libcudart.so.12", "libcublas.so.12", "libcublasLt.so.12"],
};

fn entry(backend: Backend, bytes: u64, sha: &str, bundle: Bundle) -> SourceEntry {
    let (os, architecture, archive) = match backend {
        Backend::Metal => ("macos", "aarch64", "macos-arm64"),
        Backend::Cuda => ("linux", "x86_64", "ubuntu-cuda-12.8-x64"),
        Backend::Vulkan => ("linux", "x86_64", "ubuntu-vulkan-x64"),
        _ => ("linux", "x86_64", "ubuntu-x64"),
    };
    SourceEntry {
        runtime: Runtime::LlamaServer.as_str().into(),
        version: VERSION.into(),
        backend: backend.as_str().into(),
        os: os.into(),
        architecture: architecture.into(),
        address: format!("{BASE}/{VERSION}/llama-{VERSION}-bin-{archive}.tar.gz"),
        sha256: sha.into(),
        size_bytes: bytes,
        program: format!("{DIRECTORY}/llama-server"),
        bundle: Some(bundle),
    }
}

fn speech() -> SourceEntry {
    const DIRECTORY: &str = "anima-speech-v1";
    SourceEntry {
        runtime: Runtime::AnimaSpeech.as_str().into(),
        version: SPEECH_VERSION.into(),
        backend: Backend::Cpu.as_str().into(),
        os: "macos".into(),
        architecture: "aarch64".into(),
        address: format!(
            "https://github.com/TheArctesian/anima.ing/releases/download/speech-{SPEECH_VERSION}/{DIRECTORY}-macos-arm64.tar.gz"
        ),
        sha256: "1b8a56c2d11bcb48ab9466dac43b1452478a2bcd73cf53c9f1e30681f298f7d0".into(),
        size_bytes: 10_408_186,
        program: format!("{DIRECTORY}/anima-speech"),
        bundle: Some(Bundle {
            directory: DIRECTORY,
            bytes: 38_080_796,
            digest: "2d00765e6125083b298d7c600c0d9724ea58c640fe80fe4a75f4e11dd2abc949",
            dependency: None,
        }),
    }
}

/// Fallback for an absent sources file only. The node filters by platform and hardware.
#[must_use]
pub fn defaults() -> Sources {
    Sources {
        sources: vec![
            entry(
                Backend::Cuda,
                230_880_028,
                "70791e56bc2887a4d1639b2080a86dfd4e47e153d3e7566e84cc75e0105594c0",
                Bundle {
                    directory: DIRECTORY,
                    bytes: 1_199_404_534,
                    digest: "3573b2df27172c4e2d4b4261274b85772aef47f535df42fdb8ad07e8eb0d3239",
                    dependency: Some(CUDART),
                },
            ),
            entry(
                Backend::Cpu,
                23_896_132,
                "804a500dba2cd0096970128fa826a8ba9b60c614ec190407d6ca520183aa9dda",
                Bundle {
                    directory: DIRECTORY,
                    bytes: 96_404_566,
                    digest: "4d82880080117bcc10fb04d0abf48f9940f0ce6331651347e830e843d33b49a1",
                    dependency: None,
                },
            ),
            entry(
                Backend::Vulkan,
                36_732_957,
                "fddf8052d740f6c072e2deff3a9e8d8194a7f6a51ef57330d97eb7f51c3db331",
                Bundle {
                    directory: DIRECTORY,
                    bytes: 138_996_006,
                    digest: "e652ee14f0169e9797f0ab509a51d8eed57221eeac8e981d254faecc8a435219",
                    dependency: None,
                },
            ),
            entry(
                Backend::Metal,
                17_276_688,
                "e00958feecabd205a904fe6a3bab7083ec39bd47ee2915cb926d810cda1f8c32",
                Bundle {
                    directory: DIRECTORY,
                    bytes: 92_977_190,
                    digest: "844944ba05fb232e2054019aee05b7105d1311e641abb645810f2a3e7ecbf071",
                    dependency: None,
                },
            ),
            speech(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_work::releases::{Release, accepted, fetch};

    #[test]
    fn every_default_has_an_allowed_host_and_platform() {
        let sources = defaults();
        assert_eq!(VERSION, crate::model_work::memory::pool::RELEASE);
        for source in &sources.sources {
            let runtime = Runtime::parse(&source.runtime).unwrap();
            let hosts = fetch::release_hosts(runtime);
            let release = Release {
                runtime,
                backend: Backend::parse(&source.backend).unwrap(),
                version: source.version.clone(),
            };
            assert_eq!(accepted(&release), Ok(()));
            assert_eq!(
                sources.find(&release, &source.os, &source.architecture),
                Ok(source)
            );
            assert!(fetch::first_host_permitted(&source.address, hosts));
            assert!(sources.find(&release, "windows", "aarch64").is_err());
            let bundle = source.bundle.unwrap();
            assert_eq!(
                bundle.dependency.is_some(),
                release.backend == Backend::Cuda
            );
            assert!(crate::model_work::names::is_lower_hex(bundle.digest, 64));
        }
        let hosts = fetch::release_hosts(Runtime::LlamaServer);
        assert!(fetch::first_host_permitted(&CUDART.address(), hosts));
    }
}
