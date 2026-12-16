# slot v1.16.0 中文化版

**第三方修改版，非官方发布，与 slot 作者无关。** 上游项目：<https://github.com/slot-cfw/slot>，本版基于上游 tag `v1.16.0`（commit `8fbc608`）。

构建由本仓库的 GitHub Actions（`.github/workflows/zh-release.yml`）在 `ubuntu-24.04-arm` + `rust:1-bullseye` 上跑 `task dist:device` 产出，与上游 release 的构建路径一致。

## 改了什么

- 设备端界面文案译为简体中文，覆盖主界面、设置菜单、快捷菜单、提示条等。
- 新增 Noto Sans SC 子集字体（wght=400，`pyftsubset` 子集化）作为 CJK 回退字体：GB2312 全集 6763 个汉字 + 日文假名 + 常用符号，共 7655 字形，所以中文 ROM 标题、昵称也能正常显示。原有 label 字体与符号字形不动，ASCII 外观与上游一致。
- 中文断行与文字度量按 CJK 规则处理（不再按西文词边界断行）。
- 默认中文，可在 System 设置页最下面「语言 / Language」切回 English；选择写进 `Config/slot.state` 的 `language=zh|en`，切换即时生效（重建文字贴图，不需要重启）。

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
- 本版用的是 Noto Sans SC wght=400 实例经 `pyftsubset` 子集化的版本（OFL 1.1 下的 Modified Version），按 OFL 原样分发，未使用许可证里的 Reserved Font Name "Source" 作为字体名称。源码仓库里字体文件旁边也有同一份许可证（`crates/slot-ui/assets/NotoSansSC-Subset.ttf.OFL.txt`）。

其余组件（mgba MPL-2.0、gpsp / gambatte GPL-2.0、exfatprogs GPL-2.0 及内核补丁对应源码、bezels CC-BY-SA-4.0）的许可证与对应源码仍按上游方式随包放在 `System/licenses/`。

## 已知限制

- 只针对 H700 机型（RG35XXSP 等）的 aarch64 设备树构建。
- **浏览器里的网页管理界面（`System/web`，即 Wi-Fi/Server 页面）仍是英文**，这一版没有翻。`System/web` 与设备端界面是两套独立实现，本次只做设备端。
- 中文化覆盖设备端界面文案，不包含游戏内部的翻译（ROM 自带什么语言就是什么语言）。

问题请提到本仓库，不要去打扰上游。