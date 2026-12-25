//! Platform workflow contracts for the pinned template and local wheel replay.
use std::fs;
use std::path::Path;

fn workflow(name: &str) -> String {
    fs::read_to_string(format!(".github/workflows/{name}.yml")).unwrap()
}

#[test]
fn workflows_use_local_jobs_and_portable_runners() {
    // Given all workflows, when inspected, then jobs stay local and CPUs portable.
    for entry in fs::read_dir(".github/workflows").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "yml") {
            let text = fs::read_to_string(path).unwrap();
            for line in text.lines() {
                if line.contains("uses:") {
                    assert!(!line.contains("/.github/workflows/"), "{line}");
                    let pin = line
                        .split_once('@')
                        .unwrap()
                        .1
                        .split_whitespace()
                        .next()
                        .unwrap();
                    assert_eq!(pin.len(), 40, "{line}");
                    assert!(pin.bytes().all(|byte| byte.is_ascii_hexdigit()));
                }
            }
            for retired in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
                assert!(!text.contains(retired), "{retired}");
            }
        }
    }
}

#[test]
fn platform_templates_have_library_values_and_keep_publish() {
    // Given the pinned templates, when adapted, then the library owns each matrix.
    for name in ["release-ci", "wheels", "c-release"] {
        let text = workflow(name);
        let source = fs::read_to_string(format!("docs/sources/ci-template/{name}.yml")).unwrap();
        assert!(source.contains("ricemath-roots"));
        assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-orthopoly-capi"));
        assert!(text.contains("GIT_CONFIG_VALUE_1: lf"));
        assert!(!text.contains("ricemath-roots"));
        assert!(!text.contains("pyrmathroots"));
    }
    let release = workflow("release-ci");
    for job in ["native", "musl", "emulated"] {
        assert!(release.contains(&format!("\n  {job}:\n")));
    }
    assert!(release.contains("tags: ['v*']"));
    assert!(release.contains("workflow_dispatch:"));
    let wheels = workflow("wheels");
    let (_, publish) = wheels.split_once("\n  publish:\n").unwrap();
    assert!(publish.contains("name: pypi"));
    assert!(publish.contains("url: https://pypi.org/p/pyrmathorthopoly"));
    assert!(publish.contains("pyrmathorthopoly-*)"));
    assert!(publish.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(publish.contains("id-token: write"));
}

#[test]
fn wheel_images_and_native_runners_replay_local_fixtures() {
    // Given image and native builds, when wheels are installed, then both replay local fixtures.
    let all = workflow("wheels");
    let wheels = all.split_once("\n  sdist:\n").unwrap().0.to_string();
    assert_eq!(wheels.matches("python/tests/test_replay.py").count(), 2);
    assert_eq!(wheels.matches("RICEMATH_ORTHOPOLY_TRANSCRIPT=").count(), 2);
    assert_eq!(
        wheels.matches("--example \"$LIB_REPLAY_EXAMPLE\"").count(),
        2
    );
    assert!(wheels.contains("LIB_REPLAY_EXAMPLE: fixture_results"));
    assert!(Path::new("wasm/examples/fixture_results.rs").is_file());
    assert!(!wheels.contains("catalog"));
    assert!(!wheels.contains("wheel_replay.py"));
    for platform in [
        "linux-i686",
        "musllinux-aarch64",
        "windows-arm64",
        "macos-x86_64",
    ] {
        assert!(wheels.contains(platform), "{platform}");
    }
    assert!(wheels.contains("export RUSTUP_TOOLCHAIN=stable"));
    assert!(wheels.contains("python -m maturin build --release --locked"));
}

#[test]
fn source_package_and_free_threaded_jobs_publish_only_extra_artifacts() {
    // Given the wheels workflow, when read, then sdist and freethreaded upload extra-* only.
    let all = workflow("wheels");
    let (_, rest) = all.split_once("\n  sdist:\n").unwrap();
    let (sdist, rest) = rest.split_once("\n  freethreaded:\n").unwrap();
    let (free, publish) = rest.split_once("\n  publish:\n").unwrap();
    assert!(sdist.contains("name: extra-sdist"));
    assert!(sdist.contains("tools/python/sdist_install_check.sh"));
    assert!(!sdist.contains("capi\"") && !sdist.contains("cargo build"));
    assert!(free.contains("name: extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}"));
    assert!(free.contains("python: [\"3.14t\"]"));
    assert!(free.contains("--no-default-features --features free-threaded"));
    assert!(free.contains("fail-fast: false"));
    assert!(free.contains("endsWith(github.ref, '.0.0')"));
    for job in [sdist, free] {
        assert!(!job.contains("name: wheels-"));
    }
    assert!(publish.contains("pattern: wheels-*"));
    assert!(publish.contains("needs: wheels\n"));
}
