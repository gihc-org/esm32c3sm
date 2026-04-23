/* Place the app descriptor right after .text_dummy so it lands at
 * DROM base + 0x20 (0x3C000020), which is where the ESP32-C3 bootloader
 * expects to find it. */
SECTIONS {
  .flash.appdesc : ALIGN(4)
  {
    KEEP(*(.flash.appdesc))
  } > RODATA
}
INSERT AFTER .text_dummy;
