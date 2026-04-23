# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo run          # Byg, flash til boardet og åbn seriel monitor
cargo build        # Byg uden at flashe
cargo check        # Hurtig syntakstjek uden at bygge binær
```

## Hardware

- **Board:** ESP32-C3 Super Mini
- **Target:** `riscv32imc-unknown-none-elf` (RISC-V — kræver ikke Espressifs patchede Rust-fork)
- **Onboard LED:** GPIO8 (blå, active HIGH)
- **Toolchain:** Rust nightly (fastlåst i `rust-toolchain.toml`)

## Arkitektur

Projektet er `no_std` / bare metal via `esp-hal` — der er intet operativsystem. `cargo run` bygger og flasher i ét trin fordi `.cargo/config.toml` sætter `espflash flash --monitor` som runner.

Entry point er `fn main()` annoteret med `#[esp_hal::entry]`. Funktionen returnerer `!` (returnerer aldrig) og indeholder en uendelig `loop`.

Periferienheder tilgås via `esp_hal::init()` som returnerer en `Peripherals`-struct med ét felt per perifer (GPIO, SPI, I2C osv.). Hvert felt kan kun tages én gang (Rusts ownership-system sikrer eksklusiv adgang til hardware).

### App descriptor (`src/app_desc.rs` + `app_desc.x`)

`espflash 4.x` kræver en ESP-IDF `AppDescriptor` struct i binæren på adresse `0x3C000020` (DROM base + 0x20). `esp-hal 0.22` tilføjer den ikke automatisk.

`app_desc.x` (linker script) placerer `.flash.appdesc` sektionen lige efter `.text_dummy`, som ender præcis på `0x3C000020`. `build.rs` tilføjer projektmappen til linkerens søgesti og aktiverer scriptet.

## Systemafhængigheder (Ubuntu/Debian — ny installation)

```bash
sudo apt install build-essential              # C-linker krævet af Rust build scripts
sudo usermod -a -G dialout $USER             # seriel port-adgang til /dev/ttyACM0
cargo install espflash                        # flash-værktøj
```

Log ud og ind igen efter `usermod` for at gruppeskiftet træder i kraft.

## Kendte faldgruber (esp-hal 0.22 + espflash 4.x)

| Problem | Symptom | Løsning |
|---|---|---|
| `esp-println` feature konflikt | Build fejler med "expected exactly one feature from [jtag-serial, uart, auto]" | `default-features = false` på `esp-println` |
| Forkert entry macro | `error[E0433]: cannot find main in esp_hal` | Brug `#[esp_hal::entry]`, ikke `#[esp_hal::main]` |
| Manglende linker script | Linker fejl med undefined symbol `_bss_start` m.fl. | `rustflags = ["-C", "link-arg=-Tlinkall.x"]` |
| Manglende app descriptor | Boot loop med "Image requires efuse blk rev >= v144.38" | `src/app_desc.rs` + `app_desc.x` + `build.rs` |
