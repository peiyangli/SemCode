use semcode::{
    IconCode, NumericOffsetOptions, Theme, decode_numeric_offset, encode_numeric_offset,
};
use std::path::{Path, PathBuf};

const DEFAULT_VARIANTS: usize = 4;
const DEFAULT_BASE_OFFSET: u8 = 7;
const DEFAULT_CANVAS_WIDTH: u32 = 720;
const DEFAULT_CANVAS_HEIGHT: u32 = 480;
const DEFAULT_START_OFFSET_X: i32 = 0;
const DEFAULT_START_OFFSET_Y: i32 = 0;
const DEFAULT_ROW_OFFSET_X: i32 = 0;
const DEFAULT_ROW_RANDOM_OFFSET_X: i32 = 0;
const DEFAULT_ICON_SCALE: f32 = 1.0;
const DEFAULT_ICON_RANDOM_SCALE_MIN: f32 = 1.0;
const DEFAULT_ICON_RANDOM_SCALE_MAX: f32 = 1.0;
const DEFAULT_ICON_SCALE_STROKE: bool = false;
const DEFAULT_ICON_SPACING_X: u32 = 18;
const DEFAULT_ICON_SPACING_Y: u32 = 18;
const BASE_ICON_SIZE: u32 = 64;

#[derive(Debug)]
struct CliOptions {
    icon_dir: PathBuf,
    digits: String,
    output_dir: PathBuf,
    variants: usize,
    base_offset: u8,
    width: u32,
    height: u32,
    start_offset_x: i32,
    start_offset_y: i32,
    row_offset_x: i32,
    row_random_offset_x: i32,
    icon_scale: f32,
    icon_random_scale: RandomScaleRange,
    icon_scale_stroke: bool,
    icon_spacing_x: u32,
    icon_spacing_y: u32,
    background: BackgroundConfig,
    icon_stroke_color: Option<String>,
}

#[derive(Debug, Clone)]
struct SvgIcon {
    body: String,
}

#[derive(Debug, Clone)]
enum BackgroundConfig {
    Transparent,
    White,
    Telegram,
    Solid(String),
    Gradient(Vec<String>),
    Image(String),
}

#[derive(Debug, Clone, Copy)]
struct RandomScaleRange {
    min: f32,
    max: f32,
}

fn main() {
    let options = match parse_args() {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}");
            print_usage();
            std::process::exit(2);
        }
    };

    if !options.digits.bytes().all(|byte| byte.is_ascii_digit()) || options.digits.is_empty() {
        eprintln!("error: 编码字符串必须是非空纯数字");
        std::process::exit(2);
    }
    if options.base_offset > 9 {
        eprintln!("error: --base-offset 必须在 0..9");
        std::process::exit(2);
    }

    let icons = match load_svg_icons(&options.icon_dir) {
        Ok(icons) => icons,
        Err(message) => {
            eprintln!("error: {message}");
            std::process::exit(1);
        }
    };

    std::fs::create_dir_all(&options.output_dir).expect("create output directory failed");
    write_manual(&options.output_dir).expect("write usage manual failed");

    let icon_sheet = render_icon_sheet(&icons, options.icon_stroke_color.as_deref());
    let icon_sheet_path = options.output_dir.join("numeric-offset-icons.svg");
    std::fs::write(&icon_sheet_path, icon_sheet).expect("write icon sheet failed");

    let codebook = render_numeric_codebook(&icons, options.icon_stroke_color.as_deref());
    let codebook_path = options.output_dir.join("numeric-offset-codebook.svg");
    std::fs::write(&codebook_path, codebook).expect("write codebook failed");

    for variant in 0..options.variants {
        let offset = (options.base_offset + (variant as u8 * 3)) % 10;
        let encoded = encode_numeric_offset(
            &options.digits,
            NumericOffsetOptions {
                theme: Theme::Fruit,
                offset,
                seed: 0x2026_0526 + variant as u64,
                with_check_digit: true,
            },
        )
        .expect("numeric encode failed");
        let decoded = decode_numeric_offset(&encoded, true).expect("numeric decode failed");

        let suffix = if variant == 0 {
            String::new()
        } else {
            format!("-v{}", variant + 1)
        };
        let output_path = options
            .output_dir
            .join(format!("numeric-offset-preview{suffix}.svg"));
        let debug_path = options
            .output_dir
            .join(format!("numeric-offset-preview{suffix}-debug.svg"));

        std::fs::write(
            &output_path,
            render_numeric_preview(
                &icons,
                &encoded,
                false,
                options.width,
                options.height,
                options.start_offset_x,
                options.start_offset_y,
                options.row_offset_x,
                options.row_random_offset_x,
                options.icon_scale,
                options.icon_random_scale,
                options.icon_scale_stroke,
                options.icon_spacing_x,
                options.icon_spacing_y,
                &options.background,
                options.icon_stroke_color.as_deref(),
                0x2026_0526 + variant as u64,
            ),
        )
        .expect("write preview failed");
        std::fs::write(
            &debug_path,
            render_numeric_preview(
                &icons,
                &encoded,
                true,
                options.width,
                options.height,
                options.start_offset_x,
                options.start_offset_y,
                options.row_offset_x,
                options.row_random_offset_x,
                options.icon_scale,
                options.icon_random_scale,
                options.icon_scale_stroke,
                options.icon_spacing_x,
                options.icon_spacing_y,
                &options.background,
                options.icon_stroke_color.as_deref(),
                0x2026_0526 + variant as u64,
            ),
        )
        .expect("write debug preview failed");

        println!(
            "variant {}: offset={}, svg={}, debug={}, decoded={}",
            variant + 1,
            offset,
            output_path.display(),
            debug_path.display(),
            decoded
        );
    }

    println!("mode: NumericOffset");
    println!("icon_dir: {}", options.icon_dir.display());
    println!("digits: {}", options.digits);
    println!("canvas: {}x{}", options.width, options.height);
    println!(
        "start_offset: x={}, y={}",
        options.start_offset_x, options.start_offset_y
    );
    println!(
        "row_offset: fixed_x={}, random_x={}",
        options.row_offset_x, options.row_random_offset_x
    );
    println!("icon_scale: {}", options.icon_scale);
    println!(
        "icon_random_scale: min={}, max={}",
        options.icon_random_scale.min, options.icon_random_scale.max
    );
    println!("icon_scale_stroke: {}", options.icon_scale_stroke);
    println!(
        "icon_spacing: x={}, y={}",
        options.icon_spacing_x, options.icon_spacing_y
    );
    if let Some(color) = &options.icon_stroke_color {
        println!("icon_stroke_color: {color}");
    }
    println!("background: {}", options.background.description());
    println!("output_dir: {}", options.output_dir.display());
    println!("codebook: {}", codebook_path.display());
    println!("icon_sheet: {}", icon_sheet_path.display());
    println!("manual: {}", options.output_dir.join("USAGE.md").display());
}

