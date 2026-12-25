//! Lightweight localization. Untranslated keys fall back to English.
//!
//! Full parity with upstream's 38 languages is progressive: catalogs can be
//! loaded from Fluent/gettext files under `assets/i18n/` in packaging.
//!
//! The `zh_CN` catalog is complete for the static window chrome, the
//! Windows User Experience dialog, and the high-level user-facing status and
//! hint messages. `phrase` translates whole English sentences that the app
//! composes dynamically, so the window can stay on canonical English values
//! internally while showing Chinese to the user. Unknown sentences fall back
//! to the original English.

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Catalog {
    locale: String,
    strings: HashMap<&'static str, &'static str>,
}

impl Catalog {
    pub fn locale(&self) -> &str {
        &self.locale
    }

    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        self.strings.get(key).copied().unwrap_or(key)
    }
}

pub fn available_locales() -> &'static [(&'static str, &'static str)] {
    &[
        ("en", "English"),
        ("de", "Deutsch"),
        ("es", "Español"),
        ("fr", "Français"),
        ("it", "Italiano"),
        ("nl", "Nederlands"),
        ("pl", "Polski"),
        ("pt_BR", "Português (Brasil)"),
        ("ru", "Русский"),
        ("zh_CN", "简体中文"),
        ("zh_TW", "正體中文"),
        ("ja", "日本語"),
        ("ko", "한국어"),
        ("ar", "العربية"),
        ("tr", "Türkçe"),
        ("uk", "Українська"),
        ("sv", "Svenska"),
        ("cs", "Čeština"),
        ("hu", "Magyar"),
        ("ro", "Română"),
        ("vi", "Tiếng Việt"),
        ("id", "Bahasa Indonesia"),
        ("th", "ไทย"),
        ("hi", "हिन्दी"),
        ("fi", "Suomi"),
        ("da", "Dansk"),
        ("nb", "Norsk bokmål"),
        ("el", "Ελληνικά"),
        ("he", "עברית"),
        ("fa", "فارسی"),
        ("bg", "Български"),
        ("hr", "Hrvatski"),
        ("sk", "Slovenčina"),
        ("sl", "Slovenščina"),
        ("lt", "Lietuvių"),
        ("lv", "Latviešu"),
        ("et", "Eesti"),
        ("sr", "Српски"),
    ]
}

pub fn load(locale: &str) -> Catalog {
    let base = english();
    let mut strings = base;
    // Overlay partial translations when present.
    if let Some(overlay) = overlay_for(locale) {
        for (k, v) in overlay {
            strings.insert(k, v);
        }
    }
    Catalog {
        locale: locale.to_owned(),
        strings,
    }
}

/// Whether `locale` is a Simplified Chinese locale.
pub fn is_chinese(locale: &str) -> bool {
    let lang = locale.split(['_', '-']).next().unwrap_or(locale);
    lang.eq_ignore_ascii_case("zh")
}

