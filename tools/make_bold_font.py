#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""从 NotoSansSC-VF 可变字体实例化出 wght=700 的真粗体，并裁剪成子集。

为什么要这么做：egui/ab_glyph 不支持可变字体的字重轴（只能用默认 400），
也无法合成粗体。所以必须在构建期先"烤"出一个静态 Bold 文件。

子集范围 = 源码里所有非 ASCII 字符 + 全部可打印 ASCII。
运行期若遇到子集外的汉字，egui 会回退到常规字重的同一字体，不会出现豆腐块。
"""
import pathlib
import sys

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

SRC_VF = pathlib.Path(r"C:/Windows/Fonts/NotoSansSC-VF.ttf")
ROOT = pathlib.Path(r"G:/Rust_Code/calc4")
OUT_DIR = ROOT / "assets"
OUT_TTF = OUT_DIR / "NotoSansSC-Bold-subset.ttf"

# 1) 收集字符集
chars = set(chr(c) for c in range(0x20, 0x7F))  # 可打印 ASCII
chars |= set("→←↑↓×÷±≤≥≠√∞π²³°‰　、。，；：？！（）【】《》“”‘’…—·")
for p in ROOT.rglob("*.rs"):
    chars |= {ch for ch in p.read_text(encoding="utf-8") if ord(ch) > 0x7F}
# 兜底：常用汉字覆盖（万一运行期出现源码里没写过的字）
chars |= set(
    "的一是在不了有和人这中大为上个国我以要他时来用们生到作地于出就分对成会可主发年动"
    "同工也能下过子说产种面而方后多定行学法所民得经十三之进着等部度家电力里如水化高自"
    "二理起小物现实加量都两体制机当使点从业本去把性好应开它合还因由其些然前外天政四日"
    "那社义事平形相全表间样与关各重新线内数正心反你明看原又么利比或但质气第向道命此变"
    "条只没结解问意建月公无系军很情者最立代想已通并提直题党程展五果料象员革位入常文总"
    "次品式活设及管特件长求老头基资边流路级少图山统接知较将组见计别她手角期根论运农指"
    "几九区强放决西被干做必战先回则任取据处队南给色光门即保治北造百规热领七海口东导器"
)

# 2) 实例化成静态字重
print(f"[1/3] 载入可变字体 {SRC_VF}")
vf = TTFont(str(SRC_VF))
print(f"      轴: {[a.axisTag for a in vf['fvar'].axes]}")
bold = instantiateVariableFont(vf, {"wght": 700}, inplace=True, updateFontNames=True)
print("[2/3] 已实例化 wght=700")

# 3) 子集化
OUT_DIR.mkdir(parents=True, exist_ok=True)
tmp = OUT_DIR / "_bold_full.ttf"
bold.save(str(tmp))

opts = subset.Options()
opts.layout_features = ["*"]
opts.name_IDs = ["*"]
opts.notdef_outline = True
opts.recalc_bounds = True
opts.drop_tables += ["DSIG"]
font = subset.load_font(str(tmp), opts)
subsetter = subset.Subsetter(options=opts)
subsetter.populate(text="".join(sorted(chars)))
subsetter.subset(font)
subset.save_font(font, str(OUT_TTF), opts)
# fontTools 的 load_font 会持有文件句柄，必须先释放再删临时文件（Windows 不允许删已打开的文件）
font.close() if hasattr(font, "close") else None
del font
import gc

gc.collect()
bold.close() if hasattr(bold, "close") else None
del bold
gc.collect()
try:
    tmp.unlink()
except PermissionError:
    print(f"      [警告] 临时文件仍被占用，稍后手工删除: {tmp}")

size = OUT_TTF.stat().st_size
print(f"[3/3] 子集完成: {OUT_TTF}")
print(f"      字符数 {len(chars)}，文件 {size:,} 字节 ({size/1024:.1f} KB)")
