# Babry 工作台

**`babry --gui`** 打开工作台；**`babry --settings`** 直达设置。原来的 `babry` 命令仍立即截图。工作台保留独立的 GPUI 进程，使用软件绘制：Wayland 经 `wl_shm` 提交，X11 分条上传，不初始化 Vulkan。原生编辑器与后台不加载 GPUI。

| 页面 | 浅色 | 深色 |
| --- | --- | --- |
| 工作台 | [工作台（浅色）](../docs/images/workbench/home.png) | [工作台（深色）](../docs/images/workbench/home-dark.png) |
| 常规设置 | [常规设置（浅色）](../docs/images/workbench/general.png) | [常规设置（深色）](../docs/images/workbench/general-dark.png) |
| 截图与贴图 | [截图与贴图（浅色）](../docs/images/workbench/capture.png) | [截图与贴图（深色）](../docs/images/workbench/capture-dark.png) |
| 快捷键 | [快捷键（浅色）](../docs/images/workbench/shortcuts.png) | [快捷键（深色）](../docs/images/workbench/shortcuts-dark.png) |
| 标注工具 | [标注工具（浅色）](../docs/images/workbench/tools-light.png) | [标注工具（深色）](../docs/images/workbench/saved-settings.png) |
| OCR 识别 | [OCR 设置（浅色）](../docs/images/workbench/ocr.png) | [OCR 设置（深色）](../docs/images/workbench/ocr-dark.png) |

另见 [原生底栏（深色）](../docs/images/workbench/toolbar.png) 与 [原生底栏（浅色）](../docs/images/workbench/toolbar-light.png)。图片均截自真实窗口与原生渲染管线。

## 使用

