//! Read-only Android runtime host diagnostics.
//!
//! This module does not install packages, load kernel modules, change permissions,
//! start Android, or launch the game. It only inspects the current host.

use std::path::{Path, PathBuf};
use std::os::unix::fs::FileTypeExt;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Ready,
    Warning,
    Missing,
    Blocked,
}

impl CheckStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "OK",
            Self::Warning => "ATENÇÃO",
            Self::Missing => "AUSENTE",
            Self::Blocked => "BLOQUEADO",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCheck {
    pub name: &'static str,
    pub status: CheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndroidHostReport {
    pub architecture: String,
    pub session_type: String,
    pub memory_total_mib: Option<u64>,
    pub memory_available_mib: Option<u64>,
    pub disk_path: PathBuf,
    pub disk_available_mib: Option<u64>,
    pub checks: Vec<HostCheck>,
    pub acl_binary: Option<PathBuf>,
    pub waydroid_binary: Option<PathBuf>,
    pub android_emulator_binary: Option<PathBuf>,
    pub adb_binary: Option<PathBuf>,
    pub nested_wayland_binary: Option<PathBuf>,
    pub cage_binary: Option<PathBuf>,
}

impl AndroidHostReport {
    /// Formats diagnostics without implying that any backend is already usable.
    pub fn format_text(&self) -> String {
        let mut output = String::from("DIAGNÓSTICO DO HOST ANDROID\n\n");
        output.push_str(&format!("Arquitetura: {}\n", self.architecture));
        output.push_str(&format!("Sessão gráfica: {}\n", self.session_type));
        output.push_str(&format!("Disco verificado: {}\n", self.disk_path.display()));
        match self.disk_available_mib {
            Some(available) => output.push_str(&format!("Espaço livre: {} MiB\n", available)),
            None => output.push_str("Espaço livre: informação indisponível\n"),
        }
        match (self.memory_total_mib, self.memory_available_mib) {
            (Some(total), Some(available)) => {
                output.push_str(&format!(
                    "Memória: {} MiB total / {} MiB disponível\n",
                    total, available
                ));
            }
            _ => output.push_str("Memória: informação indisponível\n"),
        }

        output.push_str("\nVERIFICAÇÕES\n");
        for check in &self.checks {
            output.push_str(&format!(
                "[{}] {}\n{}\n",
                check.status.label(),
                check.name,
                check.detail
            ));
        }

        output.push_str("\nBACKENDS DETECTADOS\n");
        output.push_str(&format!(
            "ACL (experimental): {}\n",
            display_path(self.acl_binary.as_deref())
        ));
        output.push_str(&format!(
            "Waydroid: {}\n",
            display_path(self.waydroid_binary.as_deref())
        ));
        output.push_str(&format!(
            "Android Emulator: {}\n",
            display_path(self.android_emulator_binary.as_deref())
        ));
        output.push_str(&format!(
            "ADB: {}\n",
            display_path(self.adb_binary.as_deref())
        ));
        output.push_str(&format!(
            "Weston: {}\n",
            display_path(self.nested_wayland_binary.as_deref())
        ));
        output.push_str(&format!(
            "Cage: {}\n",
            display_path(self.cage_binary.as_deref())
        ));
        output.push_str(
            "\nEste relatório é somente diagnóstico. Nenhum backend foi iniciado ou aprovado automaticamente.\n",
        );
        output
    }
}

/// Inspects the current Linux host. All probes are read-only.
pub fn inspect_host() -> AndroidHostReport {
    let architecture = std::env::consts::ARCH.to_string();
    let session_type = detect_session_type();
    let (memory_total_mib, memory_available_mib) = read_memory_mib();
    let disk_path = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let disk_available_mib = read_disk_available_mib(&disk_path);

    let kvm_available = Path::new("/dev/kvm").exists();
    let binder_device_available = binder_device_available();
    let binder_module_present = Path::new("/sys/module/binder_linux").exists()
        || Path::new("/sys/module/binder").exists();

    let acl_binary = find_executable("acl");
    let waydroid_binary = find_executable("waydroid");
    let android_emulator_binary = find_executable("emulator");
    let adb_binary = find_executable("adb");
    let nested_wayland_binary = find_executable("weston");
    let cage_binary = find_executable("cage");

    let wayland_session = session_type.eq_ignore_ascii_case("wayland");
    let vulkan_icd_available = vulkan_icd_available();

    let mut checks = Vec::new();
    checks.push(HostCheck {
        name: "Arquitetura da CPU",
        status: match architecture.as_str() {
            "x86_64" | "aarch64" => CheckStatus::Ready,
            _ => CheckStatus::Blocked,
        },
        detail: format!(
            "{}. A compatibilidade final depende da imagem Android e do backend.",
            architecture
        ),
    });
    checks.push(HostCheck {
        name: "Android Compatibility Layer (ACL)",
        status: if acl_binary.is_some() {
            CheckStatus::Warning
        } else {
            CheckStatus::Missing
        },
        detail: match &acl_binary {
            Some(path) => format!(
                "Executável encontrado em {}. Isso não comprova compatibilidade com APKs ou Minecraft. O ACL ainda é experimental, exige Wayland e lista Binder/IPC como ausente.",
                path.display()
            ),
            None => "Executável 'acl' não encontrado no PATH. O ACL é apenas um candidato experimental; exige Wayland e ainda lista Binder/IPC como ausente.".to_string(),
        },
    });
    checks.push(HostCheck {
        name: "Virtualização KVM",
        status: if kvm_available {
            CheckStatus::Ready
        } else {
            CheckStatus::Missing
        },
        detail: if kvm_available {
            "/dev/kvm foi encontrado; o acesso do usuário e a aceleração real ainda precisam ser testados.".to_string()
        } else {
            "/dev/kvm não foi encontrado; o Android Emulator pode ficar sem aceleração de hardware.".to_string()
        },
    });
    checks.push(HostCheck {
        name: "Binder / BinderFS",
        status: if binder_device_available {
            CheckStatus::Ready
        } else if binder_module_present {
            CheckStatus::Warning
        } else {
            CheckStatus::Missing
        },
        detail: if binder_device_available {
            "Foi encontrado ao menos um dispositivo Binder.".to_string()
        } else if binder_module_present {
            "O módulo Binder aparece no sistema, mas nenhum dispositivo Binder foi encontrado.".to_string()
        } else {
            "Nenhum dispositivo ou módulo Binder foi detectado. O Waydroid normalmente depende desse recurso.".to_string()
        },
    });
    checks.push(HostCheck {
        name: "Sessão gráfica",
        status: if wayland_session {
            CheckStatus::Ready
        } else if session_type.eq_ignore_ascii_case("x11") {
            CheckStatus::Warning
        } else {
            CheckStatus::Missing
        },
        detail: match session_type.as_str() {
            "wayland" => "Sessão Wayland detectada.".to_string(),
            "x11" => "Sessão X11 detectada. Waydroid pode exigir um compositor Wayland separado; isso ainda precisa ser validado.".to_string(),
            _ => "Não foi possível identificar uma sessão Wayland ou X11.".to_string(),
        },
    });
    checks.push(HostCheck {
        name: "Driver Vulkan",
        status: if vulkan_icd_available {
            CheckStatus::Ready
        } else {
            CheckStatus::Warning
        },
        detail: if vulkan_icd_available {
            "Foi encontrado ao menos um manifesto ICD Vulkan; isso não confirma aceleração 3D funcional.".to_string()
        } else {
            "Nenhum manifesto ICD Vulkan foi encontrado nos diretórios padrão.".to_string()
        },
    });
    checks.push(HostCheck {
        name: "Espaço em disco",
        status: if disk_available_mib.is_some() { CheckStatus::Ready } else { CheckStatus::Warning },
        detail: match disk_available_mib {
            Some(available) => format!("{} MiB livres em {}. O tamanho necessário depende da imagem Android escolhida.", available, disk_path.display()),
            None => format!("Não foi possível consultar o espaço livre em {}.", disk_path.display()),
        },
    });
    checks.push(HostCheck {
        name: "Memória",
        status: match (memory_total_mib, memory_available_mib) {
            (Some(total), Some(available)) if total > 0 && available > 0 => CheckStatus::Ready,
            _ => CheckStatus::Warning,
        },
        detail: "Valores lidos de /proc/meminfo; os requisitos variam conforme a imagem e o backend.".to_string(),
    });

    AndroidHostReport {
        architecture,
        session_type,
        memory_total_mib,
        memory_available_mib,
        disk_path,
        disk_available_mib,
        checks,
        acl_binary,
        waydroid_binary,
        android_emulator_binary,
        adb_binary,
        nested_wayland_binary,
        cage_binary,
    }
}

fn detect_session_type() -> String {
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    if !session.trim().is_empty() {
        return session.trim().to_lowercase();
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return "wayland".to_string();
    }
    if std::env::var_os("DISPLAY").is_some() {
        return "x11".to_string();
    }
    "desconhecida".to_string()
}

fn binder_device_available() -> bool {
    [
        "/dev/binder",
        "/dev/hwbinder",
        "/dev/vndbinder",
        "/dev/binderfs/binder",
    ]
    .iter()
    .any(|path| {
        std::fs::metadata(path)
            .map(|metadata| metadata.file_type().is_char_device())
            .unwrap_or(false)
    })
}

fn vulkan_icd_available() -> bool {
    ["/usr/share/vulkan/icd.d", "/etc/vulkan/icd.d"]
        .iter()
        .any(|directory| {
            std::fs::read_dir(directory)
                .ok()
                .is_some_and(|entries| {
                    entries.flatten().any(|entry| {
                        entry.path().extension().is_some_and(|extension| extension == "json")
                    })
                })
        })
}

fn read_memory_mib() -> (Option<u64>, Option<u64>) {
    let Ok(contents) = std::fs::read_to_string("/proc/meminfo") else {
        return (None, None);
    };
    let total = parse_meminfo_kib(&contents, "MemTotal").map(|kib| kib / 1024);
    let available = parse_meminfo_kib(&contents, "MemAvailable").map(|kib| kib / 1024);
    (total, available)
}

fn read_disk_available_mib(path: &Path) -> Option<u64> {
    let output = Command::new("df").arg("-Pk").arg(path).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let available_kib = parse_df_available_kib(&String::from_utf8_lossy(&output.stdout))?;
    Some(available_kib / 1024)
}

fn parse_df_available_kib(contents: &str) -> Option<u64> {
    contents.lines().last()?.split_whitespace().nth(3)?.parse().ok()
}

fn parse_meminfo_kib(contents: &str, key: &str) -> Option<u64> {
    contents.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name != key {
            return None;
        }
        value.split_whitespace().next()?.parse().ok()
    })
}

