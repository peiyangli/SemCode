# Numeric Offset CLI 手工测试说明

## 命令

```powershell
cargo run --offline -- <icon目录> <纯数字编码字符串> <输出目录> [--variants N] [--base-offset 0..9] [--width W] [--height H] [--start-offset-x PX] [--start-offset-y PY] [--row-offset-x PX] [--row-random-offset-x PX] [--icon-scale SCALE] [--icon-random-scale SCALE] [--icon-random-scale-min SCALE] [--icon-random-scale-max SCALE] [--icon-scale-stroke true|false] [--icon-spacing-x PX] [--icon-spacing-y PX] [--icon-stroke-color COLOR] [--background MODE] [--background-color COLOR] [--background-gradient C1,C2[,C3]] [--background-image PATH]
```

示例：

```powershell
cargo run --offline -- assets/icons/fruit 20260526012345 out/manual-test --variants 6 --base-offset 7 --width 720 --height 480 --start-offset-x 20 --start-offset-y 35 --row-offset-x 28 --row-random-offset-x 10 --icon-scale 0.8 --icon-random-scale-min 0.82 --icon-random-scale-max 1.12 --icon-scale-stroke false --icon-spacing-x 24 --icon-spacing-y 12 --icon-stroke-color "#064e3b" --background gradient --background-gradient "#9bcf9d,#72aa87"
```

```
cargo run --offline -- assets\icons\fruit 666666 out\manual-test-size --variants 3 --base-offset 7 --width 720 --height 480 --start-offset-x 20 --start-offset-y 35 --row-offset-x 28 --row-random-offset-x 10 --icon-scale 0.8 --icon-spacing-x 24 --icon-spacing-y 12 --icon-stroke-color "#0070faad" --background-gradient "#96B9F1,#A7D3EE"
```


```
cargo run --offline -- assets/icons/fruit 20260526012345 out/a --variants 1 --base-offset 7 --width 1080 --height 2340 --start-offset-x 20 --start-offset-y 35 --row-offset-x 28 --row-random-offset-x 10 --icon-scale 1 --icon-spacing-x 18 --icon-spacing-y 12 --icon-stroke-color #0070faad --background-gradient "#96B9F1, #A7D3EE"
```


```
cargo run --offline -- assets/icons/space 20260526012345 out/a --variants 1 --base-offset 7 --width 1080 --height 2340 --start-offset-x 20 --start-offset-y 35 --row-offset-x 28 --row-random-offset-x 20 --icon-scale 1 --icon-random-scale 0.15 --icon-spacing-x 18 --icon-spacing-y 12 --icon-stroke-color #0070faad --background-gradient "#96B9F1, #A7D3EE"
```


cargo run --offline -- assets/icons/space1x 20260526012345 out/a --variants 1 --base-offset 7 --width 1080 --height 2340 --start-offset-x 20 --start-offset-y 35 --row-offset-x 28 --row-random-offset-x 48 --icon-scale 1.25 --icon-random-scale-min 0.8 --icon-random-scale-max 1.5 --icon-spacing-x 18 --icon-spacing-y 12 --icon-scale-stroke true --icon-stroke-color #0070faad --background-gradient "#96B9F1, #A7D3EE"



`--width` / `--height` 控制候选 SVG 画布尺寸。

`--start-offset-x` / `--start-offset-y` 控制铺图起始相位。程序会从画布外侧开始绘制边缘图标，即使图标超出画布也会绘制，让 SVG 画布自然裁切，避免边缘留白。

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

## 编码规则

1. 第一枚 START 图标编码 offset。
2. 原始数字 `x` 编码为图标类型 `(x + offset) % 10`。
3. 倒数第二枚为校验数字。
4. 最后一枚为 END 图标。
5. 数字图标的旋转/镜像只用于随机视觉效果，不参与数字值解码。
6. START 图标仍使用 90 度旋转和镜像表示 offset；其他图标使用 15 度粒度随机旋转。
