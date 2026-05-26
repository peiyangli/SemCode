# SemCode 数字水印图标设计规范

本文档用于设计师交付 `NumericOffset` 数字水印模式的 SVG 图标资源。

## 交付内容

请交付一个目录，目录内必须包含 16 个 SVG 文件：

```text
00.svg
01.svg
02.svg
03.svg
04.svg
05.svg
06.svg
07.svg
08.svg
09.svg
10.svg
11.svg
12.svg
13.svg
14.svg
15.svg
```

文件含义：

```text
00-09: 数字图标，分别对应编码图标类型 T0-T9
10-11: START 起始图标，用旋转和镜像组合表示 offset 0-9
12-14: 保留图标，暂不参与编码，可设计为备用标记
15: END 结束图标
```

## SVG 格式

每个文件使用独立 SVG，画布固定为 `64 x 64`：

```xml
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">
  <path d="..." fill="none" stroke="black" stroke-opacity="0.8"
        stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
```

要求：

```text
画布: viewBox="0 0 64 64"
颜色: 单色黑线
透明度: stroke-opacity="0.8"
线宽: stroke-width="2"
填充: fill="none"
线帽: stroke-linecap="round"
转角: stroke-linejoin="round"
禁止: 渐变、滤镜、多色、外部图片、文字元素
```

## 视觉要求

图标要适合旋转和镜像随机化，因此请注意：

```text
1. 00-09 必须彼此轮廓差异明显。
2. 任一数字图标旋转 90/180/270 度后，不应看起来像另一个数字图标。
3. 任一数字图标水平镜像后，不应看起来像另一个数字图标。
4. START 图标 10、11 必须和数字图标 00-09 明显不同。
5. END 图标 15 必须和 START、数字图标明显不同。
6. 12-14 也建议保持独特，可作为后续扩展。
```

建议图形距离画布边缘保留 `4-6px` 空间。当前渲染允许线条越界显示，但留白能让不同平台缩放时更稳定。

## 编码模式说明

数字水印模式只编码纯数字字符串。

```text
第一枚图标: START，表示本次 offset
中间图标: 数字 x 编码为 (x + offset) % 10
倒数第二枚: 校验数字
最后一枚: END
```

数字图标的旋转和镜像不参与数字值解码，只用于随机化背景效果。当前预览会使用 15 度粒度随机旋转数字、校验和 END 图标；START 图标仍用 90 度旋转和镜像组合表示 offset。设计师应保证图标在任意旋转/镜像下仍然容易区分。

## 验收方式

交付图标目录后，运行：

```powershell
cargo run --offline -- assets\icons\fruit 20260526012345 out\manual-test --variants 5 --base-offset 7 --width 720 --height 480 --start-offset-x 20 --start-offset-y 35
```

把 `assets\icons\fruit` 替换为实际交付目录。

重点检查输出：

```text
numeric-offset-icons.svg      16 个基础图标样张
numeric-offset-codebook.svg   数字 offset 对应表
numeric-offset-preview*.svg   随机候选背景效果
*-debug.svg                   带 START/END/序号的调试图
```

验收标准：

```text
1. icon sheet 中 16 个图标风格统一。
2. codebook 中 10x10 映射表每格都能看清。
3. preview 随机旋转/镜像后仍有装饰性。
4. debug 图能明确找到 START 和 END。
5. 00-09 在缩小到 32px 左右时仍可区分。
6. 指定宽高后，preview 应能按编码序列依次循环铺满画布。
7. `--start-offset-x` / `--start-offset-y` 调整后，边缘图标允许被画布裁切，不应出现明显空白边。
```

## 命名建议

如果设计多套主题，建议目录命名：

```text
assets/icons/fruit/
assets/icons/plant-line/
assets/icons/city-line/
assets/icons/custom-v1/
```

每套目录仍然保持 `00.svg` 到 `15.svg` 的固定文件名。