fn find_executable(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    find_executable_in_path(name, &path)
}

fn find_executable_in_path(name: &str, path: &std::ffi::OsStr) -> Option<PathBuf> {
    std::env::split_paths(path)
        .map(|directory| directory.join(name))
        .find(|candidate| is_executable_file(candidate))
}

fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    std::fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

fn display_path(path: Option<&Path>) -> String {
    path.map(|value| value.display().to_string())
        .unwrap_or_else(|| "não encontrado".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn parses_memory_values_in_kibibytes() {
        let data = "MemTotal:       8000000 kB\nMemAvailable:   4000000 kB\n";
        assert_eq!(parse_meminfo_kib(data, "MemTotal"), Some(8_000_000));
        assert_eq!(parse_meminfo_kib(data, "MemAvailable"), Some(4_000_000));
        assert_eq!(parse_meminfo_kib(data, "SwapTotal"), None);
    }

    #[test]
    fn parses_available_disk_blocks_from_df_output() {
        let output = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/sda1 1000000 250000 750000 25% /\n";
        assert_eq!(parse_df_available_kib(output), Some(750_000));
        assert_eq!(parse_df_available_kib(""), None);
    }

    #[test]
    fn executable_lookup_uses_only_executable_files() {
        let base = std::env::temp_dir().join(format!("minelaucher-android-probe-{}", std::process::id()));
        let bin = base.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let tool = bin.join("fake-tool");
        std::fs::write(&tool, b"test").unwrap();

        let mut permissions = std::fs::metadata(&tool).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&tool, permissions).unwrap();

        let path = std::env::join_paths([bin.as_os_str()]).unwrap();
        assert_eq!(
            find_executable_in_path("fake-tool", &path),
            Some(tool.clone())
        );
        assert_eq!(find_executable_in_path("missing-tool", OsStr::new("")), None);

        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn report_never_claims_a_backend_is_ready() {
        let report = AndroidHostReport {
            architecture: "x86_64".to_string(),
            session_type: "x11".to_string(),
            memory_total_mib: Some(7680),
            memory_available_mib: Some(4096),
            disk_path: PathBuf::from("/tmp"),
            disk_available_mib: Some(1024),
            checks: Vec::new(),
            acl_binary: None,
            waydroid_binary: None,
            android_emulator_binary: None,
            adb_binary: None,
            nested_wayland_binary: None,
            cage_binary: None,
        };
        assert!(report.format_text().contains("Nenhum backend foi iniciado ou aprovado"));
    }
}
