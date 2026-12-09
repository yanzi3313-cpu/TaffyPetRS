# TaffyPetRS

一个用 Rust 从零写的 Windows 桌面宠物：单文件 exe、零第三方 crate、不弹控制台，带四页设置面板。
An unofficial Taffy desktop pet for Windows, written in Rust with zero third-party crates.

> 非官方同人作品：与「塔菲」角色权利方无关，也不代表其立场。代码以 MIT / Apache-2.0 开源；角色形象与图集**不在**该许可范围内，详见 [assets/README.md](assets/README.md)。

## 功能

- **会动**：11 行动画（待机 / 左右走 / 挥手 / 跳 / 委屈 / 张望 / 奔跑 / 检视 / 视线），空闲每 20–40 秒随机一个动作，只在「家」±60 px 内走动
- **能互动**：左键单击随机挥手 / 跳 / 检视 / 委屈；按住拖动换位置，松手记住
- **会说话**：时段问候、喝水、久坐、饭点、下班、天气提醒；气泡 4 秒消失，同一时刻只说一句
- **三档 + 免打扰**：安静 / 正常 / 话痨；首页可「安静 1 小时」，到点自动恢复
- **自定义台词**：`%APPDATA%\TaffyPetRS\dialog.txt`，按分类替换或追加，改完下一句自动生效
- **自定义提醒**：`%APPDATA%\TaffyPetRS\triggers.ini`，每个事件可开关、改时间段、改间隔
- **四页面板**：首页（状态 / 说句话 / 安静 / 回右下角）、设置（档位 / 大小 / 自启 / 重置）、内容（台词与提醒文件）、关于（许可 / 仓库 / 日志 / 检查更新）
- **托盘**：右键菜单、双击召回；固定 GUID，反复重启只留一只图标
- **单文件**：release 用 `embed-skin` 把图集编进 exe，双击即用，不需要安装、不需要旁边放素材
- **单实例**、位置记忆、`%APPDATA%` 配置、`run.log` / `crash.log`、日志 512 KB 自动轮转

## 运行

- Windows 10 / 11 x64
- **发布版**：直接双击 `TaffyPetRS.exe`。第一次运行会在 `%APPDATA%\TaffyPetRS` 生成配置、台词和提醒文件
- **源码构建版**：没有内嵌图集时，需要把 `assets\skin.rgba` 放在 exe 旁边的 `assets` 子目录；否则启动失败，`run.log` 记录「素材加载失败」
- 可选 `assets\taffy.ico`：放在该路径就会编进 exe；没有则用系统默认图标

素材规格：1536×2288 裸 RGBA，8 列 × 11 行，单元格 192×208；行语义见下方「素材规格」。

## 构建

需要 Rust（`x86_64-pc-windows-gnu`）与 MinGW-w64（提供 `gcc` 和 `windres`）。

```powershell
rustup target add x86_64-pc-windows-gnu

# 方式一：单文件（图集编进 exe，约 14 MB，双击即用）
cargo build --release --features embed-skin

# 方式二：小体积（约 430 KB，运行时读 assets\skin.rgba）
cargo build --release
```

产物：`target\x86_64-pc-windows-gnu\release\TaffyPetRS.exe`。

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
| 右键 | 设置面板、说句话、挥手、跳、走两步、回右下角、安静 1 小时、三档、三缩放、退出 |
| 托盘右键 | 同上菜单；另有开机自启 |
| 托盘双击 | 把塔菲叫回右下角 |

默认开口时机：启动问候，之后 6/11/14/18/22 点换时段；9:00–22:00 每 60 分钟喝水；9:00–21:00 每 70 分钟久坐；11:30–12:30、17:30–18:30 饭点；17:30–18:30 下班；每 30 分钟拉一次 open-meteo（上海坐标）看降雨 / 高温 / 低温。断网静默跳过。以上都能在 `triggers.ini` 里改。

## 设置面板

右键塔菲或托盘图标 →「设置面板…」。面板是一个 460×580 的独立工具窗口，不进任务栏，打开时置顶，所以点「打开仓库 / 打开日志」不会被浏览器或资源管理器盖住。

- **首页**：陪伴天数、喝水次数、当前档位和大小；说句话、安静 1 小时 / 取消、回到右下角、退出
- **设置**：安静 / 正常 / 话痨，0.6x / 0.75x / 1.0x，开机自启，重置位置、恢复默认、打开配置文件夹
- **内容**：打开 / 重新加载 `dialog.txt`，打开 / 恢复 `triggers.ini`，恢复默认台词
- **关于**：版本、代码许可、仓库、素材声明；打开仓库、打开日志、检查更新

## 自定义台词

文件：`%APPDATA%\TaffyPetRS\dialog.txt`，首次运行自动生成，带注释和全部默认台词。

```text
[water]
喝口水喵
再喝一口喵

[chat+]
这句会追加到默认闲聊后面
```

- `[分类]`：替换这个分类的默认台词
- `[分类+]`：追加到默认台词后面
- `#` 开头是注释，空行忽略
- 保存后下一句话自动生效；也可以在「内容」页点「重新加载」
- 气泡最多两行、每行约 13 个字，太长会省略

分类：`greet_night` `greet_morning` `greet_noon` `greet_afternoon` `greet_evening` `greet_late` `water` `rest` `lunch` `dinner` `offwork` `chat` `rain` `cold` `hot` `click_wave` `click_jump` `click_inspect` `click_sulk` `recall`。

## 自定义提醒

文件：`%APPDATA%\TaffyPetRS\triggers.ini`，首次运行自动生成。

```ini
[water]
enabled=1
start=09:00
end=22:00
interval_min=60
```

- `enabled=1/0`：开关这个事件
- `start` / `end`：`HH:MM`，支持跨午夜（如 `22:00`–`02:00`）
- `interval_min`：间隔分钟；`chat` 段用 `min_min` / `max_min`
- 改完保存，下一分钟自动生效

`greet` `water` `rest` `lunch` `dinner` `offwork` `chat` `weather` 八段。

## 目录

```text
TaffyPetRS/
├─ src/                 按模块拆分，零第三方 crate
├─ Cargo.toml           单 bin；embed-skin feature 把图集编进 exe
├─ app.rc + build.rs    把 assets\taffy.ico 作为资源 1 编进 exe（windres）
├─ assets/              运行时素材目录（skin.rgba 需自备 / 发布版已内嵌）
├─ tools/png2raw.py     PNG → 裸 RGBA
├─ tools/make_ico.py    雪碧图 → taffy.ico
├─ LICENSE-MIT          代码许可（二选一）
├─ LICENSE-APACHE       代码许可（二选一，附专利授权）
└─ NOTICE               归属与素材声明
```

## 配置与日志

- `%APPDATA%\TaffyPetRS\settings.ini`：`mode`、`scale`、`x`、`y`
- `%APPDATA%\TaffyPetRS\dialog.txt`：台词
- `%APPDATA%\TaffyPetRS\triggers.ini`：提醒条件
- `%APPDATA%\TaffyPetRS\stats.txt`：首次运行时间、喝水次数、说话次数
- `%APPDATA%\TaffyPetRS\run.log`：启动、动作、发言、托盘状态；超过 512 KB 轮转成 `run.log.1`
- `%APPDATA%\TaffyPetRS\crash.log`：panic 记录

删掉 `settings.ini` 会回到默认：正常档、0.75x、右下角；删掉 `dialog.txt` / `triggers.ini` 会在下次启动重新生成默认文件。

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
