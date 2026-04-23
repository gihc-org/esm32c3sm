// ESP-IDF app descriptor — required by the 2nd stage bootloader and espflash 4.x.
// Must be placed at DROM base + 0x20 (handled by app_desc.x linker script).
// See: https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html

#[repr(C, packed)]
pub struct AppDescriptor {
    magic_word: u32,            // must be 0xABCD5432
    secure_version: u32,
    reserv1: [u32; 2],
    version: [u8; 32],
    project_name: [u8; 32],
    time: [u8; 16],
    date: [u8; 16],
    idf_ver: [u8; 32],
    app_elf_sha256: [u8; 32],
    min_efuse_blk_rev_full: u16, // major*100+minor, 0 = accept any
    max_efuse_blk_rev_full: u16, // 0xFFFF = accept any
    mmu_page_size: u8,
    reserv3: [u8; 3],
    reserv2: [u32; 18],
}

#[used]
#[link_section = ".flash.appdesc"]
pub static APP_DESCRIPTOR: AppDescriptor = AppDescriptor {
    magic_word: 0xABCD5432,
    secure_version: 0,
    reserv1: [0; 2],
    version: [0; 32],
    project_name: [0; 32],
    time: [0; 16],
    date: [0; 16],
    idf_ver: [0; 32],
    app_elf_sha256: [0; 32],
    min_efuse_blk_rev_full: 0,
    max_efuse_blk_rev_full: 0xFFFF,
    mmu_page_size: 0,
    reserv3: [0; 3],
    reserv2: [0; 18],
};