/// Translate an English sentence the app composed at run time.
///
/// Returns `None` when the sentence has no catalog entry, so callers can keep
/// the English text (for example for a technical log line or a future string).
pub fn phrase(locale: &str, english: &str) -> Option<&'static str> {
    if !is_chinese(locale) {
        return None;
    }
    Some(match english {
        // Labels used as values in the selectors.
        "Disk or ISO image" => "磁盘或 ISO 镜像",
        "Non bootable" => "非启动",
        "Windows To Go" => "Windows To Go",
        "Super Floppy Disk" => "超级软盘",
        "BIOS or UEFI" => "BIOS 或 UEFI",
        "UEFI (non CSM)" => "UEFI（非 CSM）",
        "BIOS (CSM)" => "BIOS（CSM）",
        "Default" => "默认",
        "512 bytes" => "512 字节",
        "1024 bytes" => "1024 字节",
        "2048 bytes" => "2048 字节",
        "4096 bytes" => "4096 字节",
        "8192 bytes" => "8192 字节",
        "1 pass" => "1 遍",
        "2 passes" => "2 遍",
        "4 passes for SLC NAND" => "4 遍（SLC NAND）",
        "4 passes for MLC NAND" => "4 遍（MLC NAND）",
        "4 passes for TLC NAND" => "4 遍（TLC NAND）",
        "Auto" => "自动",
        "Bytes" => "字节",
        "System" => "跟随系统",
        "Light" => "浅色",
        "Dark" => "深色",

        // Status phases and high-level state.
        "READY" => "就绪",
        "PREPARE" => "准备",
        "AUTH" => "授权",
        "UNMOUNT" => "卸载",
        "TEST" => "测试",
        "WIPE" => "擦除",
        "PARTITION" => "分区",
        "FORMAT" => "格式化",
        "WRITE" => "写入",
        "EXTRACT" => "提取",
        "BOOT" => "引导",
        "CUSTOM" => "自定义",
        "SYNC" => "同步",
        "VERIFY" => "校验",
        "FINAL" => "收尾",
        "RUNNING" => "运行中",
        "DONE" => "完成",
        "ERROR" => "错误",
        "CANCELLED" => "已取消",
        "CANCELLING" => "正在取消",
        "Ready" => "就绪",
        "Starting…" => "正在启动…",
        "Authorizing and preparing…" => "正在授权并准备…",
        "Cancelling" => "正在取消",
        "Cancelling…" => "正在取消…",
        "Cancelling… waiting for the current step to stop safely. Keep the drive connected." => {
            "正在取消…请等待当前步骤安全停止，并保持驱动器连接。"
        }
        "Completed" => "已完成",
        "Operation completed successfully and the device was flushed." => {
            "操作已成功完成，设备已刷新。"
        }
        "Failed" => "失败",
        "Cancelled" => "已取消",
        "Operation stopped. The target may be incomplete; rewrite or reformat it before use." => {
            "操作已停止。目标设备可能不完整；使用前请重新写入或格式化。"
        }
        "Select a device and image, then Start." => "请选择设备和镜像，然后点击“开始”。",
        "Write image" => "写入镜像",
        "Format device" => "格式化设备",
        "No device selected" => "未选择设备",
        "No image selected" => "未选择镜像",
        "Inspecting image…" => "正在检查镜像…",
        "Failed to open image" => "无法打开镜像",
        "Wait for image inspection to finish." => "请等待镜像检查完成。",

        // Keyboard shortcut toggle messages.
        "Log enabled" => "日志已启用",
        "Log disabled" => "日志已禁用",
        "Persistent log enabled" => "持久日志已启用",
        "Persistent log disabled" => "持久日志已禁用",
        "Use Rufus MBR enabled" => "使用 Rufus MBR 已启用",
        "Use Rufus MBR disabled" => "使用 Rufus MBR 已禁用",
        "Hard disk detection enabled" => "硬盘检测已启用",
        "Hard disk detection disabled" => "硬盘检测已禁用",
        "Expert Mode enabled" => "专家模式已启用",
        "Expert Mode disabled" => "专家模式已禁用",
        "Dark mode enabled" => "深色模式已启用",
        "Dark mode disabled" => "深色模式已禁用",

        // Option notes and capability hints.
        "ReFS creation is not available on Windows." => "Windows 上无法创建 ReFS。",
        "ReFS creation is unavailable on Linux." => "Linux 上无法创建 ReFS。",
        "Windows To Go is not available yet; raw-copying WIM/ESD files is not valid." => {
            "Windows To Go 尚不可用；直接原始复制 WIM/ESD 文件无效。"
        }
        "Install badblocks from e2fsprogs to test the complete device." => {
            "请从 e2fsprogs 安装 badblocks 以检测整个设备。"
        }
        "Windows To Go needs a tested wimlib, partition, BCD, and registry workflow." => {
            "Windows To Go 需要经过验证的 wimlib、分区、BCD 和注册表流程。"
        }
        "Install the matching decompressor for this image." => {
            "请安装可解压此镜像的对应解压工具。"
        }
        "Install qemu-nbd, nbdinfo, and nbdcopy to write this virtual disk. Container bytes are never copied as a disk image." => {
            "请安装 qemu-nbd、nbdinfo 和 nbdcopy 以写入此虚拟磁盘。绝不会将容器原始字节直接作为磁盘镜像复制。"
        }
        "WIM/ESD files require a Windows deployment workflow and cannot be raw-written." => {
            "WIM/ESD 文件需要 Windows 部署流程，无法直接原始写入。"
        }
        "FFU apply is not available yet." => "尚不支持应用 FFU。",
        "FFU apply is unavailable because Linux has no selected safe provider." => {
            "Linux 上没有选定的安全提供程序，无法应用 FFU。"
        }
        "Select a supported disk image." => "请选择受支持的磁盘镜像。",
        "The ISO file system could not be read, so this image cannot be copied file by file." => {
            "无法读取 ISO 文件系统，因此不能逐文件复制此镜像。"
        }
        "This ISO has no UEFI boot loader, Syslinux, or GRUB that Rufust can set up." => {
            "此 ISO 没有 Rufust 可配置的 UEFI 引导加载程序、Syslinux 或 GRUB。"
        }
        "ISO file-copy media is created through the udisks2 disk service; install or start udisks2." => {
            "ISO 文件复制介质通过 udisks2 磁盘服务创建；请安装或启动 udisks2。"
        }
        "ISO file-copy media needs FAT32, NTFS, or exFAT." => {
            "ISO 文件复制介质需要 FAT32、NTFS 或 exFAT。"
        }
        "This image has a file larger than 4 GB, which FAT32 cannot store. Choose NTFS." => {
            "此镜像包含大于 4 GB 的文件，FAT32 无法存储。请选择 NTFS。"
        }
        "ISO file-copy media needs the MBR or GPT partition scheme." => {
            "ISO 文件复制介质需要 MBR 或 GPT 分区方案。"
        }
        "BIOS boot needs the MBR partition scheme." => "BIOS 启动需要 MBR 分区方案。",
        "This image has no UEFI boot loader; choose BIOS (CSM)." => {
            "此镜像没有 UEFI 引导加载程序；请选择 BIOS（CSM）。"
        }
        "Install dosfstools (mkfs.fat) to create FreeDOS media." => {
            "请安装 dosfstools（mkfs.fat）以创建 FreeDOS 介质。"
        }
        "FreeDOS media needs FAT or FAT32." => "FreeDOS 介质需要 FAT 或 FAT32。",
        "FreeDOS boots from MBR through BIOS (CSM) only." => {
            "FreeDOS 只能通过 BIOS（CSM）从 MBR 启动。"
        }
        "FreeDOS needs a drive with 512-byte sectors." => {
            "FreeDOS 需要扇区大小为 512 字节的驱动器。"
        }
        "MBR cannot address a drive this large, and FreeDOS needs MBR." => {
            "MBR 无法寻址这么大的驱动器，而 FreeDOS 需要 MBR。"
        }
        "Windows installer media is created through the udisks2 disk service; install or start udisks2." => {
            "Windows 安装介质通过 udisks2 磁盘服务创建；请安装或启动 udisks2。"
        }
        "Windows installer media needs NTFS, exFAT, or FAT32." => {
            "Windows 安装介质需要 NTFS、exFAT 或 FAT32。"
        }
        "Windows installer media needs the MBR or GPT partition scheme." => {
            "Windows 安装介质需要 MBR 或 GPT 分区方案。"
        }
        "BIOS boot needs NTFS or FAT32; exFAT media boots through UEFI only." => {
            "BIOS 启动需要 NTFS 或 FAT32；exFAT 介质仅支持 UEFI 启动。"
        }
        "This image has no BIOS boot manager; choose UEFI (non CSM)." => {
            "此镜像没有 BIOS 启动管理器；请选择 UEFI（非 CSM）。"
        }
        "Extended label and icon files are not added to FreeDOS media." => {
            "FreeDOS 介质不会添加扩展标签和图标文件。"
        }
        "FreeDOS media cannot be made with these choices." => {
            "无法使用这些选项创建 FreeDOS 介质。"
        }
        "Needs bootable media made from an ISO image." => "需要由 ISO 镜像制作的可启动介质。",
        "Select an ISO image first." => "请先选择 ISO 镜像。",
        "A disk image brings its own boot code and partitions." => {
            "磁盘镜像自带引导代码和分区。"
        }
        "These choices cannot make bootable media in ISO mode." => {
            "这些选项无法以 ISO 模式制作可启动介质。"
        }
        "Needs the MBR partition scheme with a BIOS target system." => {
            "需要 MBR 分区方案和 BIOS 目标系统。"
        }
        "Create an extra hidden partition and try to align partitions boundaries. This can improve boot detection for older BIOSes." => {
            "创建额外的隐藏分区并尝试对齐分区边界。这可改善旧版 BIOS 的启动检测。"
        }

        // Windows User Experience captions and tooltips.
        "Remove requirement for 4GB+ RAM, Secure Boot and TPM 2.0" => {
            "移除 4GB+ 内存、安全启动和 TPM 2.0 要求"
        }
        "It is safe to leave this option enabled even if you have a TPM or more RAM, as this option only bypasses the setup requirements and does not actually prevent Windows from using all the hardware available." => {
            "即使你有 TPM 或更大内存，也可以安全启用此选项，因为它只绕过安装要求，并不会阻止 Windows 使用所有可用硬件。"
        }
        "Remove requirement for an online Microsoft account" => "移除在线 Microsoft 账户要求",
        "For this option to work, network/Internet MUST be disconnected during installation!" => {
            "此选项生效的前提是安装期间必须断开网络/互联网连接！"
        }
        "Create a local account with username:" => "创建指定用户名的本地账户：",
        "Automatically create a local account with the specified user name, using an empty password that will need to be changed on next logon." => {
            "使用指定的用户名自动创建本地账户，密码为空，首次登录后需要更改。"
        }
        "Set regional options to the same values as this user's" => "将区域选项设置为与此用户相同",
        "Duplicate the regional settings from this PC (keyboard, timezone, currency), instead of prompting the user." => {
            "复制此电脑的区域设置（键盘、时区、货币），而不是提示用户。"
        }
        "Disable data collection (Skip privacy questions)" => "禁用数据收集（跳过隐私问题）",
        "Automatically answer 'no' to the Windows setup questions relating to the sharing of data with Microsoft, instead of prompting the user." => {
            "自动对 Windows 安装过程中与 Microsoft 共享数据相关的问题回答“否”，而不是提示用户。"
        }
        "⚠SILENTLY⚠ erase disk and install:" => "⚠静默⚠ 擦除磁盘并安装：",
        "If you use this option, please make sure to disconnect every disk from the target PC, except the one you want to install Windows on, as well as not leave the media plugged into any PC you don't want to erase." => {
            "如果使用此选项，请确保断开目标电脑上除要安装 Windows 的磁盘之外的所有磁盘，并且不要将此介质留在任何不想擦除的电脑上。"
        }
        "Disable BitLocker automatic device encryption" => "禁用 BitLocker 自动设备加密",
        "Don't encrypt the system disk, unless explicitly requested by the user." => {
            "除非用户明确要求，否则不加密系统盘。"
        }
        "QoL improvements (Don't force Copilot, OneDrive, Outlook, Fast Startup, etc.)" => {
            "体验改进（不强制启用 Copilot、OneDrive、Outlook、快速启动等）"
        }
        "\"Quality of Life\" enhancements: Disable most of the unwanted features Microsoft is trying to force onto end users." => {
            "“体验改进”增强：禁用 Microsoft 试图强加给最终用户的大部分不必要功能。"
        }
        "Use 'Windows CA 2023' signed bootloaders (Requires a compatible target PC)" => {
            "使用“Windows CA 2023”签名的引导加载程序（需要兼容的目标电脑）"
        }
        "Use this option if the system you plan to install Windows on is using fully up-to-date Secure Boot certificates. If needed, you can look into using 'Mosby' to update your system." => {
            "如果你计划安装 Windows 的系统使用完全更新的安全启动证书，请使用此选项。如有需要，可考虑使用“Mosby”更新系统。"
        }
        "Apply SkuSiPolicy.p7b on installation (See KB5042562)" => {
            "安装时应用 SkuSiPolicy.p7b（参见 KB5042562）"
        }
        "Use this option if you want to revoke additional potentially unsafe Windows bootloaders, but with the potential of also preventing standard Windows media from booting." => {
            "如果你希望撤销其他可能不安全的 Windows 引导加载程序，请使用此选项，但这也可能导致标准 Windows 介质无法启动。"
        }
        "Restrict Windows to S-Mode (INCOMPATIBLE with online account bypass)" => {
            "将 Windows 限制为 S 模式（与在线账户绕过不兼容）"
        }
        "Use this option only if you know what S-Mode is and understand that your system may be locked into S-Mode even after you completely erase and reinstall Windows." => {
            "仅当你了解什么是 S 模式，并明白即使完全擦除并重新安装 Windows 后系统仍可能锁定在 S 模式时，才使用此选项。"
        }
        "No TPM 2.0, Secure Boot, or 4 GB RAM requirement" => "无 TPM 2.0、安全启动或 4 GB 内存要求",
        "No online Microsoft account requirement" => "无需在线 Microsoft 账户",
        "This computer's regional options" => "使用此计算机的区域设置",
        "No data collection" => "禁用数据收集",
        "No BitLocker device encryption" => "禁用 BitLocker 设备加密",
        "Quality of life improvements" => "体验改进",
        "'Windows UEFI CA 2023' signed bootloaders (the target PC must trust that certificate)" => {
            "使用“Windows UEFI CA 2023”签名的引导加载程序（目标电脑必须信任该证书）"
        }
        "SkuSiPolicy.p7b applied" => "已应用 SkuSiPolicy.p7b",
        "S Mode enforced" => "已强制 S 模式",

        // Confirmation details that are complete sentences.
        "This cannot be undone." => "此操作无法撤销。",
        "Existing partitions: none found." => "现有分区：未发现。",
        "Existing partitions: 1. It will be permanently removed." => {
            "现有分区：1 个。它将被永久移除。"
        }
        "Existing partitions: unknown. Rufust could not read the partition table, so assume the drive holds data." => {
            "现有分区：未知。Rufust 无法读取分区表，请假定驱动器上有数据。"
        }
        "This is not a standard USB flash drive." => "这不是标准的 USB 闪存盘。",
        "Multiple partitions will be permanently removed." => "多个分区将被永久移除。",
        "Bad-block testing will overwrite all data and take a long time." => {
            "坏块检测将覆盖所有数据并耗费较长时间。"
        }
        "The device will be zeroed before formatting." => "设备将在格式化前被清零。",
        _ => return None,
    })
}

