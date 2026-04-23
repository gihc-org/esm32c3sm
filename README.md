# Blinky — ESP32-C3 Super Mini

Blinker den indbyggede blå LED på ESP32-C3 Super Mini. Skrevet i Rust med [esp-hal](https://github.com/esp-rs/esp-hal) (no_std, bare metal).

## Hardware

- **Board:** ESP32-C3 Super Mini
- **LED:** GPIO8 (blå, indbygget på boardet)
- **Arkitektur:** RISC-V (`riscv32imc-unknown-none-elf`)

## Krav

- [Rust](https://rustup.rs/) med nightly toolchain
- [espflash](https://github.com/esp-rs/espflash) 4.x
- C-linker (`cc`) — del af `build-essential` på Ubuntu/Debian
- Seriel port-adgang — brugeren skal være i `dialout`-gruppen

## Installation

```bash
# Systemafhængigheder (Ubuntu/Debian)
sudo apt install build-essential
sudo usermod -a -G dialout $USER   # log ud og ind igen bagefter

# Rust toolchain
rustup toolchain install nightly
rustup target add riscv32imc-unknown-none-elf --toolchain nightly
cargo install espflash
```

## Byg og flash

Tilslut ESP32-C3 via USB, og kør:

```bash
cargo run
```

Dette bygger projektet, flasher det til boardet og åbner en seriel monitor.

## Projektstruktur

```
blinky/
├── src/
│   ├── main.rs          # Programmets kode — GPIO og blink-løkke
│   └── app_desc.rs      # ESP-IDF app descriptor (krævet af bootloader)
├── .cargo/
│   └── config.toml      # Target, linker flags og flash-runner
├── app_desc.x           # Linker script der placerer app descriptor korrekt
├── build.rs             # Aktiverer app_desc.x under kompilering
├── Cargo.toml           # Dependencies
├── rust-toolchain.toml  # Fastlåser Rust nightly
└── README.md
```

## Tekniske noter

Denne opsætning kræver en del ikke-åbenlys konfiguration på grund af et
compatibility-gap mellem **esp-hal 0.22** og **espflash 4.x**:

### App descriptor

espflash 4.x kræver at binæren indeholder en ESP-IDF `AppDescriptor`-struct
på en fast adresse (`0x3C000020` — DROM base + 0x20). Uden den læser den
2. stages bootloader tilfældig data som descriptor og afviser programmet med
en fejl som:

```
Image requires efuse blk rev >= v144.38, but chip is v1.3
```

esp-hal 0.22 tilføjer ikke denne descriptor automatisk, så den er implementeret
manuelt i `src/app_desc.rs`. Linker scriptet `app_desc.x` sørger for at den
lander på den rigtige adresse, og `build.rs` aktiverer scriptet under build.

### Linker script

esp-hal genererer `linkall.x` under build, men linkeren bruger den ikke
automatisk. Den aktiveres via `rustflags` i `.cargo/config.toml`:

```toml
rustflags = ["-C", "link-arg=-Tlinkall.x", "-C", "link-arg=-Tapp_desc.x"]
```

### esp-println features

`esp-backtrace` trækker `esp-println` ind som dependency. `esp-println` kræver
præcis én af `[jtag-serial, uart, auto]`, men dens default features inkluderer
`auto`. Derfor skal `esp-println` tilføjes eksplicit med `default-features = false`:

```toml
esp-println = { version = "0.12", features = ["esp32c3", "jtag-serial"], default-features = false }
```

`jtag-serial` er korrekt valg til ESP32-C3 Super Mini da boardet bruger den
indbyggede USB-JTAG controller til seriel kommunikation over USB-C kablet.
