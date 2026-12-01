use serde::Serialize;
use tauri::AppHandle;

#[derive(Serialize)]
pub struct FontFaces {
    regular: String,
    bold: Option<String>,
}

#[cfg(target_os = "macos")]
async fn with_font_manager<T: Send + 'static>(
    app: AppHandle,
    operation: impl FnOnce(&objc2_app_kit::NSFontManager) -> T + Send + 'static,
) -> Result<T, String> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSFontManager;

    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.run_on_main_thread(move || {
        let result = MainThreadMarker::new()
            .map(|main_thread| operation(&NSFontManager::sharedFontManager(main_thread)));
        let _ = sender.send(result);
    })
    .map_err(|error| error.to_string())?;

    receiver
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "Could not access the macOS font manager".to_string())
}

#[tauri::command]
pub async fn list_local_font_families(app: AppHandle) -> Result<Option<Vec<String>>, String> {
    #[cfg(target_os = "macos")]
    return with_font_manager(app, |manager| {
        manager
            .availableFontFamilies()
            .iter()
            .map(|family| family.to_string())
            .collect()
    })
    .await
    .map(Some);

    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        Ok(None)
    }
}

#[tauri::command]
pub async fn get_local_font_faces(app: AppHandle, family: String) -> Result<Option<FontFaces>, String> {
    #[cfg(target_os = "macos")]
    return with_font_manager(app, move |manager| {
        use objc2_app_kit::NSFontTraitMask;
        use objc2_foundation::NSString;

        let family = NSString::from_str(&family);
        let regular = manager
            .fontWithFamily_traits_weight_size(&family, NSFontTraitMask::empty(), 5, 16.0)?
            .fontName()
            .to_string();
        let bold = manager
            .fontWithFamily_traits_weight_size(&family, NSFontTraitMask::BoldFontMask, 9, 16.0)
            .map(|font| font.fontName().to_string())
            .filter(|name| name != &regular);
        Some(FontFaces { regular, bold })
    })
    .await;

    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, family);
        Ok(None)
    }
}
