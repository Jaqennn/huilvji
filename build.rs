#[path = "src/icon.rs"]
mod icon;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_resources();
    }
}

#[cfg(windows)]
fn embed_windows_resources() {
    use std::path::PathBuf;

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR not set"));
    let ico_path = out_dir.join("huilvji.ico");

    // Multi-resolution ICO for crisp rendering across 100%~200% Win10 DPI scales
    let sizes: &[u32] = &[16, 32, 48, 64, 128];
    let ico_bytes = build_ico(sizes);
    std::fs::write(&ico_path, ico_bytes).expect("failed to write generated icon.ico");

    // Use forward slashes so rc.exe never misinterprets backslashes as escape sequences
    let ico_path_str = ico_path.to_string_lossy().replace('\\', "/");

    let mut res = winresource::WindowsResource::new();
    res.set_icon(&ico_path_str);
    res.set_language(0x0804); // Simplified Chinese (PRC)
    res.set("ProductName", "汇率计");
    res.set("FileDescription", "汇率计 - 轻量级桌面汇率换算工具");
    res.set("OriginalFilename", "汇率计.exe");
    res.set("InternalName", "huilvji");

    if let Err(err) = res.compile() {
        panic!("Failed to compile Windows resources: {err}");
    }
}

#[cfg(not(windows))]
fn embed_windows_resources() {}

#[cfg(windows)]
fn build_ico(sizes: &[u32]) -> Vec<u8> {
    let mut images: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());
    for &size in sizes {
        let rgba = icon::render_icon_rgba(size);
        let dib = rgba_to_ico_dib(&rgba, size);
        images.push((size, dib));
    }

    let count = images.len() as u16;
    let header_size = 6 + (images.len() * 16);
    let total_size = header_size + images.iter().map(|(_, d)| d.len()).sum::<usize>();
    let mut buf = Vec::with_capacity(total_size);

    // ICONDIR
    buf.extend_from_slice(&0u16.to_le_bytes()); // idReserved
    buf.extend_from_slice(&1u16.to_le_bytes()); // idType = ICO
    buf.extend_from_slice(&count.to_le_bytes()); // idCount

    // ICONDIRENTRY list
    let mut offset = header_size as u32;
    for (size, dib) in &images {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        buf.push(dim); // bWidth
        buf.push(dim); // bHeight
        buf.push(0); // bColorCount
        buf.push(0); // bReserved
        buf.extend_from_slice(&1u16.to_le_bytes()); // wPlanes
        buf.extend_from_slice(&32u16.to_le_bytes()); // wBitCount
        buf.extend_from_slice(&(dib.len() as u32).to_le_bytes()); // dwBytesInRes
        buf.extend_from_slice(&offset.to_le_bytes()); // dwImageOffset
        offset += dib.len() as u32;
    }

    // Image DIB payloads
    for (_, dib) in images {
        buf.extend_from_slice(&dib);
    }

    buf
}

#[cfg(windows)]
fn rgba_to_ico_dib(rgba: &[u8], size: u32) -> Vec<u8> {
    let w = size as usize;
    let h = size as usize;
    let xor_size = w * h * 4;
    let and_row_bytes = ((w + 31) / 32) * 4;
    let and_size = and_row_bytes * h;
    let image_size = xor_size + and_size;

    let mut dib = Vec::with_capacity(40 + image_size);

    // BITMAPINFOHEADER (40 bytes)
    dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
    dib.extend_from_slice(&(size as i32).to_le_bytes()); // biWidth
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // biHeight (XOR + AND)
    dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression (BI_RGB)
    dib.extend_from_slice(&(image_size as u32).to_le_bytes()); // biSizeImage
    dib.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    dib.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    // XOR mask: bottom-up BGRA
    for y in (0..h).rev() {
        for x in 0..w {
            let idx = (y * w + x) * 4;
            let r = rgba[idx];
            let g = rgba[idx + 1];
            let b = rgba[idx + 2];
            let a = rgba[idx + 3];
            dib.push(b);
            dib.push(g);
            dib.push(r);
            dib.push(a);
        }
    }

    // AND mask: bottom-up 1bpp (1 = fully transparent, 0 = opaque/alpha-blended)
    for y in (0..h).rev() {
        let mut row = vec![0u8; and_row_bytes];
        for x in 0..w {
            let a = rgba[(y * w + x) * 4 + 3];
            if a == 0 {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        dib.extend_from_slice(&row);
    }

    dib
}
