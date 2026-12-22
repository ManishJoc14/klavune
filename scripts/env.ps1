$projectRoot = Split-Path -Parent $PSScriptRoot
if (Test-Path "$projectRoot/.tools/cargo/bin/cargo.exe") {
    $env:CARGO_HOME = "$projectRoot/.tools/cargo"
    $env:RUSTUP_HOME = "$projectRoot/.tools/rustup"
    $env:PATH = "$projectRoot/.tools/cargo/bin;" + $env:PATH
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "$projectRoot/.tools/rustup/toolchains/stable-x86_64-pc-windows-gnu/lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained/x86_64-w64-mingw32-gcc.exe"
    $env:PATH = "$projectRoot/.tools/mingw64/bin;" + (Split-Path $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER) + ";" + $env:PATH
    $env:KEYTONE_RC = "C:/Program Files (x86)/Windows Kits/10/bin/10.0.22000.0/x64/rc.exe"
    $env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
}