fn parse_args() -> Result<CliOptions, String> {
    let mut args = std::env::args().skip(1);
    let Some(icon_dir) = args.next() else {
        return Err("error: 缺少参数1 icon目录".to_string());
    };
    if icon_dir == "-h" || icon_dir == "--help" {
        print_usage();
        std::process::exit(0);
    }
    let Some(digits) = args.next() else {
        return Err("error: 缺少参数2 编码字符串".to_string());
    };
    let Some(output_dir) = args.next() else {
        return Err("error: 缺少参数3 结果输出目录".to_string());
    };

    let mut options = CliOptions {
        icon_dir: PathBuf::from(icon_dir),
        digits,
        output_dir: PathBuf::from(output_dir),
        variants: DEFAULT_VARIANTS,
        base_offset: DEFAULT_BASE_OFFSET,
        width: DEFAULT_CANVAS_WIDTH,
        height: DEFAULT_CANVAS_HEIGHT,
        start_offset_x: DEFAULT_START_OFFSET_X,
        start_offset_y: DEFAULT_START_OFFSET_Y,
        row_offset_x: DEFAULT_ROW_OFFSET_X,
        row_random_offset_x: DEFAULT_ROW_RANDOM_OFFSET_X,
        icon_scale: DEFAULT_ICON_SCALE,
        icon_random_scale: RandomScaleRange {
            min: DEFAULT_ICON_RANDOM_SCALE_MIN,
            max: DEFAULT_ICON_RANDOM_SCALE_MAX,
        },
        icon_scale_stroke: DEFAULT_ICON_SCALE_STROKE,
        icon_spacing_x: DEFAULT_ICON_SPACING_X,
        icon_spacing_y: DEFAULT_ICON_SPACING_Y,
        background: BackgroundConfig::Telegram,
        icon_stroke_color: None,
    };

    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--variants" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --variants 需要一个数字".to_string())?;
                options.variants = value
                    .parse()
                    .map_err(|_| "error: --variants 必须是数字".to_string())?;
            }
            "--base-offset" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --base-offset 需要 0..9".to_string())?;
                options.base_offset = value
                    .parse()
                    .map_err(|_| "error: --base-offset 必须是 0..9".to_string())?;
            }
            "--width" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --width 需要一个像素宽度".to_string())?;
                options.width = value
                    .parse()
                    .map_err(|_| "error: --width 必须是数字".to_string())?;
            }
            "--height" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --height 需要一个像素高度".to_string())?;
                options.height = value
                    .parse()
                    .map_err(|_| "error: --height 必须是数字".to_string())?;
            }
            "--start-offset-x" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --start-offset-x 需要一个像素偏移".to_string())?;
                options.start_offset_x = value
                    .parse()
                    .map_err(|_| "error: --start-offset-x 必须是整数".to_string())?;
            }
            "--start-offset-y" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --start-offset-y 需要一个像素偏移".to_string())?;
                options.start_offset_y = value
                    .parse()
                    .map_err(|_| "error: --start-offset-y 必须是整数".to_string())?;
            }
            "--row-offset-x" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --row-offset-x 需要一个像素偏移".to_string())?;
                options.row_offset_x = value
                    .parse()
                    .map_err(|_| "error: --row-offset-x 必须是整数".to_string())?;
            }
            "--row-random-offset-x" => {
                let value = args.next().ok_or_else(|| {
                    "error: --row-random-offset-x 需要一个非负像素范围".to_string()
                })?;
                options.row_random_offset_x = value
                    .parse()
                    .map_err(|_| "error: --row-random-offset-x 必须是非负整数".to_string())?;
                if options.row_random_offset_x < 0 {
                    return Err("error: --row-random-offset-x 必须是非负整数".to_string());
                }
            }
            "--icon-scale" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --icon-scale 需要一个正数缩放倍率".to_string())?;
                options.icon_scale = value
                    .parse()
                    .map_err(|_| "error: --icon-scale 必须是正数".to_string())?;
                if !options.icon_scale.is_finite() || options.icon_scale <= 0.0 {
                    return Err("error: --icon-scale 必须是正数".to_string());
                }
            }
            "--icon-random-scale" => {
                let value = args.next().ok_or_else(|| {
                    "error: --icon-random-scale 需要 0..1 之间的随机缩放系数".to_string()
                })?;
                let scale: f32 = value
                    .parse()
                    .map_err(|_| "error: --icon-random-scale 必须是 0..1 之间的小数".to_string())?;
                if !scale.is_finite() || scale < 0.0 || scale >= 1.0 {
                    return Err("error: --icon-random-scale 必须在 0..1 之间".to_string());
                }
                options.icon_random_scale = RandomScaleRange {
                    min: 1.0 - scale,
                    max: 1.0 + scale,
                };
            }
            "--icon-random-scale-min" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --icon-random-scale-min 需要一个正数".to_string())?;
                options.icon_random_scale.min =
                    parse_positive_scale(&value, "error: --icon-random-scale-min 必须是正数")?;
            }
            "--icon-random-scale-max" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --icon-random-scale-max 需要一个正数".to_string())?;
                options.icon_random_scale.max =
                    parse_positive_scale(&value, "error: --icon-random-scale-max 必须是正数")?;
            }
            "--icon-scale-stroke" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --icon-scale-stroke 需要 true 或 false".to_string())?;
                options.icon_scale_stroke = parse_bool(&value, "--icon-scale-stroke")?;
            }
            "--icon-spacing-x" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --icon-spacing-x 需要一个非负像素间距".to_string())?;
                options.icon_spacing_x = value
                    .parse()
                    .map_err(|_| "error: --icon-spacing-x 必须是非负整数".to_string())?;
            }
            "--icon-spacing-y" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --icon-spacing-y 需要一个非负像素间距".to_string())?;
                options.icon_spacing_y = value
                    .parse()
                    .map_err(|_| "error: --icon-spacing-y 必须是非负整数".to_string())?;
            }
            "--background" => {
                let value = args.next().ok_or_else(|| {
                    "error: --background 需要 transparent|white|telegram|solid|gradient|image"
                        .to_string()
                })?;
                options.background = if value == "image" {
                    match options.background {
                        BackgroundConfig::Image(ref path) if !path.is_empty() => {
                            options.background.clone()
                        }
                        _ => BackgroundConfig::Image(String::new()),
                    }
                } else {
                    parse_background_kind(&value)?
                };
            }
            "--background-color" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --background-color 需要一个颜色值".to_string())?;
                options.background = BackgroundConfig::Solid(value);
            }
            "--background-gradient" => {
                let value = args.next().ok_or_else(|| {
                    "error: --background-gradient 需要逗号分隔的颜色列表".to_string()
                })?;
                let colors = parse_gradient_colors(&value)?;
                options.background = BackgroundConfig::Gradient(colors);
            }
            "--background-image" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --background-image 需要一个图片路径".to_string())?;
                options.background = BackgroundConfig::Image(value);
            }
            "--icon-stroke-color" => {
                let value = args
                    .next()
                    .ok_or_else(|| "error: --icon-stroke-color 需要一个颜色值".to_string())?;
                options.icon_stroke_color = Some(value);
            }
            other => return Err(format!("error: 未知参数 {other}")),
        }
    }

    if matches!(&options.background, BackgroundConfig::Image(path) if path.is_empty()) {
        return Err("error: --background image 需要同时传 --background-image PATH".to_string());
    }
    if options.icon_random_scale.min > options.icon_random_scale.max {
        return Err("error: --icon-random-scale-min 不能大于 --icon-random-scale-max".to_string());
    }

    Ok(options)
}

