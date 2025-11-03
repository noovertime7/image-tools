use crate::process::parse_image_format;
use image::{DynamicImage, ImageFormat, ImageReader};
use log::info;
use std::time::Instant;
use std::path::PathBuf;

pub fn process_convert(src: PathBuf, dist: PathBuf) -> anyhow::Result<()> {
    let _ = parse_image_format(&src)?;
    let format = parse_image_format(&dist)?;

    convert_image_file(&src, &dist, format)
}

fn convert_image_file(
    input_path: &PathBuf,
    output_path: &PathBuf,
    format: ImageFormat,
) -> anyhow::Result<()> {
    // 记录开始时间
    let start = Instant::now();
    // 从文件加载图像并自动识别格式
    let reader = ImageReader::open(input_path)?.with_guessed_format()?;
    let img: DynamicImage = reader.decode()?;
    info!(
        "读取 {} 成功，耗时 {:.5?}",
        input_path.display(),
        start.elapsed()
    );

    // 直接写入文件
    img.save_with_format(output_path, format)
        .map_err(|e| anyhow::anyhow!("转换失败:{}", e))?;

    // 计算耗时
    let duration = start.elapsed();
    info!(
        "转换 {} 成功，耗时 {:.5?}",
        output_path.display(),
        duration
    );

    Ok(())
}
