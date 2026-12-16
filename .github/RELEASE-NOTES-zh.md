# slot v1.16.0 中文化版

**第三方修改版，非官方发布，与 slot 作者无关。** 上游项目：<https://github.com/slot-cfw/slot>，本版基于上游 tag `v1.16.0`（commit `8fbc608`）。

构建由本仓库的 GitHub Actions（`.github/workflows/zh-release.yml`）在 `ubuntu-24.04-arm` + `rust:1-bullseye` 上跑 `task dist:device` 产出，与上游 release 的构建路径一致。

## 改了什么

- 界面文案译为简体中文。
- 界面字体换成 Noto Sans SC（子集），保留原有 ASCII 与符号字形；`System/web` 里的网页字体同步替换。

功能与上游 v1.16.0 相同，未删改模拟器核心，未加入任何联网/遥测之类的额外行为。

## 安装

zip 里是一棵完整的 SD2 设备树（`slot-v1.16.0-zh/`），解压后可以整棵拷到卡的第二分区。

只想换中文界面、不想动其他东西：把 zip 里的 `System/` 覆盖到卡上的 `System/`。

```
unzip slot-v1.16.0-zh-h700.zip
cp -a slot-v1.16.0-zh/System/. /run/media/$USER/SD2/System/
```

`System/slot` 和 `System/web/` 必须一起换，单换其中一个会出现界面与后端版本不匹配。ROM、存档、封面、壁纸、标签都在 `System/` 之外（或 `System/` 下的用户目录里），不受影响；覆盖前仍然建议备份 `System/`。

## 字体许可证

界面字体为 **Noto Sans SC**，采用 SIL Open Font License 1.1 授权（<https://openfontlicense.org>，字体来源 <https://github.com/google/fonts/tree/main/ofl/notosanssc>）。

- 许可证全文随包提供：`System/licenses/noto-sans-sc-OFL.txt`，本 release 也单独附了一份。
- 来源与子集化说明：`System/licenses/noto-sans-sc.meta`。
- 本版对字体做了子集化（只保留 UI 用得到的字），按 OFL 1.1 原样分发，未使用许可证里的 Reserved Font Name "Source" 作为字体名称。

其余组件（mgba MPL-2.0、gpsp / gambatte GPL-2.0、exfatprogs GPL-2.0 及内核补丁对应源码、bezels CC-BY-SA-4.0）的许可证与对应源码仍按上游方式随包放在 `System/licenses/`。

## 已知限制

- 只针对 H700 机型（RG35XXSP 等）的 aarch64 设备树构建。
- 中文化覆盖界面文案，不包含游戏内部的翻译（ROM 自带什么语言就是什么语言）。

问题请提到本仓库，不要去打扰上游。