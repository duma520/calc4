#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""生成 calc4 的图标。

产出三个文件（都在 assets/ 下）：
  icon.rgba  —— 64×64 RGBA 原始像素，给 egui 当窗口/任务栏图标（include_bytes 进二进制）
  icon.ico   —— 多尺寸 ICO，给 Windows 资源用（exe 文件图标、快捷方式）
  icon.png   —— 256×256 预览图，方便肉眼检查

设计：蓝底圆角方块 + 白色计算器机身 + 深色显示屏（显示粗体「4」）+ 3×3 键盘，
右下角「=」用橙色强调，呼应「第四代」。

字体用 tools/make_bold_font.py 生成的思源黑体 Bold 子集（OFL 可商用）。
"""
import pathlib

from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(r"G:/Rust_Code/calc4")
OUT = ROOT / "assets"
BOLD_TTF = OUT / "NotoSansSC-Bold-subset.ttf"

S = 1024  # 超采样画布，最后缩到目标尺寸，边缘更顺

# 配色
C_BG_TOP = (58, 122, 235)     # 蓝
C_BG_BOT = (23, 62, 150)      # 深蓝
C_BODY = (255, 255, 255)
C_SCREEN = (22, 35, 61)
C_SCREEN_TXT = (120, 200, 255)
C_KEY = (232, 238, 249)
C_KEY_EDGE = (205, 216, 236)
C_ACCENT = (255, 138, 61)     # 橙色「=」


def rr(draw, box, radius, fill, outline=None, width=1):
    draw.rounded_rectangle(box, radius=radius, fill=fill, outline=outline, width=width)


def build(size):
    """返回 size×size 的 RGBA 图。"""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))

    # ── 背景：竖向渐变，限制在圆角矩形内 ──
    grad = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grad)
    for y in range(S):
        t = y / (S - 1)
        col = tuple(
            int(C_BG_TOP[i] + (C_BG_BOT[i] - C_BG_TOP[i]) * t) for i in range(3)
        ) + (255,)
        gd.line([(0, y), (S, y)], fill=col)
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        [0, 0, S - 1, S - 1], radius=int(S * 0.22), fill=255
    )
    img.paste(grad, (0, 0), mask)

    d = ImageDraw.Draw(img)

    # ── 机身 ──
    bx0, by0, bx1, by1 = int(S * 0.16), int(S * 0.13), int(S * 0.84), int(S * 0.87)
    # 轻微投影，让机身在蓝底上浮起来
    shadow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle(
        [bx0, by0 + int(S * 0.012), bx1, by1 + int(S * 0.012)],
        radius=int(S * 0.075),
        fill=(0, 0, 0, 90),
    )
    shadow = shadow.filter(__import__("PIL.ImageFilter", fromlist=["GaussianBlur"]).GaussianBlur(S * 0.012))
    img.alpha_composite(shadow)

    rr(d, [bx0, by0, bx1, by1], int(S * 0.075), C_BODY)

    # ── 显示屏 ──
    sx0, sy0, sx1, sy1 = int(S * 0.215), int(S * 0.185), int(S * 0.785), int(S * 0.375)
    rr(d, [sx0, sy0, sx1, sy1], int(S * 0.028), C_SCREEN)

    # 屏上的「4」——右对齐，像计算器一样贴右侧
    try:
        f = ImageFont.truetype(str(BOLD_TTF), int(S * 0.125))
        txt = "4"
        # 用 anchor="rs"（右基线）贴在屏幕右下角内
        d.text(
            (sx1 - int(S * 0.035), sy1 - int(S * 0.022)),
            txt,
            font=f,
            fill=C_SCREEN_TXT,
            anchor="rs",
        )
    except Exception as e:  # 字体缺失不致命，只是少个数字
        print(f"[警告] 无法绘制屏幕数字: {e}")

    # ── 3×3 键盘 ──
    kx0, ky0 = int(S * 0.215), int(S * 0.435)
    kx1, ky1 = int(S * 0.785), int(S * 0.80)
    gap = int(S * 0.030)
    kw = (kx1 - kx0 - 2 * gap) // 3
    kh = (ky1 - ky0 - 2 * gap) // 3
    krad = int(S * 0.022)

    for r in range(3):
        for c in range(3):
            x0 = kx0 + c * (kw + gap)
            y0 = ky0 + r * (kh + gap)
            is_eq = r == 2 and c == 2
            fill = C_ACCENT if is_eq else C_KEY
            rr(d, [x0, y0, x0 + kw, y0 + kh], krad, fill)

    # 橙色「=」画两道横线，比文字更清晰
    ex0 = kx0 + 2 * (kw + gap)
    ey0 = ky0 + 2 * (kh + gap)
    cx = ex0 + kw // 2
    cy = ey0 + kh // 2
    half = int(kw * 0.26)
    lw = max(2, int(kh * 0.13))
    for dy in (-int(kh * 0.16), int(kh * 0.16)):
        d.line([(cx - half, cy + dy), (cx + half, cy + dy)], fill=(255, 255, 255), width=lw)

    return img.resize((size, size), Image.LANCZOS)


def main():
    OUT.mkdir(parents=True, exist_ok=True)

    # egui 用的 64×64 原始像素
    ic64 = build(64)
    (OUT / "icon.rgba").write_bytes(ic64.tobytes())
    print(f"icon.rgba   {ic64.size[0]}x{ic64.size[1]}  {64 * 64 * 4} 字节")

    # 预览图
    build(256).save(OUT / "icon.png")
    print(f"icon.png    256x256  {(OUT / 'icon.png').stat().st_size:,} 字节")

    # ICO：多尺寸，Windows 会按场景挑
    base = build(256)
    base.save(
        OUT / "icon.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print(f"icon.ico    多尺寸  {(OUT / 'icon.ico').stat().st_size:,} 字节")


if __name__ == "__main__":
    main()
