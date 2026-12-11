// Reproducible-build stamps. The deployed mainnet program embeds exactly these
// two values (ROME_BUILD_INFO); they are fixed here instead of being read from
// git and the clock, so a rebuild of this source yields the deployed bytes.
// A new release must update both constants.
const GIT_HASH: &str = "8ea07c7d54352bfbb772fa1bc276564f0b3ea16c";
const COMPILE_DATETIME: &str = "2026-09-22T21:43:30Z";

fn main() {
    let rustc_version = compile_time::rustc_version_str!();

    println!("cargo:rustc-env=GIT_HASH={}", GIT_HASH);
    println!("cargo:rustc-env=CARGO_CFG_FEATURE={}", features());
    println!("cargo:rustc-env=RUSTC_VERSION={}", rustc_version);
    println!("cargo:rustc-env=COMPILE_DATETIME={}", COMPILE_DATETIME);

    println!("cargo:rerun-if-changed=build.rs");
}

fn features() -> String {
    let mut vec: Vec<&str> = vec![];

    macro_rules! f {
        ($feature:expr) => {
            #[cfg(feature = $feature)]
            vec.push($feature);
        }
    }

    f!("no-logs");
    f!("custom-panic");
    f!("custom-heap");
    f!("no-entrypoint");
    f!("testnet");
    f!("mainnet");
    f!("ci");
    f!("no-logs");
    f!("verbose-logs");

    println!("{}", vec.join(","));
    vec.join(",")
}
