//! Win32 extraction of icons from `.exe`, `.dll`, `.mun`, `.ico`, and `.lnk` files, encoded to PNG bytes.

use std::path::Path;

use crate::icons::model::IconError;

/// Extracts the icon at `index` (0-based index or negative Win32 resource ID) from `source` as PNG bytes.
#[cfg(windows)]
pub fn extract_icon_png(source: &Path, index: i32) -> Result<Vec<u8>, IconError> {
    use std::ffi::OsStr;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC,
    };
    use windows_sys::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, GetIconInfo, HICON, ICONINFO, PrivateExtractIconsW,
    };

    struct IconGuard(HICON);
    impl Drop for IconGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    DestroyIcon(self.0);
                }
            }
        }
    }

    struct BitmapGuard(*mut core::ffi::c_void);
    impl Drop for BitmapGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    DeleteObject(self.0);
                }
            }
        }
    }

    if !source.exists() {
        return Err(IconError::NotFound);
    }

    let wide: Vec<u16> = OsStr::new(source)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let is_shortcut = source
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"));

    let hicon = if is_shortcut {
        let mut info: SHFILEINFOW = unsafe { std::mem::zeroed() };
        let result = unsafe {
            SHGetFileInfoW(
                wide.as_ptr(),
                0,
                &mut info,
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            )
        };
        if result == 0 || info.hIcon.is_null() {
            return Err(IconError::NoIconInFile);
        }
        IconGuard(info.hIcon)
    } else {
        let mut extracted: HICON = null_mut();
        for size in [128, 64, 48, 32] {
            let mut icon_id: u32 = 0;
            let count = unsafe {
                PrivateExtractIconsW(
                    wide.as_ptr(),
                    index,
                    size,
                    size,
                    &mut extracted,
                    &mut icon_id,
                    1,
                    0,
                )
            };
            if count > 0 && !extracted.is_null() {
                break;
            }
            extracted = null_mut();
        }
        if extracted.is_null() {
            return Err(IconError::NoIconInFile);
        }
        IconGuard(extracted)
    };

    let mut icon_info: ICONINFO = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetIconInfo(hicon.0, &mut icon_info) };
    if ok == 0 {
        return Err(IconError::NoIconInFile);
    }
    let color_bmp = BitmapGuard(icon_info.hbmColor);
    let mask_bmp = BitmapGuard(icon_info.hbmMask);

    let target_bmp = if !color_bmp.0.is_null() {
        color_bmp.0
    } else {
        mask_bmp.0
    };
    if target_bmp.is_null() {
        return Err(IconError::NoIconInFile);
    }

    let mut bm: BITMAP = unsafe { std::mem::zeroed() };
    let got = unsafe {
        GetObjectW(
            target_bmp,
            size_of::<BITMAP>() as i32,
            (&mut bm as *mut BITMAP).cast(),
        )
    };
    if got == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
        return Err(IconError::NoIconInFile);
    }

    let width = bm.bmWidth as usize;
    let is_monochrome = color_bmp.0.is_null();
    let height = if is_monochrome {
        (bm.bmHeight / 2).max(1) as usize
    } else {
        bm.bmHeight as usize
    };

    let screen_dc = unsafe { GetDC(null_mut()) };
    let mem_dc = unsafe { CreateCompatibleDC(screen_dc) };
    let mut header = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            // Negative height yields top-down scanlines.
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [unsafe { std::mem::zeroed() }],
    };

    let mut pixels = vec![0u8; width * height * 4];
    let lines = unsafe {
        GetDIBits(
            mem_dc,
            target_bmp,
            0,
            height as u32,
            pixels.as_mut_ptr().cast(),
            &mut header,
            DIB_RGB_COLORS,
        )
    };

    let mut has_alpha = false;
    for chunk in pixels.as_chunks_mut::<4>().0 {
        chunk.swap(0, 2); // BGRA -> RGBA
        if chunk[3] != 0 {
            has_alpha = true;
        }
    }

    // Legacy icons store transparency in the 1-bit AND mask rather than the alpha channel.
    if lines > 0 && !has_alpha && !mask_bmp.0.is_null() {
        let mut mask_pixels = vec![0u8; width * height * 4];
        let mask_lines = unsafe {
            GetDIBits(
                mem_dc,
                mask_bmp.0,
                0,
                height as u32,
                mask_pixels.as_mut_ptr().cast(),
                &mut header,
                DIB_RGB_COLORS,
            )
        };
        if mask_lines > 0 {
            for (rgba, mask) in pixels
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(mask_pixels.as_chunks::<4>().0.iter())
            {
                let transparent = mask[0] > 127;
                rgba[3] = if transparent { 0 } else { 255 };
                if is_monochrome && !transparent {
                    rgba[0] = 255 - rgba[0];
                    rgba[1] = 255 - rgba[1];
                    rgba[2] = 255 - rgba[2];
                }
            }
        }
    }

    unsafe {
        if !mem_dc.is_null() {
            DeleteDC(mem_dc);
        }
        if !screen_dc.is_null() {
            ReleaseDC(null_mut(), screen_dc);
        }
    }
    let _ = null::<u8>();

    if lines == 0 {
        return Err(IconError::NoIconInFile);
    }

    let mut png_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png_bytes, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|error| IconError::Io {
            detail: error.to_string(),
        })?;
        writer
            .write_image_data(&pixels)
            .map_err(|error| IconError::Io {
                detail: error.to_string(),
            })?;
    }
    Ok(png_bytes)
}

#[cfg(not(windows))]
pub fn extract_icon_png(_source: &Path, _index: i32) -> Result<Vec<u8>, IconError> {
    Err(IconError::UnsupportedFormat)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn extracts_icon_from_shell32_dll() {
        let shell32 = Path::new(r"C:\Windows\System32\shell32.dll");
        if !shell32.exists() {
            return;
        }
        let png = extract_icon_png(shell32, 3).expect("shell32 folder icon should extract");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(png.len() > 100);
    }
}
