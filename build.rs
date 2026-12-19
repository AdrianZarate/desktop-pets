//! Embeds `assets/icon.ico` into the `.exe` as an `RT_GROUP_ICON`/`RT_ICON`
//! resource without `rc.exe` or `windres`: this build script writes a COFF
//! object file containing a `.rsrc` section in pure Rust and links it into the
//! binary. Regenerate `assets/icon.ico` with
//! `cargo run --example make_icon -- assets/icon.ico`.

use std::env;
use std::fs;
use std::path::PathBuf;

const RT_ICON: u32 = 3;
const RT_GROUP_ICON: u32 = 14;
const LANG_NEUTRAL: u32 = 0;

const COFF_MACHINE_AMD64: u16 = 0x8664;
const IMAGE_REL_AMD64_ADDR32NB: u16 = 0x0003;
const IMAGE_SYM_CLASS_STATIC: u8 = 3;
const SECTION_INITIALIZED_DATA_READ: u32 = 0x4030_0040;

struct IconEntry {
    width: u8,
    height: u8,
    color_count: u8,
    planes: u16,
    bit_count: u16,
    data: Vec<u8>,
}

struct ResourceSection {
    bytes: Vec<u8>,
    /// Section-relative offsets of the data-entry RVAs that need an
    /// `IMAGE_REL_AMD64_ADDR32NB` relocation against `.rsrc`.
    relocations: Vec<u32>,
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let ico_path = manifest_dir.join("assets").join("icon.ico");
    let ico = fs::read(&ico_path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", ico_path.display()));
    let entries = parse_ico(&ico)
        .unwrap_or_else(|error| panic!("cannot parse {}: {error}", ico_path.display()));
    let resource = build_resource_section(&entries);
    let object = build_coff_object(&resource);

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let object_path = out_dir.join("mascota-virtual-icon.o");
    fs::write(&object_path, &object).expect("write icon resource object");
    println!(
        "cargo:rustc-link-arg-bin=mascota-virtual={}",
        object_path.display()
    );
}

fn parse_ico(bytes: &[u8]) -> Result<Vec<IconEntry>, String> {
    if bytes.len() < 6 || bytes[0..4] != [0, 0, 1, 0] {
        return Err("not an .ico file".to_string());
    }
    let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    let mut entries = Vec::with_capacity(count);
    for index in 0..count {
        let start = 6 + index * 16;
        let directory = bytes
            .get(start..start + 16)
            .ok_or("truncated .ico directory")?;
        let size = u32::from_le_bytes(directory[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(directory[12..16].try_into().unwrap()) as usize;
        let data = bytes
            .get(offset..offset + size)
            .ok_or("truncated .ico entry payload")?
            .to_vec();
        entries.push(IconEntry {
            width: directory[0],
            height: directory[1],
            color_count: directory[2],
            planes: u16::from_le_bytes(directory[4..6].try_into().unwrap()),
            bit_count: u16::from_le_bytes(directory[6..8].try_into().unwrap()),
            data,
        });
    }
    Ok(entries)
}

fn align4(value: u32) -> u32 {
    (value + 3) & !3
}

fn build_resource_section(entries: &[IconEntry]) -> ResourceSection {
    let count = entries.len() as u32;
    let root_dir = 0u32;
    let icon_type_dir = 16 + 2 * 8;
    let group_type_dir = icon_type_dir + 16 + 8 * count;
    let icon_id_dirs: Vec<u32> = (0..count)
        .map(|index| group_type_dir + 24 + 24 * index)
        .collect();
    let group_id_dir = group_type_dir + 24 + 24 * count;
    let icon_data_entries: Vec<u32> = (0..count)
        .map(|index| group_id_dir + 24 + 16 * index)
        .collect();
    let group_data_entry = group_id_dir + 24 + 16 * count;

    let mut cursor = align4(group_data_entry + 16);
    let mut icon_blob_offsets = Vec::with_capacity(entries.len());
    for entry in entries {
        icon_blob_offsets.push(cursor);
        cursor = align4(cursor + entry.data.len() as u32);
    }
    let group_blob_offset = cursor;
    let group_blob = group_icon_blob(entries);
    let total = cursor + group_blob.len() as u32;

    let mut bytes = vec![0u8; total as usize];
    write_directory(
        &mut bytes,
        root_dir,
        &[(RT_ICON, icon_type_dir), (RT_GROUP_ICON, group_type_dir)],
        true,
    );
    let icon_ids: Vec<(u32, u32)> = icon_id_dirs
        .iter()
        .enumerate()
        .map(|(index, &offset)| (index as u32 + 1, offset))
        .collect();
    write_directory(&mut bytes, icon_type_dir, &icon_ids, true);
    write_directory(&mut bytes, group_type_dir, &[(1, group_id_dir)], true);

    let mut relocations = Vec::with_capacity(entries.len() + 1);
    for index in 0..entries.len() {
        write_directory(
            &mut bytes,
            icon_id_dirs[index],
            &[(LANG_NEUTRAL, icon_data_entries[index])],
            false,
        );
        write_data_entry(
            &mut bytes,
            icon_data_entries[index],
            icon_blob_offsets[index],
            entries[index].data.len() as u32,
        );
        relocations.push(icon_data_entries[index]);

        let start = icon_blob_offsets[index] as usize;
        bytes[start..start + entries[index].data.len()].copy_from_slice(&entries[index].data);
    }
    write_directory(
        &mut bytes,
        group_id_dir,
        &[(LANG_NEUTRAL, group_data_entry)],
        false,
    );
    write_data_entry(
        &mut bytes,
        group_data_entry,
        group_blob_offset,
        group_blob.len() as u32,
    );
    relocations.push(group_data_entry);
    let start = group_blob_offset as usize;
    bytes[start..start + group_blob.len()].copy_from_slice(&group_blob);

    ResourceSection { bytes, relocations }
}

/// Writes an `IMAGE_RESOURCE_DIRECTORY` header plus its ID entries. The high
/// bit of an entry offset marks a subdirectory; leaf entries point straight at
/// an `IMAGE_RESOURCE_DATA_ENTRY`.
fn write_directory(bytes: &mut [u8], offset: u32, entries: &[(u32, u32)], subdirectories: bool) {
    let base = offset as usize;
    bytes[base + 14..base + 16].copy_from_slice(&(entries.len() as u16).to_le_bytes());
    for (index, &(id, child)) in entries.iter().enumerate() {
        let entry = base + 16 + index * 8;
        bytes[entry..entry + 4].copy_from_slice(&id.to_le_bytes());
        let child = if subdirectories {
            child | 0x8000_0000
        } else {
            child
        };
        bytes[entry + 4..entry + 8].copy_from_slice(&child.to_le_bytes());
    }
}

/// Writes an `IMAGE_RESOURCE_DATA_ENTRY`. The RVA field holds the
/// section-relative offset as its relocation addend.
fn write_data_entry(bytes: &mut [u8], offset: u32, data_offset: u32, size: u32) {
    let base = offset as usize;
    bytes[base..base + 4].copy_from_slice(&data_offset.to_le_bytes());
    bytes[base + 4..base + 8].copy_from_slice(&size.to_le_bytes());
}

/// `RT_GROUP_ICON` payload: `GRPICONDIR` + one `GRPICONDIRENTRY` per icon.
fn group_icon_blob(entries: &[IconEntry]) -> Vec<u8> {
    let mut blob = Vec::new();
    blob.extend_from_slice(&0u16.to_le_bytes()); // reserved
    blob.extend_from_slice(&1u16.to_le_bytes()); // resource type: icon
    blob.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    for (index, entry) in entries.iter().enumerate() {
        blob.push(entry.width);
        blob.push(entry.height);
        blob.push(entry.color_count);
        blob.push(0);
        blob.extend_from_slice(&entry.planes.to_le_bytes());
        blob.extend_from_slice(&entry.bit_count.to_le_bytes());
        blob.extend_from_slice(&(entry.data.len() as u32).to_le_bytes());
        blob.extend_from_slice(&(index as u16 + 1).to_le_bytes());
    }
    blob
}

fn build_coff_object(resource: &ResourceSection) -> Vec<u8> {
    let file_header_size = 20usize;
    let section_header_size = 40usize;
    let data_offset = file_header_size + section_header_size;
    let relocation_offset = align4((data_offset + resource.bytes.len()) as u32) as usize;
    let symbol_offset =
        align4((relocation_offset + resource.relocations.len() * 10) as u32) as usize;
    let symbol_count = 2u32; // `.rsrc` section symbol + its auxiliary record
    let symbol_table_size = symbol_count as usize * 18;
    let string_table_offset = symbol_offset + symbol_table_size;

    let mut object = vec![0u8; string_table_offset + 4];

    // COFF file header.
    object[0..2].copy_from_slice(&COFF_MACHINE_AMD64.to_le_bytes());
    object[2..4].copy_from_slice(&1u16.to_le_bytes()); // sections
    object[8..12].copy_from_slice(&(symbol_offset as u32).to_le_bytes());
    object[12..16].copy_from_slice(&symbol_count.to_le_bytes());

    // Section header for `.rsrc`.
    let header = file_header_size;
    object[header..header + 8].copy_from_slice(b".rsrc\0\0\0");
    object[header + 16..header + 20].copy_from_slice(&(resource.bytes.len() as u32).to_le_bytes());
    object[header + 20..header + 24].copy_from_slice(&(data_offset as u32).to_le_bytes());
    object[header + 24..header + 28].copy_from_slice(&(relocation_offset as u32).to_le_bytes());
    object[header + 32..header + 34]
        .copy_from_slice(&(resource.relocations.len() as u16).to_le_bytes());
    object[header + 36..header + 40].copy_from_slice(&SECTION_INITIALIZED_DATA_READ.to_le_bytes());

    object[data_offset..data_offset + resource.bytes.len()].copy_from_slice(&resource.bytes);

    // Relocations turn the data-entry addends into RVAs at link time.
    for (index, &offset) in resource.relocations.iter().enumerate() {
        let relocation = relocation_offset + index * 10;
        object[relocation..relocation + 4].copy_from_slice(&offset.to_le_bytes());
        object[relocation + 4..relocation + 8].copy_from_slice(&0u32.to_le_bytes());
        object[relocation + 8..relocation + 10]
            .copy_from_slice(&IMAGE_REL_AMD64_ADDR32NB.to_le_bytes());
    }

    // Symbol table: `.rsrc` section symbol plus auxiliary section definition.
    object[symbol_offset..symbol_offset + 8].copy_from_slice(b".rsrc\0\0\0");
    object[symbol_offset + 12..symbol_offset + 14].copy_from_slice(&1i16.to_le_bytes());
    object[symbol_offset + 16] = IMAGE_SYM_CLASS_STATIC;
    object[symbol_offset + 17] = 1; // one auxiliary record

    let auxiliary = symbol_offset + 18;
    object[auxiliary..auxiliary + 4].copy_from_slice(&(resource.bytes.len() as u32).to_le_bytes());
    object[auxiliary + 4..auxiliary + 6]
        .copy_from_slice(&(resource.relocations.len() as u16).to_le_bytes());

    object
}
