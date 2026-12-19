# Build Sparkshaft for Windows x64

The source is Sparkshaft v0.14.1-hotfix.3 with Windows data-directory
support and POSIX-only directory synchronization gated to Unix.
Regular file writes are still flushed and use atomic replacement.

On Windows (with the Rust MSVC toolchain and Visual Studio C++ build tools):

    rustup toolchain install 1.100.1
    cargo +1.100.1 build --locked --release

The distributed build uses Rust 1.100.1 and the Windows gnullvm target
with LLVM-MinGW 20261215 (x86_64, msvcrt), from Linux:

    rustup target add --toolchain 1.100.1 x86_64-pc-windows-gnullvm
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
    export CC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang
    export AR_x86_64_pc_windows_gnullvm=llvm-ar
    CARGO_PROFILE_RELEASE_OPT_LEVEL=2 cargo +1.100.1 build --locked --release --target x86_64-pc-windows-gnullvm

LLVM-MinGW's bin directory must be on PATH. The direct Cargo build leaves
the executable under target/. For distribution, copy the assets directory
and license files alongside sparkshaft.exe. No game assets are downloaded
at runtime.

## Build the installer

Use Python 3 and NSIS 3 with makensis on PATH. From the repository directory,
stage the actual Windows x64 binary and then build the per-user installer
(use the appropriate binary path if you built with MSVC):

    python installer/stage.py target/x86_64-pc-windows-gnullvm/release/sparkshaft.exe windows-stage
    python installer/build-installer.py windows-stage Sparkshaft-Windows-x64-Setup.exe

The setup executable installs the game per-user, creates a Start menu shortcut,
and leaves saves in %LOCALAPPDATA%/sparkshaft alone when uninstalled.
The Blender intro can be skipped with Esc, Enter or Space, or disabled for a
launch using --skip-intro. It is also skipped with reduced-motion settings.