fn parse_positive_scale(value: &str, error: &str) -> Result<f32, String> {
    let scale: f32 = value.parse().map_err(|_| error.to_string())?;
    if !scale.is_finite() || scale <= 0.0 {
        return Err(error.to_string());
    }
    Ok(scale)
}

fn parse_bool(value: &str, flag: &str) -> Result<bool, String> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(format!("error: {flag} 需要 true 或 false")),
    }
}

fn parse_background_kind(value: &str) -> Result<BackgroundConfig, String> {
    match value {
        "transparent" => Ok(BackgroundConfig::Transparent),
        "white" => Ok(BackgroundConfig::White),
        "telegram" => Ok(BackgroundConfig::Telegram),
        "solid" => Ok(BackgroundConfig::Solid("#ffffff".to_string())),
        "gradient" => Ok(BackgroundConfig::Gradient(vec![
            "#9bcf9d".to_string(),
            "#72aa87".to_string(),
        ])),
        "image" => Ok(BackgroundConfig::Image(String::new())),
        other => Err(format!(
            "error: 不支持的 --background {other}，可选 transparent|white|telegram|solid|gradient|image"
        )),
    }
}

fn parse_gradient_colors(value: &str) -> Result<Vec<String>, String> {
    let colors: Vec<String> = value
        .split(',')
        .map(str::trim)
        .filter(|color| !color.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    if colors.len() < 2 {
        return Err("error: --background-gradient 至少需要两个颜色".to_string());
    }
    Ok(colors)
}

fn print_usage() {
    eprintln!(
        r##"用法:
  cargo run --offline -- <icon目录> <纯数字编码字符串> <输出目录> [--variants N] [--base-offset 0..9] [--width W] [--height H] [--start-offset-x PX] [--start-offset-y PY] [--row-offset-x PX] [--row-random-offset-x PX] [--icon-scale SCALE] [--icon-random-scale SCALE] [--icon-random-scale-min SCALE] [--icon-random-scale-max SCALE] [--icon-scale-stroke true|false] [--icon-spacing-x PX] [--icon-spacing-y PX] [--icon-stroke-color COLOR] [--background MODE] [--background-color COLOR] [--background-gradient C1,C2[,C3]] [--background-image PATH]

示例:
  cargo run --offline -- assets/icons/fruit 20260526012345 out/manual-test --variants 6 --base-offset 7 --width 720 --height 480 --start-offset-x 20 --start-offset-y 35 --row-offset-x 28 --row-random-offset-x 10 --icon-scale 0.8 --icon-random-scale 0.15 --icon-spacing-x 24 --icon-spacing-y 12 --icon-stroke-color "#064e3b" --background gradient --background-gradient "#9bcf9d,#72aa87"

icon目录要求:
  必须包含 00.svg 到 15.svg。
  00-09: 数字图标
  10-11: START 图标，用旋转/镜像组合表示 offset 0-9
  15: END 图标
  12-14: 当前保留，可作为未来扩展或备用标记
"##
    );
}

fn load_svg_icons(icon_dir: &Path) -> Result<Vec<SvgIcon>, String> {
    let mut icons = Vec::with_capacity(16);
    for index in 0..16 {
        let path = icon_dir.join(format!("{index:02}.svg"));
        let svg = std::fs::read_to_string(&path)
            .map_err(|error| format!("读取 {} 失败: {error}", path.display()))?;
        let body =
            extract_svg_body(&svg).ok_or_else(|| format!("{} 不是可识别的 SVG", path.display()))?;
        icons.push(SvgIcon { body });
    }
    Ok(icons)
}

fn extract_svg_body(svg: &str) -> Option<String> {
    let start = svg.find('>')? + 1;
    let end = svg.rfind("</svg>")?;
    Some(svg[start..end].trim().to_string())
}

fn render_numeric_preview(
    icon_assets: &[SvgIcon],
    encoded: &[IconCode],
    debug: bool,
    width: u32,
    height: u32,
    start_offset_x: i32,
    start_offset_y: i32,
    row_offset_x: i32,
    row_random_offset_x: i32,
    icon_scale: f32,
    icon_random_scale: RandomScaleRange,
    icon_scale_stroke: bool,
    icon_spacing_x: u32,
    icon_spacing_y: u32,
    background: &BackgroundConfig,
    icon_stroke_color: Option<&str>,
    visual_seed: u64,
) -> String {
    let label_extra = if debug { 18 } else { 0 };
    let marker_extra = if debug { 22 } else { 0 };
    let icon_size = scaled_icon_size(icon_scale);
    let step_x = icon_size + icon_spacing_x;
    let step_y = icon_size + label_extra + icon_spacing_y;
    let origin_x = -start_offset_x.rem_euclid(step_x as i32);
    let origin_y = marker_extra as i32 - start_offset_y.rem_euclid(step_y as i32);
    let rows = tile_count(height, origin_y, step_y);
    let row_offsets = row_offsets(
        rows,
        step_x as i32,
        row_offset_x,
        row_random_offset_x,
        visual_seed,
    );
    let has_row_shift = row_offsets.iter().any(|offset| *offset != 0);
    let columns = tile_count(width, origin_x, step_x) + usize::from(has_row_shift);

    let mut svg = svg_header(width, height, background);
    if debug && !encoded.is_empty() {
        let first_end_index = encoded.len() - 1;
        let end_col = first_end_index % columns;
        let end_row = first_end_index / columns;
        let start_x = origin_x + icon_size as i32 / 2;
        let start_label_x = start_x.max(18);
        let end_row_offset = row_offsets.get(end_row).copied().unwrap_or(0);
        let end_x =
            origin_x + end_row_offset + end_col as i32 * step_x as i32 + icon_size as i32 / 2;
        let end_y = origin_y + end_row as i32 * step_y as i32 + icon_size as i32 + 15;
        svg.push_str(&format!(
            r##"<text x="{start_label_x}" y="18" text-anchor="middle" font-family="monospace" font-size="12" fill="#0f766e">START</text>
<path d="M{start_x} 22 L{start_x} {origin_y}" fill="none" stroke="#0f766e" stroke-width="2"/>
<text x="{end_x}" y="{end_y}" text-anchor="middle" font-family="monospace" font-size="12" fill="#b91c1c">END</text>
"##
        ));
    }

    let mut rng = VisualRng::new(visual_seed);
    let cell_count = rows * columns;
    for index in 0..cell_count {
        let sequence_index = index % encoded.len();
        let icon = encoded[sequence_index];
        let col = index % columns;
        let row = index / columns;
        let x = origin_x + row_offsets[row] + col as i32 * step_x as i32;
        let y = origin_y + row as i32 * step_y as i32;
        let visual = visual_transform(icon, sequence_index, icon_random_scale, &mut rng);
        push_external_icon(
            &mut svg,
            icon_assets,
            icon,
            visual,
            x as f32,
            y as f32,
            icon_size,
            icon_stroke_color,
            icon_scale_stroke,
        );
        if debug {
            let kind = if sequence_index == 0 {
                "START".to_string()
            } else if sequence_index == encoded.len() - 1 {
                "END".to_string()
            } else if sequence_index == encoded.len() - 2 {
                "CHECK".to_string()
            } else {
                "DIGIT".to_string()
            };
            svg.push_str(&format!(
                r##"<text x="{label_x}" y="{label_y}" text-anchor="middle" font-family="monospace" font-size="10" fill="#374151">#{sequence_index:03} {kind} T{} R{} M{}</text>
"##,
                icon.icon_type,
                visual.rotation_deg,
                u8::from(visual.mirror),
                label_x = x + icon_size as i32 / 2,
                label_y = y + icon_size as i32 + 13
            ));
        }
    }

    svg.push_str("</svg>\n");
    svg
}

fn render_icon_sheet(icon_assets: &[SvgIcon], icon_stroke_color: Option<&str>) -> String {
    let width = 372u32;
    let height = 408u32;
    let mut svg = svg_header(width, height, &BackgroundConfig::White);
    svg.push_str(
        r##"<text x="24" y="28" font-family="monospace" font-size="16" font-weight="700" fill="#111827">Icon Sheet</text>
"##,
    );
    for index in 0..16 {
        let col = index % 4;
        let row = index / 4;
        let x = 24 + col as u32 * 88;
        let y = 48 + row as u32 * 84;
        push_external_icon(
            &mut svg,
            icon_assets,
            IconCode {
                icon_type: index as u8,
                rotation: 0,
                mirror: false,
            },
            VisualTransform {
                rotation_deg: 0,
                mirror: false,
                scale: 1.0,
            },
            x as f32,
            y as f32,
            64,
            icon_stroke_color,
            false,
        );
        svg.push_str(&format!(
            r##"<text x="{label_x}" y="{label_y}" text-anchor="middle" font-family="monospace" font-size="11" fill="#374151">T{index:02}</text>
"##,
            label_x = x + 32,
            label_y = y + 76
        ));
    }
    svg.push_str("</svg>\n");
    svg
}

fn tile_count(limit: u32, origin: i32, step: u32) -> usize {
    let mut count = 0usize;
    let mut position = origin;
    let limit = limit as i32;
    while position < limit {
        count += 1;
        position += step as i32;
    }
    count.max(1)
}

fn scaled_icon_size(icon_scale: f32) -> u32 {
    ((BASE_ICON_SIZE as f32 * icon_scale).round() as u32).max(1)
}

fn row_offsets(
    rows: usize,
    step_x: i32,
    row_offset_x: i32,
    row_random_offset_x: i32,
    visual_seed: u64,
) -> Vec<i32> {
    let mut rng = VisualRng::new(visual_seed ^ 0x9e37_79b9_7f4a_7c15);
    (0..rows)
        .map(|row| {
            let fixed = row as i32 * row_offset_x;
            let random = if row_random_offset_x == 0 {
                0
            } else {
                rng.next_i32_inclusive(-row_random_offset_x, row_random_offset_x)
            };
            let phase = (fixed + random).rem_euclid(step_x);
            if phase == 0 { 0 } else { phase - step_x }
        })
        .collect()
}

fn render_numeric_codebook(icon_assets: &[SvgIcon], icon_stroke_color: Option<&str>) -> String {
    let margin = 42u32;
    let cell_w = 92u32;
    let cell_h = 88u32;
    let start_y = 96u32;
    let map_y = 250u32;
    let width = margin * 2 + 11 * cell_w;
    let height = map_y + 11 * cell_h + margin;
    let mut svg = svg_header(width, height, &BackgroundConfig::White);

    svg.push_str(&format!(
        r##"<text x="{margin}" y="30" font-family="monospace" font-size="20" font-weight="700" fill="#111827">Numeric Offset Codebook</text>
<text x="{margin}" y="56" font-family="monospace" font-size="13" fill="#374151">START encodes offset. Encoded icon = (digit + offset) % 10. Rotation/mirror on digit icons are visual noise only.</text>
<text x="{margin}" y="82" font-family="monospace" font-size="13" fill="#374151">Rows are original digits 0-9; columns are START offsets 0-9.</text>
<text x="{margin}" y="{start_label_y}" font-family="monospace" font-size="14" font-weight="700" fill="#111827">START / END</text>
"##,
        start_label_y = start_y - 12
    ));

    for offset in 0..10u8 {
        let icon = start_icon_for_offset(offset);
        let x = margin + (offset + 1) as u32 * cell_w + 17;
        svg.push_str(&format!(
            r##"<text x="{label_x}" y="{header_y}" text-anchor="middle" font-family="monospace" font-size="12" fill="#111827">offset {offset}</text>
"##,
            label_x = x + 24,
            header_y = start_y - 10
        ));
        push_external_icon(
            &mut svg,
            icon_assets,
            icon,
            VisualTransform {
                rotation_deg: u16::from(icon.rotation) * 90,
                mirror: icon.mirror,
                scale: 1.0,
            },
            x as f32,
            start_y as f32,
            48,
            icon_stroke_color,
            false,
        );
        svg.push_str(&format!(
            r##"<text x="{label_x}" y="{text_y}" text-anchor="middle" font-family="monospace" font-size="10" fill="#6b7280">S T{} R{} M{}</text>
"##,
            icon.icon_type,
            u16::from(icon.rotation) * 90,
            u8::from(icon.mirror),
            label_x = x + 24,
            text_y = start_y + 62
        ));
    }

    push_external_icon(
        &mut svg,
        icon_assets,
        IconCode {
            icon_type: 15,
            rotation: 0,
            mirror: false,
        },
        VisualTransform {
            rotation_deg: 0,
            mirror: false,
            scale: 1.0,
        },
        (margin + 17) as f32,
        start_y as f32,
        48,
        icon_stroke_color,
        false,
    );
    svg.push_str(&format!(
        r##"<text x="{x}" y="{y}" text-anchor="middle" font-family="monospace" font-size="11" fill="#111827">END T15</text>
<text x="{margin}" y="{map_title_y}" font-family="monospace" font-size="14" font-weight="700" fill="#111827">Digit Mapping Matrix</text>
"##,
        x = margin + 41,
        y = start_y + 62,
        map_title_y = map_y - 34
    ));

    for offset in 0..10u8 {
        let x = margin + (offset + 1) as u32 * cell_w + cell_w / 2;
        svg.push_str(&format!(
            r##"<text x="{x}" y="{y}" text-anchor="middle" font-family="monospace" font-size="12" fill="#111827">offset {offset}</text>
"##,
            y = map_y - 10
        ));
    }

    for digit in 0..10u8 {
        let y = map_y + digit as u32 * cell_h;
        svg.push_str(&format!(
            r##"<text x="{x}" y="{label_y}" text-anchor="middle" font-family="monospace" font-size="12" fill="#111827">digit {digit}</text>
"##,
            x = margin + cell_w / 2,
            label_y = y + 38
        ));
        for offset in 0..10u8 {
            let encoded = (digit + offset) % 10;
            let x = margin + (offset + 1) as u32 * cell_w + 17;
            svg.push_str(&format!(
                r##"<rect x="{rect_x}" y="{rect_y}" width="78" height="78" fill="#ffffff" stroke="#e5e7eb"/>
"##,
                rect_x = x - 7,
                rect_y = y - 5
            ));
            push_external_icon(
                &mut svg,
                icon_assets,
                IconCode {
                    icon_type: encoded,
                    rotation: 0,
                    mirror: false,
                },
                VisualTransform {
                    rotation_deg: 0,
                    mirror: false,
                    scale: 1.0,
                },
                x as f32,
                y as f32,
                46,
                icon_stroke_color,
                false,
            );
            svg.push_str(&format!(
                r##"<text x="{text_x}" y="{text_y}" text-anchor="middle" font-family="monospace" font-size="10" fill="#374151">T{encoded} = ({digit}+{offset})%10</text>
"##,
                text_x = x + 23,
                text_y = y + 62
            ));
        }
    }

    svg.push_str("</svg>\n");
    svg
}

fn push_external_icon(
    svg: &mut String,
    icon_assets: &[SvgIcon],
    icon: IconCode,
    visual: VisualTransform,
    x: f32,
    y: f32,
    size: u32,
    icon_stroke_color: Option<&str>,
    icon_scale_stroke: bool,
) {
    let rotation = visual.rotation_deg;
    let mirror_scale = if visual.mirror { -1 } else { 1 };
    let scaled_size = size as f32 * visual.scale;
    let scaled_x = x + (size as f32 - scaled_size) / 2.0;
    let scaled_y = y + (size as f32 - scaled_size) / 2.0;
    let body = icon_body(
        &icon_assets[icon.icon_type as usize].body,
        icon_stroke_color,
        icon_scale_stroke,
    );
    let non_scaling_stroke_style = if icon_scale_stroke {
        ""
    } else {
        "  <style>.semcode-icon * { vector-effect: non-scaling-stroke; }</style>\n"
    };
    svg.push_str(&format!(
        r#"<svg x="{scaled_x:.3}" y="{scaled_y:.3}" width="{scaled_size:.3}" height="{scaled_size:.3}" viewBox="0 0 64 64" overflow="visible">
{non_scaling_stroke_style}  <g class="semcode-icon" transform="translate(32 32) rotate({rotation}) scale({mirror_scale} 1) translate(-32 -32)">
    {body}
  </g>
</svg>
"#
    ));
}

fn icon_body(body: &str, icon_stroke_color: Option<&str>, icon_scale_stroke: bool) -> String {
    let recolored = recolor_icon_body(body, icon_stroke_color);
    if icon_scale_stroke {
        recolored
    } else {
        add_non_scaling_stroke(&recolored)
    }
}

fn recolor_icon_body(body: &str, icon_stroke_color: Option<&str>) -> String {
    if let Some(color) = icon_stroke_color {
        let color = escape_attr(color);
        let with_double_quotes = replace_quoted_attr(body, "stroke=\"", '"', &color);
        let with_single_quotes = replace_quoted_attr(&with_double_quotes, "stroke='", '\'', &color);
        let with_double_fill = replace_quoted_attr_if(
            &with_single_quotes,
            "fill=\"",
            '"',
            &color,
            should_recolor_fill,
        );
        replace_quoted_attr_if(
            &with_double_fill,
            "fill='",
            '\'',
            &color,
            should_recolor_fill,
        )
    } else {
        body.to_string()
    }
}

fn add_non_scaling_stroke(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('<') {
        output.push_str(&rest[..start]);
        let after_start = &rest[start..];
        let Some(end) = after_start.find('>') else {
            output.push_str(after_start);
            return output;
        };
        let tag = &after_start[..=end];
        if should_add_vector_effect(tag) {
            let insert_at = tag.len() - 1 - usize::from(tag.ends_with("/>"));
            output.push_str(&tag[..insert_at]);
            output.push_str(r#" vector-effect="non-scaling-stroke""#);
            output.push_str(&tag[insert_at..]);
        } else {
            output.push_str(tag);
        }
        rest = &after_start[end + 1..];
    }
    output.push_str(rest);
    output
}

fn should_add_vector_effect(tag: &str) -> bool {
    !tag.starts_with("</")
        && !tag.starts_with("<!--")
        && !tag.contains("vector-effect=")
        && (tag.contains("stroke=\"") || tag.contains("stroke='"))
}

fn replace_quoted_attr(input: &str, prefix: &str, quote: char, value: &str) -> String {
    replace_quoted_attr_if(input, prefix, quote, value, |_| true)
}

fn replace_quoted_attr_if(
    input: &str,
    prefix: &str,
    quote: char,
    value: &str,
    should_replace: impl Fn(&str) -> bool,
) -> String {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find(prefix) {
        let value_start = start + prefix.len();
        output.push_str(&rest[..value_start]);
        let after_value = &rest[value_start..];
        if let Some(end) = after_value.find(quote) {
            let current_value = &after_value[..end];
            if should_replace(current_value) {
                output.push_str(value);
            } else {
                output.push_str(current_value);
            }
            rest = &after_value[end..];
        } else {
            rest = "";
            break;
        }
    }
    output.push_str(rest);
    output
}

fn should_recolor_fill(value: &str) -> bool {
    let normalized = value.trim().to_ascii_lowercase();
    !matches!(normalized.as_str(), "none" | "white" | "#fff" | "#ffffff")
        && !normalized.starts_with("url(")
}

#[derive(Debug, Clone, Copy)]
struct VisualTransform {
    rotation_deg: u16,
    mirror: bool,
    scale: f32,
}

fn visual_transform(
    icon: IconCode,
    sequence_index: usize,
    icon_random_scale: RandomScaleRange,
    rng: &mut VisualRng,
) -> VisualTransform {
    let scale = random_visual_scale(icon_random_scale, rng);
    if sequence_index == 0 {
        VisualTransform {
            rotation_deg: u16::from(icon.rotation) * 90,
            mirror: icon.mirror,
            scale,
        }
    } else {
        VisualTransform {
            rotation_deg: u16::from(rng.next_u8() % 24) * 15,
            mirror: rng.next_bool(),
            scale,
        }
    }
}

fn random_visual_scale(icon_random_scale: RandomScaleRange, rng: &mut VisualRng) -> f32 {
    if (icon_random_scale.max - icon_random_scale.min).abs() < f32::EPSILON {
        return icon_random_scale.min;
    }
    icon_random_scale.min + rng.next_f32() * (icon_random_scale.max - icon_random_scale.min)
}

#[derive(Debug, Clone, Copy)]
struct VisualRng {
    state: u64,
}

impl VisualRng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0xa076_1d64_78bd_642f,
        }
    }

    fn next_u8(&mut self) -> u8 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.state >> 56) as u8
    }

    fn next_i32_inclusive(&mut self, min: i32, max: i32) -> i32 {
        debug_assert!(min <= max);
        let span = (max - min + 1) as u32;
        min + (self.next_u32() % span) as i32
    }

    fn next_u32(&mut self) -> u32 {
        u32::from(self.next_u8()) << 24
            | u32::from(self.next_u8()) << 16
            | u32::from(self.next_u8()) << 8
            | u32::from(self.next_u8())
    }

    fn next_f32(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }

    fn next_bool(&mut self) -> bool {
        (self.next_u8() & 1) == 1
    }
}

