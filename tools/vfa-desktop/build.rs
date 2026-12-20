//! Embeds `brand/vfa.ico` in the Windows executable as icon resource 1, the
//! icon GPUI loads for its windows and the taskbar, and the one Explorer
//! shows; test binaries carry it as well. Nothing is done for other targets.
//!
//! The resource file is written here, without a resource compiler: the MSVC
//! linker accepts a compiled `.res` file as an input. `tests/brand_icon.rs`
//! checks that the icon matches the logos it is drawn from.

use std::{env, fs, path::PathBuf};

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
/// MOVEABLE | PURE | DISCARDABLE, as resource compilers write for icons.
const ICON_FLAGS: u16 = 0x1030;
/// LANG_NEUTRAL, SUBLANG_NEUTRAL.
const LANGUAGE: u16 = 0;

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let icon = manifest.join("brand").join("vfa.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let windows = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if !(windows && msvc) {
        return;
    }
    let bytes = fs::read(&icon).unwrap_or_else(|error| panic!("{}: {error}", icon.display()));
    let resource = resource_file(&bytes).unwrap_or_else(|error| panic!("brand/vfa.ico: {error}"));
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("vfa-icon.res");
    fs::write(&out, resource).expect("write the icon resource");
    // The application binary carries the icon. Test binaries carry it too:
    // GPUI loads resource 1 of the running executable, and native_smoke's
    // a11y scenario reads the window class icon of its own child window and
    // compares it with the application binary's resource 1.
    println!("cargo:rustc-link-arg-bins={}", out.display());
    println!("cargo:rustc-link-arg-tests={}", out.display());
}

fn u16_at(bytes: &[u8], at: usize) -> Result<u16, String> {
    bytes
        .get(at..at + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .ok_or_else(|| "truncated".to_string())
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32, String> {
    bytes
        .get(at..at + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .ok_or_else(|| "truncated".to_string())
}

/// One resource with ordinal type and name, padded to a 4-byte boundary.
fn push_resource(out: &mut Vec<u8>, kind: u16, name: u16, flags: u16, data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // DataSize
    out.extend_from_slice(&32u32.to_le_bytes()); // HeaderSize
    out.extend_from_slice(&[0xFF, 0xFF]);
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(&[0xFF, 0xFF]);
    out.extend_from_slice(&name.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&LANGUAGE.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // Version
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(data);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

/// A `.res` file holding each image of the `.ico` as an RT_ICON resource
/// (IDs 1..=n) and the group that lists them as RT_GROUP_ICON 1.
fn resource_file(ico: &[u8]) -> Result<Vec<u8>, String> {
    if u16_at(ico, 0)? != 0 || u16_at(ico, 2)? != 1 {
        return Err("not an icon file".into());
    }
    let count = u16_at(ico, 4)?;
    if count == 0 {
        return Err("no images".into());
    }
    let mut out = Vec::new();
    // A .res file starts with one empty resource.
    push_resource(&mut out, 0, 0, 0, &[]);
    let mut group = Vec::new();
    group.extend_from_slice(&0u16.to_le_bytes());
    group.extend_from_slice(&1u16.to_le_bytes());
    group.extend_from_slice(&count.to_le_bytes());
    for index in 0..count {
        let entry = 6 + usize::from(index) * 16;
        let header = ico.get(entry..entry + 12).ok_or("truncated directory")?;
        let size = u32_at(ico, entry + 8)? as usize;
        let offset = u32_at(ico, entry + 12)? as usize;
        let image = ico
            .get(offset..offset + size)
            .ok_or("image outside the file")?;
        let id = index + 1;
        push_resource(&mut out, RT_ICON, id, ICON_FLAGS, image);
        group.extend_from_slice(header);
        group.extend_from_slice(&id.to_le_bytes());
    }
    push_resource(&mut out, RT_GROUP_ICON, 1, ICON_FLAGS, &group);
    Ok(out)
}
