use anyhow::bail;
use std::path::PathBuf;

use image::ImageFormat;

mod convert;

pub use convert::process_convert;

/// 将字符串（不区分大小写）转换为 ImageFormat
pub fn parse_image_format(s: &PathBuf) -> anyhow::Result<ImageFormat> {
    let extension = s
        .extension()
        .and_then(|ext| ext.to_str()) // 把 OsStr -> &str
        .map(|s| s.to_lowercase()) ;// 转成小写字符串
    let ext = extension.ok_or_else(|| anyhow::anyhow!("请指定正确的文件格式"))?;

    match ext.as_str() {
        "png" => Ok(ImageFormat::Png),
        "jpg" | "jpeg" => Ok(ImageFormat::Jpeg),
        "gif" => Ok(ImageFormat::Gif),
        "bmp" => Ok(ImageFormat::Bmp),
        "ico" => Ok(ImageFormat::Ico),
        "tiff" | "tif" => Ok(ImageFormat::Tiff),
        "webp" => Ok(ImageFormat::WebP),
        "pnm" => Ok(ImageFormat::Pnm),
        "tga" => Ok(ImageFormat::Tga),
        "dds" => Ok(ImageFormat::Dds),
        "hdr" => Ok(ImageFormat::Hdr),
        "qoi" => Ok(ImageFormat::Qoi),
        other => bail!("不支持的图像格式: {}", other),
    }
}
