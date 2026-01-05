# ESP32-C6 Smart-LED Blinky (Rust)

A minimal example for controlling addressable LEDs (like WS2812B) using an **ESP32-C6** with the Rust `esp-hal` (v1.0.0). The project uses the RMT (Remote Control) peripheral to generate the precise timing required for Smart-LEDs.

## Hardware Requirements
- **Microcontroller:** ESP32-C6 (RISC-V)
- **LED:** WS2812B or compatible Smart-LED connected to **GPIO 15**
- **OS:** Manjaro Linux (Host system used for development)

## Project Configuration

The project's behavior and build process are defined by several configuration files:

### `Cargo.toml`
This file manages dependencies and hardware features.
* **`esp-hal` (1.0.0):** The Hardware Abstraction Layer. The `unstable` feature is enabled to access the latest RMT APIs.
* **`esp-backtrace`:** Provides a panic handler that prints backtraces to the console, essential for debugging `no_std` applications.
* **`palette`:** Used for color space calculations (HSV to RGB).

### `rust-toolchain.toml`
Specifies the Rust environment.
* **Channel:** `stable` (Since RISC-V support is stable in Rust).
* **Target:** `riscv32imac-unknown-none-elf` (The specific architecture for the ESP32-C6).

### `.cargo/config.toml` (Deep Dive)
This is where the magic happens for cross-compilation:
* **`runner`:** Usually set to `espflash flash --monitor`. This allows you to simply run `cargo run` to compile, flash, and open the serial monitor in one step.
* **`rustflags`:** * `-C link-arg=-Tlinkall.x`: Tells the linker to use the ESP32-C6 specific memory layout.
    * `-C force-frame-pointers`: Ensures better backtraces during a panic.
* **`build.target`:** Hardcodes the RISC-V target so you don't have to pass `--target` to every cargo command.

## Getting Started

1. **Install prerequisites:**
   ```bash
   cargo install espflash
   ```
Build the project:

Bash
```
cargo build --package blinky --bin blinky
```
Flash and Monitor:

Bash
```
cargo espflash flash --package blinky --monitor
```
Implementation Details
The code initializes the ESP32-C6 at 80MHz, sets up the RMT peripheral, and uses a HSV-loop to create a smooth rainbow effect on the LED.
