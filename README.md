# TaffyPetRS

一个用 Rust 从零写的 Windows 桌面宠物：单文件 exe、零第三方 crate、不弹控制台、带设置面板。
An unofficial Taffy desktop pet for Windows, written in Rust with zero third-party crates.

> 非官方同人作品：与「塔菲」角色权利方无关，也不代表其立场。代码以 MIT / Apache-2.0 开源；角色形象与图集**不在**该许可范围内，详见 [assets/README.md](assets/README.md)。

## 功能

- **会动**：11 行动画（待机 / 左右走 / 挥手 / 跳 / 委屈 / 张望 / 奔跑 / 检视 / 视线），空闲每 20–40 秒随机一个动作，只在「家」±60 px 内走动，不会满屏乱跑
- **能互动**：左键单击随机挥手 / 跳 / 检视 / 委屈；按住拖动换位置，松手记住，下次开机还在原位
- **会说话**：按时段问候、喝水、久坐、饭点、下班、天气提醒；气泡 4 秒消失，同一时刻只说一句
- **三档**：安静（只问候 + 天气）/ 正常（全部事件）/ 话痨（事件 + 每 3–6 分钟闲聊）
- **托盘**：右键菜单、双击召回；固定 GUID，反复重启只留一只图标
- **设置面板**：400×372 自绘窗口，改说话频率、大小、开机自启，一键说句话 / 回右下角 / 关于 / 退出
- **关于页**：版本号、代码许可、仓库入口、日志目录、素材与非官方声明
- **单实例**、位置记忆、`%APPDATA%` 配置、`run.log` / `crash.log`
- 产物约 **377 KB**，无第三方 crate，只调用 Windows 系统库

## 运行要求

- Windows 10 / 11 x64
- **自备 `assets/skin.rgba`**：仓库不附带角色图集或图标。没有它程序能编译，但启动会失败退出，`run.log` 里记录「素材加载失败」
- 可选 `assets/taffy.ico`：放在该路径就会编进 exe；没有则用系统默认图标

素材规格：1536×2288 裸 RGBA，8 列 × 11 行，单元格 192×208；行语义见下方「素材规格」。

## 构建

需要 Rust（`x86_64-pc-windows-gnu`）与 MinGW-w64（提供 `gcc` 和 `windres`）。

```powershell
rustup target add x86_64-pc-windows-gnu
cargo build --release
# 产物：target\x86_64-pc-windows-gnu\release\TaffyPetRS.exe
```

把 `TaffyPetRS.exe` 和 `assets\skin.rgba` 放在同一层（保持 `assets` 子目录）即可运行。

如果 `gcc` 不在 PATH，可在 `.cargo\config.toml` 指定链接器（路径按你的环境改）：

```toml
[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
```

`build.rs` 会调 `windres` 把 `assets\taffy.ico` 编成资源；`windres` 或图标缺失时只警告，不中断构建。

## 操作

| 操作 | 效果 |
| --- | --- |
| 左键单击 | 挥手 / 跳一下 / 检视 / 委屈，随机一种 |
| 按住拖动 | 拖到哪，哪就是新家；松手落盘 |
| 右键 | 设置面板、说句话、挥手、跳、走两步、回右下角、三档、三缩放、自启、退出 |
| 托盘右键 | 同上菜单 |
| 托盘双击 | 把塔菲叫回右下角 |

主动开口的时机：启动问候，之后 6/11/14/18/22 点换时段；9:00–22:00 每 60 分钟喝水；9:00–21:00 每 70 分钟久坐；11:30–12:30、17:30–18:30 饭点；17:30–18:30 下班；每 30 分钟拉一次 open-meteo（上海坐标）看降雨 / 高温 / 低温。断网静默跳过。

## 设置面板

右键塔菲或托盘图标 →「设置面板…」。

- 说话频率：安静 / 正常 / 话痨，点完立即生效并写入配置
- 大小：0.6x / 0.75x / 1.0x，宠物窗口同步变化
- 开机自启：直接读写 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
- 按钮：说句话 / 回到右下角 / 关于 / 退出桌宠

「关于」页显示版本、代码许可、仓库地址、素材与非官方声明，并提供「打开仓库」「打开日志」「返回」三个按钮。

面板是独立工具窗口，不进任务栏、不能最小化；点 X 只是收起，再点入口会回到工作区正中；退出桌宠时面板一起关闭。

## 目录

```
TaffyPetRS/
├─ src/                 22 个源文件，按模块拆分，零第三方 crate
├─ Cargo.toml           单 bin，release 极限瘦身（opt-level=z + LTO + strip）
├─ app.rc + build.rs    把 assets\taffy.ico 作为资源 1 编进 exe（windres）
├─ assets/              运行时素材目录（skin.rgba 需自备）
├─ tools/png2raw.py     PNG → 裸 RGBA
├─ tools/make_ico.py    雪碧图 → taffy.ico
├─ LICENSE-MIT          代码许可（二选一）
├─ LICENSE-APACHE       代码许可（二选一，附专利授权）
└─ NOTICE               归属与素材声明
```

## 配置与日志

- `%APPDATA%\TaffyPetRS\settings.ini`：`mode`、`scale`、`x`、`y`
- `%APPDATA%\TaffyPetRS\run.log`：启动、动作、发言、托盘状态
- `%APPDATA%\TaffyPetRS\crash.log`：panic 记录

删掉 `settings.ini` 会回到默认：正常档、0.75x、右下角。

## 素材规格

`assets/skin.rgba` 是裸 RGBA（无文件头），尺寸固定 1536×2288，8 列 × 11 行，单元格 192×208。

| 行 | 语义 |
| --- | --- |
| 0 | 待机 |
| 1 / 2 | 右走 / 左走 |
| 3 | 挥手 |
| 4 | 跳跃 |
| 5 | 委屈 |
| 6 | 张望 |
| 7 | 奔跑 |
| 8 | 检视 |
| 9 / 10 | 视线（左右各 8 方向） |

从 PNG 转换：

```powershell
python tools\png2raw.py assets\skin-a.png assets\skin.rgba
```

## 许可证

- 代码：**MIT OR Apache-2.0**，可任选其一；见 `LICENSE-MIT`、`LICENSE-APACHE` 与 `NOTICE`
- 素材：**不授权**。「塔菲」角色形象、名称与图集版权归原作者 / 权利方，不在代码许可范围内；仓库默认不包含图集与图标
- 第三方依赖：无第三方 crate，只链接 Windows 系统库

这是非官方同人作品；如果权利方提出要求，应下架相关素材或整个仓库。
