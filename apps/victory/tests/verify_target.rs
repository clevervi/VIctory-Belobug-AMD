//! Verify a user-supplied title executable against the per-build signatures.
//!
//! Run with `VICTORY_TEST_EXE` set to the executable. Without it the test
//! skips, so the repository carries no game files. The expected bytes are the
//! signatures already in the tree; this test checks them against a build.

use std::path::PathBuf;

use victory_loader::{descriptor_sites, frame_rate, resolution};
use victory_pe::ImageInfo;

fn check(data: &[u8], info: &ImageInfo, what: &str, at: usize, expected: &[u8]) -> usize {
    let rva = u32::try_from(at).expect("image offset fits in 32 bits");
    let file = info
        .rva_to_file_offset(rva)
        .unwrap_or_else(|| panic!("{what}: image offset {rva:#x} is not file-backed"));
    let start = usize::try_from(file).expect("file offset fits in usize");
    let end = start
        .checked_add(expected.len())
        .filter(|end| *end <= data.len())
        .unwrap_or_else(|| panic!("{what}: expected bytes past the end of the file"));
    assert_eq!(
        &data[start..end],
        expected,
        "{what}: bytes at image offset {rva:#x} (file {start:#x}) differ"
    );
    1
}

#[test]
fn the_target_build_matches_the_signatures() {
    let Some(path) = std::env::var_os("VICTORY_TEST_EXE") else {
        eprintln!("VICTORY_TEST_EXE is not set; skipping the target signature check");
        return;
    };
    let path = PathBuf::from(path);
    let data =
        std::fs::read(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    let info = ImageInfo::parse(&data).unwrap_or_else(|e| panic!("parsing {}: {e}", path.display()));
    let hash = blake3::hash(&data).to_hex();
    match victory_game::identify(&hash) {
        Some(build) => println!("build {} ({hash})", build.label),
        None => panic!("unknown build {hash}; add it to KnownBuild before trusting its hooks"),
    }

    let mut checked = 0;
    for site in &descriptor_sites::SITES {
        checked += check(&data, &info, "descriptor store", site.window, site.bytes);
    }
    for call in &descriptor_sites::COPY_CALLS {
        checked += check(&data, &info, "descriptor copy call", call.window, call.bytes);
    }
    checked += check(
        &data,
        &info,
        "128-byte descriptor copy",
        descriptor_sites::COPY_128.window,
        descriptor_sites::COPY_128.bytes,
    );
    for site in &frame_rate::SITES {
        checked += check(&data, &info, "frame-rate site", site.at, site.bytes);
    }
    for site in [
        &resolution::OUTPUT,
        &resolution::POOL_CHECK,
        &resolution::OWN_SCALE,
        &resolution::FFX_SCALE,
        &resolution::PICKER,
    ] {
        checked += check(&data, &info, site.what, site.at, site.bytes);
    }

    assert_eq!(checked, 17, "the signature table changed; update the count");
    println!("{checked} signatures matched");
}
