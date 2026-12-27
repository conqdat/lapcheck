fn main() -> Result<(), Box<dyn std::error::Error>> {
    slint_build::compile("ui/app.slint")?;

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("ui/assets/brand/lapcheck-icon.rc", embed_resource::NONE)
            .manifest_optional()
            .map_err(|error| format!("failed to embed Windows icon: {error}"))?;
        println!("cargo:rerun-if-changed=ui/assets/brand/lapcheck-icon.rc");
        println!("cargo:rerun-if-changed=ui/assets/brand/lapcheck.ico");
    }

    Ok(())
}