fn english() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        ("app.title", "Rufust"),
        ("app.subtitle", "Device Workbench"),
        ("section.device", "Drive"),
        ("section.boot", "Boot selection"),
        ("section.image", "Image options"),
        ("section.format", "Format options"),
        ("section.status", "Status"),
        ("label.device", "Device"),
        ("label.boot_type", "Boot selection"),
        ("label.partition", "Partition scheme"),
        ("label.target", "Target system"),
        ("label.filesystem", "File system"),
        ("label.cluster", "Cluster size"),
        ("label.volume", "Volume label"),
        ("label.persistence", "Persistence"),
        ("action.start", "Start"),
        ("action.cancel", "Cancel"),
        ("action.close", "Close"),
        ("action.refresh", "Refresh"),
        ("action.select_iso", "SELECT"),
        ("action.checksums", "Checksums"),
        ("action.log", "Log"),
        ("action.about", "About"),
        ("action.settings", "Settings"),
        ("action.download", "Download"),
        ("boot.disk_or_iso", "Disk or ISO image"),
        ("boot.non_bootable", "Non bootable"),
        ("boot.freedos", "FreeDOS"),
        ("confirm.write", "Write image"),
        ("confirm.format", "Format device"),
        (
            "confirm.destroy",
            "This will DESTROY all data on the selected device.",
        ),
        ("status.ready", "Ready"),
        ("status.scanning", "Scanning devices…"),
        ("status.done", "Done"),
        ("status.failed", "Failed"),
        ("status.cancelled", "Cancelled"),
        ("option.quick_format", "Quick format"),
        ("option.check_bad_blocks", "Check device for bad blocks"),
        (
            "option.create_extended",
            "Create extended label and icon files",
        ),
        ("option.verify", "Verify once written"),
        ("advanced.show_usb_hdd", "List USB hard drives"),
        (
            "advanced.show_fixed",
            "List fixed/internal disks (dangerous)",
        ),
        (
            "about.blurb",
            "Independent Linux port inspired by Rufus. GPLv3.",
        ),
        // Static window chrome, the Windows User Experience dialog, and
        // labels the app supplies from the catalog.
        ("ui.drive_properties", "Drive properties"),
        ("ui.device", "Device"),
        ("ui.select_a_device", "Select a device"),
        ("ui.no_removable_devices", "No removable devices"),
        ("ui.refresh_devices", "Refresh devices"),
        ("ui.boot_selection", "Boot selection"),
        ("ui.select_ellipsis", "Select…"),
        ("ui.select_image", "Select image"),
        ("ui.image_prefix", "Image "),
        ("ui.partition_scheme", "Partition scheme"),
        ("ui.target_system", "Target system"),
        ("ui.volume_label", "Volume label"),
        ("ui.file_system", "File system"),
        ("ui.cluster_size", "Cluster size"),
        ("ui.persistence_prefix", "Persistence ("),
        ("ui.persistence_suffix", " GB)"),
        ("ui.quick_format", "Quick format"),
        ("ui.verify_write", "Verify once written"),
        (
            "ui.extended_label",
            "Create extended label and icon files",
        ),
        ("ui.check_bad_blocks", "Check device for bad blocks"),
        ("ui.number_of_passes", "Number of passes"),
        ("ui.expert_options", "Expert options"),
        (
            "ui.expert_warning",
            "These options can expose disks that hold system data. Use only with disposable media.",
        ),
        ("ui.list_usb_hdd", "List USB hard drives"),
        (
            "ui.list_fixed_disks",
            "List fixed / internal disks (dangerous)",
        ),
        (
            "ui.old_bios_fixes",
            "Add fixes for old BIOSes (extra partition, align, etc.)",
        ),
        (
            "ui.uefi_validation",
            "Enable runtime UEFI media validation",
        ),
        (
            "ui.uefi_validation_help",
            "Install a UEFI bootloader that checks the media's files against md5sum.txt before starting the original. Applies to ISO file-copy media with a UEFI boot loader.",
        ),
        ("ui.status", "Status"),
        ("ui.size", "Size"),
        ("ui.size_unit", "Size unit"),
        ("ui.speed", "Speed"),
        ("ui.speed_unit", "Speed unit"),
        ("ui.badge_failed", "FAILED"),
        ("ui.badge_cancelled", "CANCELLED"),
        ("ui.badge_done", "DONE"),
        ("ui.badge_cancelling", "CANCELLING"),
        ("ui.badge_busy", "BUSY"),
        ("ui.badge_ready", "READY"),
        ("ui.badge_idle", "IDLE"),
        ("ui.about", "About"),
        ("ui.advanced", "Advanced"),
        ("ui.hide_expert_options", "Hide expert options"),
        ("ui.show_expert_options", "Show expert options"),
        ("ui.checksums", "Checksums"),
        ("ui.log", "Log"),
        ("ui.log_tip", "Log (Ctrl+L)"),
        ("ui.theme", "Theme"),
        ("ui.theme_prefix", "Theme: "),
        ("ui.theme_system", "System"),
        ("ui.theme_light", "Light"),
        ("ui.theme_dark", "Dark"),
        ("ui.language", "Language"),
        ("ui.language_system", "System"),
        ("ui.cancelling", "Cancelling…"),
        ("ui.cancel", "Cancel"),
        ("ui.close", "Close"),
        ("ui.write_image", "Write image"),
        ("ui.format_device", "Format device"),
        ("ui.reading_prefix", "Reading "),
        ("ui.reading_phase", "READING"),
        ("ui.checksums_of_prefix", "Checksums of "),
        ("ui.copy_all", "Copy all"),
        ("ui.save", "Save"),
        ("ui.log_empty", "Log is empty."),
        ("ui.about_rufust", "About Rufust"),
        ("ui.version_prefix", "Version "),
        (
            "ui.about_blurb",
            "Independent Linux and Windows port inspired by Rufus. Formats and writes bootable removable media under GPLv3. Not affiliated with upstream Rufus maintainers.",
        ),
        (
            "ui.privilege_note",
            "Destructive writes use a polkit-authorized helper. The desktop process never holds ambient root for raw disks.",
        ),
        (
            "ui.privilege_note_windows",
            "Destructive writes run in a separate worker that Windows elevates only after you approve it. The window itself never runs as administrator.",
        ),
        ("ui.wue_title", "Windows User Experience"),
        ("ui.wue_question", "Customize Windows installation?"),
        ("ui.wue_username", "Local account username"),
        ("ui.wue_edition", "Windows edition to install"),
        (
            "ui.wue_hint",
            "Point at or focus an option to see what it does.",
        ),
        ("ui.ok", "OK"),
        ("ui.silent_title", "Silent Windows installation"),
        ("ui.silent_heading", "⚠ Silent Windows installation"),
        (
            "ui.silent_paragraph",
            "You have selected to use the \"silent\" Windows installation option.\n\nThis is an advanced option, reserved for people who want to create media that does not prompt the user during Windows installation and therefore UNCONDITIONALLY ERASES the first detected disk on the target system. If you are not careful, using this option can result in IRREVERSIBLE DATA LOSS!\n\nYou MUST read and accept all of the following propositions to proceed:",
        ),
        (
            "ui.silent_disks",
            "I WILL ensure that all disks, except the one I want to install Windows on, are disconnected.",
        ),
        (
            "ui.silent_unplug",
            "I WILL ensure that I don't leave this media plugged on a PC I do not plan to erase.",
        ),
        (
            "ui.silent_liability",
            "I AGREE that any data loss resulting from the use of this option lies entirely with me.",
        ),
        ("ui.iso_title", "ISOHybrid image detected"),
        (
            "ui.iso_paragraph",
            "The image you have selected is an 'ISOHybrid' image. This means it can be written either in ISO Image (file copy) mode or DD Image (disk image) mode.\nRufust recommends using ISO Image mode, so that you always have full access to the drive after writing it.\nHowever, if you encounter issues during boot, you can try writing this image again in DD Image mode.\n\nPlease select the mode that you want to use to write this image:",
        ),
        ("ui.write_mode", "Write mode"),
        (
            "ui.iso_mode",
            "Write in ISO Image mode (Recommended)",
        ),
        ("ui.dd_mode", "Write in DD Image mode"),
    ])
}