fn start_icon_for_offset(offset: u8) -> IconCode {
    IconCode {
        icon_type: 10 + offset / 8,
        rotation: (offset % 8) / 2,
        mirror: offset % 2 == 1,
    }
}

fn svg_header(width: u32, height: u32, background: &BackgroundConfig) -> String {
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img">
<title>Numeric Offset Preview</title>
"#
    );
    svg.push_str(&render_background(background, width, height));
    svg
}

impl BackgroundConfig {
    fn description(&self) -> String {
        match self {
            BackgroundConfig::Transparent => "transparent".to_string(),
            BackgroundConfig::White => "white".to_string(),
            BackgroundConfig::Telegram => "telegram".to_string(),
            BackgroundConfig::Solid(color) => format!("solid({color})"),
            BackgroundConfig::Gradient(colors) => format!("gradient({})", colors.join(",")),
            BackgroundConfig::Image(path) => format!("image({path})"),
        }
    }
}

fn render_background(background: &BackgroundConfig, width: u32, height: u32) -> String {
    match background {
        BackgroundConfig::Transparent => String::new(),
        BackgroundConfig::White => r#"<rect width="100%" height="100%" fill="white"/>
"#
        .to_string(),
        BackgroundConfig::Telegram => format!(
            r##"<defs>
  <linearGradient id="semcode-bg" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0%" stop-color="#9bcf9d"/>
    <stop offset="46%" stop-color="#89bd95"/>
    <stop offset="100%" stop-color="#72aa87"/>
  </linearGradient>
  <pattern id="semcode-doodle" width="220" height="180" patternUnits="userSpaceOnUse">
    <rect width="220" height="180" fill="none"/>
    <path d="M12 50 C18 34 25 20 39 10 C38 25 48 28 52 40 C45 38 38 42 34 54 M21 42 C29 39 35 34 39 27" transform="translate(16 12) rotate(12 24 24) scale(0.72)" fill="none" stroke="#2f7f62" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round" opacity="0.16"/>
    <path d="M13 45 C20 18 36 10 52 15 C46 32 35 47 15 51 M24 40 C29 34 36 30 45 27 M21 31 L31 34 M31 22 L38 29" transform="translate(90 92) rotate(-18 24 24) scale(0.72)" fill="none" stroke="#2f7f62" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round" opacity="0.16"/>
  </pattern>
</defs>
<rect width="100%" height="100%" fill="url(#semcode-bg)"/>
<rect width="{width}" height="{height}" fill="url(#semcode-doodle)"/>
"##
        ),
        BackgroundConfig::Solid(color) => format!(
            r##"<rect width="100%" height="100%" fill="{}"/>
"##,
            escape_attr(color)
        ),
        BackgroundConfig::Gradient(colors) => {
            let last = colors.len().saturating_sub(1).max(1);
            let mut svg = String::from(
                r##"<defs>
  <linearGradient id="semcode-bg" x1="0" y1="0" x2="1" y2="1">
"##,
            );
            for (index, color) in colors.iter().enumerate() {
                let offset = index * 100 / last;
                svg.push_str(&format!(
                    r##"    <stop offset="{offset}%" stop-color="{}"/>
"##,
                    escape_attr(color)
                ));
            }
            svg.push_str(
                r##"  </linearGradient>
</defs>
<rect width="100%" height="100%" fill="url(#semcode-bg)"/>
"##,
            );
            svg
        }
        BackgroundConfig::Image(path) => format!(
            r##"<image href="{}" x="0" y="0" width="{width}" height="{height}" preserveAspectRatio="xMidYMid slice"/>
"##,
            escape_attr(path)
        ),
    }
}

