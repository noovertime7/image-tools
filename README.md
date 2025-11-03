# image-tools

一个用 Rust 编写的简单命令行工具，用于图片格式转换。通过输入/输出文件扩展名自动识别与推断格式，使用稳定可靠的 `image` 库进行解码/编码，并打印包含耗时的日志，便于定位性能瓶颈。

## 功能特点

- **格式转换**：支持 PNG、JPEG、GIF、BMP、ICO、TIFF、WEBP、PNM、TGA、DDS、HDR、QOI
- **自动推断格式**：根据输入/输出文件扩展名识别与推断 `ImageFormat`
- **耗时日志**：读取与写入阶段分别统计耗时
- **简洁 CLI**：单一子命令 `convert`，参数直观

## 环境要求

- Rust 1.70+（建议最新版 stable）
- Windows、Linux 或 macOS

## 安装与编译

### 1) 克隆仓库

```bash
git clone <your-repo-url>
cd image-tools
```

### 2) 构建

```bash
cargo build --release
```

- Windows 可执行文件：`target/release/image-tools.exe`
- Linux/macOS 可执行文件：`target/release/image-tools`

> 开发调试可使用 `cargo build` 或 `cargo run -- <args>`。

## 使用方法

### 基本命令

```bash
image-tools convert -i <输入文件路径> -o <输出文件路径>
```

> `convert` 子命令要求必须提供 `-i/--input` 与 `-o/--output`。工具会根据输出文件扩展名决定目标格式。

### 全局参数

- `-i, --input <PATH>`：输入文件路径（必填）
- `-o, --output <PATH>`：输出文件路径（必填）

### 查看帮助

```bash
image-tools --help
image-tools convert --help
```

## 示例

### Windows PowerShell（Debug 构建示例）

```powershell
.\target\debug\image-tools.exe convert -i .\th.jpg -o .\test1.webp
```

### Linux/macOS（Release 构建示例）

```bash
./target/release/image-tools convert -i ./th.jpg -o ./test1.webp
```

### 日志输出示例

```
INFO  image_tools::cli::convert: 开始转化 .\th.jpg 为 test1.webp
INFO  image_tools::process::convert: 读取 .\th.jpg 成功，耗时 3.81s
INFO  image_tools::process::convert: 转换 test1.webp 成功，耗时 6.24s
```

## 支持的格式

- 输入识别：依据输入文件扩展名自动识别（使用 `image::ImageReader::with_guessed_format` 再校验）
- 输出格式：依据输出文件扩展名解析并写入

支持以下扩展名（大小写不敏感）：

- `png`
- `jpg` / `jpeg`
- `gif`
- `bmp`
- `ico`
- `tiff` / `tif`
- `webp`
- `pnm`
- `tga`
- `dds`
- `hdr`
- `qoi`

> 当扩展名不受支持或缺失时，会返回错误：`不支持的图像格式` 或 `请指定正确的文件格式`。

## 设计与实现要点

- 通过输出文件扩展名解析 `ImageFormat`：`src/process/mod.rs::parse_image_format`
- 使用 `image::DynamicImage` 进行解码与编码：`src/process/convert.rs`
- 使用 `tracing-subscriber` 初始化日志：`src/main.rs`
- CLI 基于 `clap` 衍生宏实现：`src/cli`

## 常见问题（FAQ）

- 问：能否从 stdin 读取或写到 stdout？
  - 当前 `convert` 子命令要求显式提供 `-i` 与 `-o`，否则会报错提示路径必填。
- 问：遇到 `转换失败: ...` 怎么办？
  - 多为目标格式编码器不支持当前像素格式或文件不可写。请更换输出扩展名、检查文件路径与权限，或先用其它工具将图片转换为常见颜色空间/像素格式再尝试。

## 开发脚本与调试

```bash
# 运行（传递参数）
cargo run -- convert -i ./th.jpg -o ./test1.webp

# 发布构建
cargo build --release
```

## 许可证

本项目使用 MIT 许可证，详见 `LICENSE`（如有）。