fn overlay_for(locale: &str) -> Option<HashMap<&'static str, &'static str>> {
    let lang = locale.split(['_', '-']).next().unwrap_or(locale);
    match lang {
        "de" => Some(HashMap::from([
            ("app.title", "Rufust"),
            ("section.device", "Laufwerk"),
            ("section.boot", "Boot-Auswahl"),
            ("section.format", "Formatierungsoptionen"),
            ("action.start", "Start"),
            ("action.cancel", "Abbrechen"),
            ("action.close", "Schließen"),
            ("status.ready", "Bereit"),
            (
                "confirm.destroy",
                "Dadurch werden ALLE Daten auf dem gewählten Gerät ZERSTÖRT.",
            ),
        ])),
        "fr" => Some(HashMap::from([
            ("section.device", "Périphérique"),
            ("section.boot", "Type de démarrage"),
            ("section.format", "Options de formatage"),
            ("action.start", "Démarrer"),
            ("action.cancel", "Annuler"),
            ("action.close", "Fermer"),
            ("status.ready", "Prêt"),
            (
                "confirm.destroy",
                "Cela DÉTRUIRA toutes les données du périphérique sélectionné.",
            ),
        ])),
        "es" => Some(HashMap::from([
            ("section.device", "Dispositivo"),
            ("section.boot", "Tipo de arranque"),
            ("section.format", "Opciones de formato"),
            ("action.start", "Empezar"),
            ("action.cancel", "Cancelar"),
            ("action.close", "Cerrar"),
            ("status.ready", "Listo"),
            (
                "confirm.destroy",
                "Esto DESTRUIRÁ todos los datos del dispositivo seleccionado.",
            ),
        ])),
        "pt" | "pt_BR" => Some(HashMap::from([
            ("section.device", "Dispositivo"),
            ("action.start", "Iniciar"),
            ("action.cancel", "Cancelar"),
            ("status.ready", "Pronto"),
        ])),
        "zh" => Some(chinese()),
        "ru" => Some(HashMap::from([
            ("section.device", "Устройство"),
            ("section.boot", "Тип загрузки"),
            ("section.format", "Параметры форматирования"),
            ("action.start", "Старт"),
            ("action.cancel", "Отмена"),
            ("action.close", "Закрыть"),
            ("status.ready", "Готово"),
        ])),
        "ar" => Some(HashMap::from([
            ("section.device", "الجهاز"),
            ("action.start", "ابدأ"),
            ("action.cancel", "إلغاء"),
            ("status.ready", "جاهز"),
        ])),
        _ => None,
    }
}

