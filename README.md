<h1 align="center">Vasabi</h1>
<p align="center"><img src="/assets/logo.svg" width="128"/></p>
<p align="center">Vasabi is a modern and fast real-time MIDI player written in Rust. Fork of <a href="https://github.com/BlackMIDIDevs/wasabi">Wasabi</a>.</p>
<p align="center">
<img alt="GitHub License" src="https://img.shields.io/github/license/BeHear/Vasabi">
<img alt="GitHub Release" src="https://img.shields.io/github/v/release/BeHear/Vasabi">
<img alt="GitHub Downloads (all assets, all releases)" src="https://img.shields.io/github/downloads/BeHear/Vasabi/total">
</p>

## Features

- Extremely fast and optimized rendering using Vulkan
- Easy to use and configurable
- Integrated MIDI synthesizer (XSynth), alongside with KDMAPI and MIDI device support
- Partial support for Zenith color palettes

## Installation

Vasabi is a portable application and does not require an installation.
Your system must support Vulkan.

### Option A *(recommended)*

You can download and run a pre-built binary of Vasabi from the [releases page.](https://github.com/BeHear/Vasabi/releases)

### Option B *(advanced)*

You can build Vasabi yourself by following these steps:

- Clone the repository using `git clone https://github.com/BeHear/Vasabi.git` (or [download as a ZIP from GitHub](https://github.com/BeHear/Vasabi/archive/refs/heads/main.zip))
- Make sure that the [Rust toolchain](https://rustup.rs/) and the [Vulkan SDK](https://vulkan.lunarg.com/) are both installed on your system
- Inside the project directory run the following command to build Vasabi: `cargo build --release`
    - Optionally you can add `RUSTFLAGS="-C target-cpu=native"` to your environment before compiling to optimize XSynth for your specific CPU
- After the compilation is finished, you will find the binary under `./target/release`

## Usage

- Before you can play a MIDI, you need to add soundfonts to the synthesizer by going to `Menu -> Settings -> SoundFonts`
- To open a MIDI, click the folder icon on the top left, or press `Ctrl+O` on your keyboard
- To find out about other keyboard shortcuts, head to `Menu -> Shortcuts`

## Screenshot

<p align="center"><img src="/assets/screenshot.png"/></p>

## Credits

This project is a fork of [Wasabi](https://github.com/BlackMIDIDevs/wasabi) by BlackMIDIDevs.

## License
Vasabi is licensed under the [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0.en.html#license-text).