fn escape_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn write_manual(output_dir: &Path) -> std::io::Result<()> {
    std::fs::write(
        output_dir.join("USAGE.md"),
        r##"# Numeric Offset CLI 手工测试说明

## 命令

```powershell
cargo run --offline -- <icon目录> <纯数字编码字符串> <输出目录> [--variants N] [--base-offset 0..9] [--width W] [--height H] [--start-offset-x PX] [--start-offset-y PY] [--row-offset-x PX] [--row-random-offset-x PX] [--icon-scale SCALE] [--icon-random-scale SCALE] [--icon-random-scale-min SCALE] [--icon-random-scale-max SCALE] [--icon-scale-stroke true|false] [--icon-spacing-x PX] [--icon-spacing-y PX] [--icon-stroke-color COLOR] [--background MODE] [--background-color COLOR] [--background-gradient C1,C2[,C3]] [--background-image PATH]
```

示例：

```powershell
cargo run --offline -- assets/icons/fruit 20260526012345 out/manual-test --variants 6 --base-offset 7 --width 720 --height 480 --start-offset-x 20 --start-offset-y 35 --row-offset-x 28 --row-random-offset-x 10 --icon-scale 0.8 --icon-random-scale-min 0.82 --icon-random-scale-max 1.12 --icon-scale-stroke false --icon-spacing-x 24 --icon-spacing-y 12 --icon-stroke-color "#064e3b" --background gradient --background-gradient "#9bcf9d,#72aa87"
```

## icon目录规范

目录必须包含 `00.svg` 到 `15.svg`：

- `00.svg` 到 `09.svg`：数字图标，分别代表编码后的图标类型 T0 到 T9。
- `10.svg` 和 `11.svg`：START 图标。START 的图标类型、旋转、镜像共同表示 offset 0-9。
- `15.svg`：END 图标。
- `12.svg` 到 `14.svg`：当前保留，可作为未来扩展或备用标记。

SVG 建议使用：

```xml
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">
  <path d="..." fill="none" stroke="black" stroke-opacity="0.8"
        stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
```

## 输出文件

- `numeric-offset-preview.svg`：候选效果图。
- `numeric-offset-preview-vN.svg`：更多随机候选。
- `numeric-offset-preview-debug.svg`：带 START/END/序号标注的调试图。
- `numeric-offset-icons.svg`：16 个图标样张。
- `numeric-offset-codebook.svg`：数字 offset 码本。

`--width` 和 `--height` 控制候选效果图的画布尺寸。程序会按行列顺序循环填充编码序列，直到铺满整张画布。

`--start-offset-x` 和 `--start-offset-y` 控制铺图起始相位。程序会从画布外侧开始绘制边缘图标，即使图标超出画布也会绘制，让 SVG 画布自然裁切，避免右侧或底部留白。

`--row-offset-x` 控制每一行相对上一行累积错开的固定横向偏移。比如 `--row-offset-x 28` 会让第 2 行错开 28px，第 3 行错开 56px，并按图标间距循环。

`--row-random-offset-x` 控制每一行额外随机横向偏移范围。比如 `--row-random-offset-x 10` 会给每行添加 `-10px` 到 `10px` 的随机错位。随机由候选 variant 的 seed 决定，同一命令可复现。

`--icon-scale` 控制平铺预览里的图标缩放，默认 `1.0` 即 `64x64`。比如 `--icon-scale 0.75` 会渲染为约 `48x48`，`--icon-scale 1.25` 会渲染为约 `80x80`。

`--icon-random-scale-min` / `--icon-random-scale-max` 控制每个图标围绕自身中心的随机缩放范围，默认都是 `1.0`。比如 `--icon-random-scale-min 0.82 --icon-random-scale-max 1.12` 表示每个图标会在 `0.82x` 到 `1.12x` 之间随机缩放。

`--icon-random-scale` 是兼容旧写法的快捷参数。比如 `--icon-random-scale 0.15` 等价于 `--icon-random-scale-min 0.85 --icon-random-scale-max 1.15`。

随机缩放通过调整图标外层 SVG 视口尺寸实现，旋转、镜像和缩放都围绕图标中心进行；输出会为图标内容添加 `vector-effect: non-scaling-stroke`，避免缩放额外改变线条粗细。

`--icon-scale-stroke` 控制 stroke 线条是否跟随图标缩放，默认 `false`。设置为 `true` 时，线条会随图标一起变粗/变细。注意：如果图标用 `fill` 填充形状模拟线条，而不是 SVG `stroke`，程序无法单独固定线条粗细，需要把图标改成真实 stroke 路径。

`--icon-spacing-x` / `--icon-spacing-y` 分别控制平铺预览中图标的横向/纵向间距，默认都是 `18px`。可以设为 `0` 做紧密排列。

`--icon-stroke-color` 控制嵌入图标 SVG 的线条颜色，例如 `--icon-stroke-color "#064e3b"`。对于 `fill="black"` / `fill="#1C1F21"` 这类实心图标，也会同步替换可见填充色；`fill="none"`、`fill="white"` 和 `url(...)` 会保留，避免影响 mask/clip。程序只修改输出 SVG，不会修改原始图标文件。

`--background` 控制候选效果图背景，默认 `telegram`。可选 `transparent`、`white`、`telegram`、`solid`、`gradient`、`image`。

`--background-color` 设置纯色背景，例如 `--background-color "#f8fafc"`。

`--background-gradient` 设置渐变背景，使用逗号分隔颜色，例如 `--background-gradient "#9bcf9d,#72aa87"`。

`--background-image` 设置图片背景路径，例如 `--background-image assets/backgrounds/demo.jpg`。SVG 会引用该路径，并用 `preserveAspectRatio="xMidYMid slice"` 铺满画布。

## 编码规则

1. 第一枚 START 图标编码 offset。
2. 原始数字 `x` 编码为图标类型 `(x + offset) % 10`。
3. 倒数第二枚为校验数字。
4. 最后一枚为 END 图标。
5. 数字图标的旋转/镜像只用于随机视觉效果，不参与数字值解码。
6. START 图标仍使用 90 度旋转和镜像表示 offset；其他图标使用 15 度粒度随机旋转。
"##,
    )
}
