fn main() {
    // Объявляем свои команды: тогда вызывать их можно только с явным разрешением
    // из capabilities/, и сайты сервисов их не получат.
    let manifest =
        tauri_build::AppManifest::new().commands(&["list_services", "open_tab", "show_home"]);
    let attributes = tauri_build::Attributes::new().app_manifest(manifest);

    if let Err(err) = tauri_build::try_build(attributes) {
        panic!("tauri-build failed: {err:#}");
    }
}
