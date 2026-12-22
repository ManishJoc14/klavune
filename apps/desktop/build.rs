fn main() {
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        for path in [
            "../../assets",
            "../../soundpacks",
            "../website/public",
            "../../tools/validate_audio.py",
            "../../tools/recorded.py",
            "../../docs/audio-analysis.json",
        ] {
            println!("cargo:rerun-if-changed={path}");
        }
        assert!(
            std::process::Command::new("python")
                .arg("../../tools/validate_audio.py")
                .status()
                .expect("Python required for audio review")
                .success(),
            "Audio validation failed"
        );
    }
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/keytone.ico");
    if let Ok(rc) = std::env::var("KEYTONE_RC") {
        let out =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output directory"));
        let res = out.join("keytone.res");
        let obj = out.join("keytone.obj");
        assert!(
            std::process::Command::new(&rc)
                .args(["/nologo", "/fo"])
                .arg(&res)
                .arg("app.rc")
                .status()
                .expect("Windows SDK rc")
                .success()
        );
        assert!(
            std::process::Command::new(
                r"C:\Windows\Microsoft.NET\Framework64\v4.0.30319\cvtres.exe"
            )
            .args(["/machine:x64", "/nologo"])
            .arg(format!("/out:{}", obj.display()))
            .arg(res)
            .status()
            .expect("cvtres")
            .success()
        );
        println!("cargo:rustc-link-arg={}", obj.display());
        return;
    }
    embed_resource::compile("app.rc", embed_resource::NONE)
        .manifest_required()
        .expect("Windows resources must compile");
}