- **常规设置**采用单色 Material 3 视觉风格，可切换浅色、深色或跟随系统、外挂界面主题（安装 2 个及以上主题时显示），并分别选择中英文字体。外观也会应用到截图工具栏。
- **截图与贴图**可切换多屏悬停切换焦点屏幕（`capture.follow_pointer`）、悬停压暗遮罩（`capture.hover_mask`）、保存位置、niri 窗口边框与独立浮动窗口贴图（`pin.window_mode`，支持跨屏拖动与 niri 窗口控制）。默认依次贴出剪贴板内容、历史图片和最近截图；文字贴图以白底黑字清晰排版渲染，默认预览 8 行，可改为 3 行或 16 行。[查看贴图顺序与操作](../docs/guide.md#贴图阶段)
- **快捷键**可修改贴图、关闭所有贴图和复制并保存的按键。点击键帽开始录入，按退格键清除，按 Esc 取消。在 niri 上启用同步后，保存修改会自动更新用户配置。[启用全局贴图快捷键](../docs/guide.md#截图与贴图快捷键)
- **标注工具**可点选工具并拖动滑杆，用左右键微调。实时样张会缩小展示较粗的笔迹，编辑器使用实际配置值。

点击「保存更改」或按 `Ctrl+S` 写入 `$XDG_CONFIG_HOME/babry/config.toml`（通常为 `~/.config/babry/config.toml`）。有未保存的修改时，退出前会提示确认。回到「工作台」启动区域或全屏截图后，工作台会先退出，再打开原生编辑器。

## OCR 引擎

打开「偏好设置 → OCR 识别」。新配置默认推荐 `paddle-ocr-1.8`，点击「一键安装」才下载。已配置的外部命令或 Unix Socket 会保留在列表中。安装成功自动启用并保存，有其他未保存编辑时，需点击「保存更改」。切换、改名和自定义命令也需保存。

| 预设 | 本地运行方式 | 安装条件 |
| --- | --- | --- |
| [PaddleOCR-VL-1.8](https://www.paddleocr.ai/main/en/version3.x/algorithm/PaddleOCR-VL/PaddleOCR-VL-1.8.html) | Transformers 对选区识别，返回整段文本。支持自动选卡或逐个指定设备。 | Linux x86_64，Python 3.11–3.14，下载约 2–9 GB，GPU 版建议至少预留 20 GB |
| [PP-OCRv5 Mobile 检测](https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_det_onnx)与[文字识别](https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_rec_onnx) | 返回文字、行框和置信度。CPU 使用 ONNX Runtime，GPU 使用 PaddlePaddle 提供的 safetensors 模型和 PyTorch。 | Linux x86_64，Python 3.11–3.14，CPU 版下载约 150 MB，GPU 版另需数 GB |
| [Tesseract](https://github.com/tesseract-ocr/tesseract) | [tesserocr](https://pypi.org/project/tesserocr/) 内的原生库和 [tessdata_fast](https://github.com/tesseract-ocr/tessdata_fast) 简中、英文数据，返回文字、词框和置信度。 | Linux x86_64，Python 3.10–3.15，下载约 12 MB |

每个内置引擎都有独立的「设备」面板。自动模式按 NVIDIA CUDA、AMD ROCm、Intel XPU、CPU 的顺序检查。手动选择只尝试指定的设备。Tesseract 的预编译库仅支持 CPU，选择加速器时会说明原因。「重新检测」只检查硬件和驱动。点击「应用设备」后，安装器会验证运行库和模型，设备不可用、加速库安装失败或初始化失败时回退 CPU。运行中加速失败也会尝试用 CPU 重新处理当次图片。面板分别显示所选设备和实际后端。自定义命令和 Socket 服务自行管理设备。

NVIDIA 使用 CUDA 13 构建，AMD 使用 ROCm 7.2 构建，需要能访问渲染节点和 `/dev/kfd`。Intel 使用 XPU 构建，需要可用的 Level Zero 驱动与加载器（Arch / CachyOS 上为 `intel-compute-runtime` 和 `level-zero-loader`）。部分早期核显能被系统检测到，但不在 PyTorch 官方支持范围内。首次编译可能需要数分钟，安装会实际运行模型后再确定后端。安装器只安装用户目录下的运行库，不修改系统显卡驱动。ROCm 的 PyTorch 包本身约 6.2 GB。磁盘或网络有限时，可为 Mobile 单独选择 CPU。

进度条分阶段显示。模型和预置包按实际字节计数，并核对 SHA-256。Paddle 的 uv 运行库安装阶段按已完成的大组件计数。识别在本机完成。安装器、模型、脚本和缓存都在 `$HOME/.config/babry/ocr/` 下，无需 sudo。Python 主次版本变化后可能需要删除并重新安装预设。

### 后台运行

「OCR 识别」页提供 **OCR 随 Babry 启动** 开关。点击「保存更改」后，启动偏好写入 `[ocr]` 下的 `autostart`，默认值为 `true`。旧版配置中只有 `background` 时沿用该值。安装、切换引擎或修改推理设备时保留这项偏好。

- 开启后，Babry 启动时会预加载当前已启用且支持后台管理的引擎。使用 `babry --daemon` 时，每次启动后台只预加载一次。未运行常驻后台时，独立启动工作台、设置、截图或图片编辑器都会检查开关。
- 关闭后，仍可手动启动引擎。内置引擎可复用已运行的进程，也可按次识别。关闭开关不会隐藏工具栏 OCR 按钮。
- 「OCR 识别」页的「启动」或「杀死」根据实际状态显示，立即操作当前引擎，保留自启动偏好。关闭设置窗口时，已运行的模型会继续常驻。退出 Babry 常驻后台时会停止当前托管的 OCR 进程。

识别默认超时为 3 秒。大型模型首次加载可能需要较长时间，可以在状态变为「运行中」后再识别，或把超时调为 30 秒或 90 秒。

自定义引擎如需在设置页启停，请在配置文件的 `[ocr]` 下同时提供 `start_command` 和 `kill_command`。识别依然使用原有的 `command` 或 `socket`。例如下面的服务会自行转入后台，需要提供状态查询命令。

```toml
[ocr]
autostart = true
command = ["my-ocr-client", "{image}"]
start_command = "systemctl --user start my-ocr.service"
kill_command = "systemctl --user stop my-ocr.service"
status_command = "systemctl --user is-active --quiet my-ocr.service"
```

`status_command` 返回 0 表示运行中，1 或 3 表示已停止。若启动命令本身保持前台运行，可省略状态查询，使用 `start_command = "exec my-ocr-server"` 和 `kill_command = 'kill "$BABRY_OCR_PID"'`。Babry 会检查进程号和启动时间。控制命令由用户自己的 Shell 配置提供，只填写可信命令。完全不提供后台命令时，现有自定义识别功能保持可用，Babry 不管理其进程。

「自定义 OCR」与「改名」使用 zenity。仅添加信任的 Shell 命令，例如 `my-ocr {image}`。Babry 将未加引号的 `{image}` 替换为带引号的 PNG 路径，读取标准输出中的文本或 `babry-ocr/v1` JSON。当前识别接口写入 `[ocr]`，预设别名与自定义列表保存在 `[gui.ocr]`。

删除内置引擎会立即停用该引擎并清理它的模型、运行库和私有缓存，预设仍可重新安装。删除自定义 OCR 仅移除配置，保留外部脚本和文件。

## 安装与资源限制

[完整包和源码安装步骤](../docs/guide.md#快速开始)。完整包内 `install.sh` 安装桌面入口、启动器和两个 systemd 用户单元。`babry` 启动器默认启用严格预算：`babry-background.slice`（后台与工作台合计 **79,953,920 B**）和 `babry.slice`（截图及工作台合计 **159,973,376 B**），均禁用 swap。单文件 CLI、未安装的 `bin/babry` 和直接构建的二进制默认不施加硬限额。严格入口与非严格入口不共用 daemon，请通过同一入口启动后台、发起截图和查询状态。

在实际 2560×1440、1.25 倍缩放的 niri 桌面复测安装入口与源码入口的打开、点击切页。严格入口还在专用 niri、KWin Wayland、X11（rootful Xwayland + Openbox）会话验证设置保存、全屏及区域截图、PNG 尺寸和标注像素。`effects_follow_pointer_over_stacked_history` 会在松开鼠标前检查笔迹是否更新，叠加 16 笔效果后再测画笔、荧光笔和橡皮。大面积跨入未缓存区域的效果仍比普通笔迹耗时。这些常规场景不保证任意大的图或任意外部 OCR 都能在硬限额下完成。

复验请在专用桌面串行运行 `gpui_settings_capture_and_memory` 和 `effects_follow_pointer_over_stacked_history`（均为默认忽略的交互测试），不要在正在工作的桌面注入输入。