/// Complete Simplified Chinese catalog.
fn chinese() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        ("app.title", "Rufust"),
        ("app.subtitle", "设备工作台"),
        ("section.device", "驱动器"),
        ("section.boot", "启动选择"),
        ("section.image", "镜像选项"),
        ("section.format", "格式化选项"),
        ("section.status", "状态"),
        ("label.device", "设备"),
        ("label.boot_type", "启动选择"),
        ("label.partition", "分区方案"),
        ("label.target", "目标系统"),
        ("label.filesystem", "文件系统"),
        ("label.cluster", "簇大小"),
        ("label.volume", "卷标"),
        ("label.persistence", "持久化"),
        ("action.start", "开始"),
        ("action.cancel", "取消"),
        ("action.close", "关闭"),
        ("action.refresh", "刷新"),
        ("action.select_iso", "选择"),
        ("action.checksums", "校验和"),
        ("action.log", "日志"),
        ("action.about", "关于"),
        ("action.settings", "设置"),
        ("action.download", "下载"),
        ("boot.disk_or_iso", "磁盘或 ISO 镜像"),
        ("boot.non_bootable", "非启动"),
        ("boot.freedos", "FreeDOS"),
        ("confirm.write", "写入镜像"),
        ("confirm.format", "格式化设备"),
        (
            "confirm.destroy",
            "这将销毁所选设备上的全部数据。",
        ),
        ("status.ready", "就绪"),
        ("status.scanning", "正在扫描设备…"),
        ("status.done", "完成"),
        ("status.failed", "失败"),
        ("status.cancelled", "已取消"),
        ("option.quick_format", "快速格式化"),
        ("option.check_bad_blocks", "检查设备坏块"),
        (
            "option.create_extended",
            "创建扩展标签和图标文件",
        ),
        ("option.verify", "写入后校验"),
        ("advanced.show_usb_hdd", "列出 USB 硬盘"),
        (
            "advanced.show_fixed",
            "列出固定/内置磁盘（危险）",
        ),
        (
            "about.blurb",
            "受 Rufus 启发的独立 Linux 移植版。GPLv3。",
        ),
        ("ui.drive_properties", "驱动器属性"),
        ("ui.device", "设备"),
        ("ui.select_a_device", "选择设备"),
        ("ui.no_removable_devices", "没有可移动设备"),
        ("ui.refresh_devices", "刷新设备"),
        ("ui.boot_selection", "启动选择"),
        ("ui.select_ellipsis", "选择…"),
        ("ui.select_image", "选择镜像"),
        ("ui.image_prefix", "镜像 "),
        ("ui.partition_scheme", "分区方案"),
        ("ui.target_system", "目标系统"),
        ("ui.volume_label", "卷标"),
        ("ui.file_system", "文件系统"),
        ("ui.cluster_size", "簇大小"),
        ("ui.persistence_prefix", "持久化 ("),
        ("ui.persistence_suffix", " GB)"),
        ("ui.quick_format", "快速格式化"),
        ("ui.verify_write", "写入后校验"),
        (
            "ui.extended_label",
            "创建扩展标签和图标文件",
        ),
        ("ui.check_bad_blocks", "检查设备坏块"),
        ("ui.number_of_passes", "检测遍数"),
        ("ui.expert_options", "专家选项"),
        (
            "ui.expert_warning",
            "这些选项可能会暴露存放系统数据的磁盘。请仅在一次性介质上使用。",
        ),
        ("ui.list_usb_hdd", "列出 USB 硬盘"),
        (
            "ui.list_fixed_disks",
            "列出固定/内置磁盘（危险）",
        ),
        (
            "ui.old_bios_fixes",
            "添加针对旧 BIOS 的修复（额外分区、对齐等）",
        ),
        (
            "ui.uefi_validation",
            "启用运行时 UEFI 介质校验",
        ),
        (
            "ui.uefi_validation_help",
            "安装一个 UEFI 引导加载程序，在启动原始引导程序前按 md5sum.txt 校验介质中的文件。适用于带 UEFI 引导加载程序的 ISO 文件复制介质。",
        ),
        ("ui.status", "状态"),
        ("ui.size", "大小"),
        ("ui.size_unit", "大小单位"),
        ("ui.speed", "速度"),
        ("ui.speed_unit", "速度单位"),
        ("ui.badge_failed", "失败"),
        ("ui.badge_cancelled", "已取消"),
        ("ui.badge_done", "已完成"),
        ("ui.badge_cancelling", "正在取消"),
        ("ui.badge_busy", "忙碌"),
        ("ui.badge_ready", "就绪"),
        ("ui.badge_idle", "空闲"),
        ("ui.about", "关于"),
        ("ui.advanced", "高级"),
        ("ui.hide_expert_options", "隐藏专家选项"),
        ("ui.show_expert_options", "显示专家选项"),
        ("ui.checksums", "校验和"),
        ("ui.log", "日志"),
        ("ui.log_tip", "日志 (Ctrl+L)"),
        ("ui.theme", "主题"),
        ("ui.theme_prefix", "主题: "),
        ("ui.theme_system", "跟随系统"),
        ("ui.theme_light", "浅色"),
        ("ui.theme_dark", "深色"),
        ("ui.language", "语言"),
        ("ui.language_system", "跟随系统"),
        ("ui.cancelling", "正在取消…"),
        ("ui.cancel", "取消"),
        ("ui.close", "关闭"),
        ("ui.write_image", "写入镜像"),
        ("ui.format_device", "格式化设备"),
        ("ui.reading_prefix", "正在读取 "),
        ("ui.reading_phase", "读取中"),
        ("ui.checksums_of_prefix", "校验和："),
        ("ui.copy_all", "全部复制"),
        ("ui.save", "保存"),
        ("ui.log_empty", "日志为空。"),
        ("ui.about_rufust", "关于 Rufust"),
        ("ui.version_prefix", "版本 "),
        (
            "ui.about_blurb",
            "受 Rufus 启发的独立 Linux 和 Windows 移植版。在 GPLv3 下格式化并写入可启动可移动介质。与上游 Rufus 维护者无关。",
        ),
        (
            "ui.privilege_note",
            "破坏性写入通过经 polkit 授权的助手完成。桌面进程对原始磁盘从不持有常驻 root 权限。",
        ),
        (
            "ui.privilege_note_windows",
            "破坏性写入在单独的辅助进程中执行，Windows 仅在你批准后提升该进程权限。窗口本身从不以管理员身份运行。",
        ),
        ("ui.wue_title", "Windows 用户体验"),
        ("ui.wue_question", "自定义 Windows 安装？"),
        ("ui.wue_username", "本地账户用户名"),
        ("ui.wue_edition", "要安装的 Windows 版本"),
        (
            "ui.wue_hint",
            "指向或聚焦某个选项可查看其功能说明。",
        ),
        ("ui.ok", "确定"),
        ("ui.silent_title", "静默安装 Windows"),
        ("ui.silent_heading", "⚠ 静默安装 Windows"),
        (
            "ui.silent_paragraph",
            "你已选择使用“静默”Windows 安装选项。\n\n这是一个高级选项，适用于希望制作在 Windows 安装过程中不提示用户的介质，因此会无条件擦除目标系统上检测到的第一块磁盘。如果不谨慎使用，此选项可能导致不可逆的数据丢失！\n\n你必须阅读并接受以下所有条款才能继续：",
        ),
        (
            "ui.silent_disks",
            "我保证除要安装 Windows 的磁盘外，所有其他磁盘均已断开连接。",
        ),
        (
            "ui.silent_unplug",
            "我保证不会将此介质留在我不打算擦除的电脑上。",
        ),
        (
            "ui.silent_liability",
            "我同意因此选项造成的任何数据丢失完全由我负责。",
        ),
        ("ui.iso_title", "检测到 ISOHybrid 镜像"),
        (
            "ui.iso_paragraph",
            "你选择的镜像是一个“ISOHybrid”镜像。这意味着它既可以按 ISO 镜像（文件复制）模式写入，也可以按 DD 镜像（磁盘镜像）模式写入。\nRufust 建议使用 ISO 镜像模式，这样写入后你可以完全访问驱动器。\n但是，如果你在启动时遇到问题，可以尝试以 DD 镜像模式重新写入此镜像。\n\n请选择要用于写入此镜像的模式：",
        ),
        ("ui.write_mode", "写入模式"),
        ("ui.iso_mode", "以 ISO 镜像模式写入（推荐）"),
        ("ui.dd_mode", "以 DD 镜像模式写入"),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_has_title() {
        let cat = load("en");
        assert_eq!(cat.get("app.title"), "Rufust");
    }

    #[test]
    fn fallback_to_key() {
        let cat = load("en");
        assert_eq!(cat.get("missing.key"), "missing.key");
    }

    #[test]
    fn german_overlay() {
        let cat = load("de");
        assert_eq!(cat.get("action.cancel"), "Abbrechen");
        // Untranslated keys fall back to English base.
        assert_eq!(cat.get("app.subtitle"), "Device Workbench");
    }

    #[test]
    fn chinese_overlay_is_complete() {
        let cat = load("zh_CN");
        assert_eq!(cat.get("app.subtitle"), "设备工作台");
        assert_eq!(cat.get("ui.drive_properties"), "驱动器属性");
        assert_eq!(cat.get("ui.cancel"), "取消");
        assert_eq!(cat.get("ui.wue_title"), "Windows 用户体验");
        // Every base key has a Chinese translation, except proper names and
        // unit suffixes that read the same in both languages.
        let en = load("en");
        for key in en.strings.keys() {
            if matches!(
                *key,
                "app.title" | "boot.freedos" | "ui.persistence_suffix"
            ) {
                continue;
            }
            let english = en.strings.get(*key).copied();
            let chinese = cat.strings.get(*key).copied();
            assert!(
                chinese.is_some() && chinese != english,
                "Chinese catalog still has English for {key}"
            );
        }
    }

    #[test]
    fn chinese_phrases_translate_known_sentences_only() {
        assert_eq!(phrase("zh_CN", "Write image"), Some("写入镜像"));
        assert_eq!(phrase("zh_CN", "Super Floppy Disk"), Some("超级软盘"));
        assert_eq!(phrase("zh_CN", "GPT"), None);
        assert_eq!(phrase("en", "Write image"), None);
        assert_eq!(phrase("de", "Write image"), None);
    }
}
