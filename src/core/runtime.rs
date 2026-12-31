//! Runtime discovery and edition diagnostics for the independent MineLaucher engine.
//!
//! This module is intentionally read-only. It never downloads Minecraft, changes
//! another launcher, or treats a local executable as proof of ownership.

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::download::{DownloadConfig, DownloadManager};
use super::installation::{detect_bedrock_environment, InstallStatus};
use super::paths::LauncherPaths;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEdition {
    Trial,
    Full,
}

impl GameEdition {
    pub fn id(self) -> &'static str {
        match self {
            Self::Trial => "trial",
            Self::Full => "full",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Trial => "Minecraft de avaliação",
            Self::Full => "Minecraft completo",
        }
    }

    pub fn folder_name(self) -> &'static str {
        self.id()
    }

    pub fn from_id(value: &str) -> Self {
        if value.trim().eq_ignore_ascii_case("full") {
            Self::Full
        } else {
            Self::Trial
        }
    }

    fn override_env(self) -> &'static str {
        match self {
            Self::Trial => "MINELAUCHER_TRIAL_EXE",
            Self::Full => "MINELAUCHER_FULL_EXE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckLevel {
    Ready,
    Warning,
    Missing,
    Blocked,
}

impl CheckLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "OK",
            Self::Warning => "ATENÇÃO",
            Self::Missing => "AUSENTE",
            Self::Blocked => "PENDENTE",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeCheck {
    pub name: &'static str,
    pub level: CheckLevel,
    pub detail: String,
}

/// A fully described UMU invocation. It is data only: this type deliberately
/// exposes no spawn method. The caller must add a verified Microsoft access
/// decision before any process can be started.
#[derive(Debug, Clone)]
pub struct LaunchPlan {
    pub program: PathBuf,
    pub arguments: Vec<OsString>,
    pub working_directory: PathBuf,
    pub environment: BTreeMap<OsString, OsString>,
    pub wine_prefix: PathBuf,
    pub proton_path: PathBuf,
    pub edition: GameEdition,
}

impl LaunchPlan {
    pub fn command_preview(&self) -> String {
        format!(
            "{} {}",
            self.program.display(),
            self.arguments.iter()
                .map(|arg| shell_preview(arg))
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
}

fn shell_preview(value: &OsString) -> String {
    let text = value.to_string_lossy();
    if text.chars().all(|ch| ch.is_ascii_alphanumeric() || "/._-".contains(ch)) {
        text.into_owned()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeReport {
    pub edition: GameEdition,
    pub checks: Vec<RuntimeCheck>,
    pub umu_run: Option<PathBuf>,
    pub umu_works: bool,
    pub game_executable: Option<PathBuf>,
    pub proton_path: Option<PathBuf>,
    pub launch_plan: Option<LaunchPlan>,
    pub legacy_launcher_installed: bool,
}

impl RuntimeReport {
    /// True only when the host runner and the selected edition's executable exist.
    /// This does not imply that Microsoft has authorized the account or game.
    pub fn runtime_files_ready(&self) -> bool {
        self.launch_plan.is_some()
    }

    pub fn summary(&self) -> &'static str {
        if self.runtime_files_ready() {
            "Arquivos do runtime encontrados. A autenticação e a licença ainda precisam ser verificadas."
        } else {
            "Ainda faltam componentes para preparar a inicialização independente."
        }
    }

    pub fn format_text(&self) -> String {
        let mut output = format!("DIAGNÓSTICO — {}\n\n", self.edition.title());
        for check in &self.checks {
            output.push_str(&format!(
                "[{}] {}\n{}\n\n",
                check.level.label(),
                check.name,
                check.detail
            ));
        }

        output.push_str(
            "SEGURANÇA DE ACESSO\n[PENDENTE] A autenticação Microsoft e a validação oficial da licença ainda não estão conectadas. Por isso, o MineLaucher não libera a inicialização independente nesta etapa.\n\n"
        );
        if let Some(plan) = &self.launch_plan {
            output.push_str("\nPLANO DE EXECUÇÃO (NÃO INICIADO)\n");
            output.push_str(&format!("Programa: {}\n", plan.program.display()));
            output.push_str(&format!("Prefixo isolado: {}\n", plan.wine_prefix.display()));
            output.push_str(&format!("Engine Proton: {}\n", plan.proton_path.display()));
            output.push_str(&format!("Diretório de trabalho: {}\n", plan.working_directory.display()));
            output.push_str(&format!("Comando: {}\n", plan.command_preview()));
            output.push_str("A execução continua bloqueada até a autenticação Microsoft e a licença serem verificadas.\n\n");
        }
        output.push_str(self.summary());
        output
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeManager {
    paths: LauncherPaths,
}

impl RuntimeManager {
    pub fn new(paths: LauncherPaths) -> Self {
        Self { paths }
    }

    /// Reads the last selected edition. Evaluation is the safe first-run default.
    pub fn preferred_edition(&self) -> GameEdition {
        let preference = self.paths.config_dir.join("selected-edition");
        let value = fs::read_to_string(preference).unwrap_or_default();
        GameEdition::from_id(&value)
    }

    pub fn set_preferred_edition(&self, edition: GameEdition) -> Result<(), String> {
        fs::create_dir_all(&self.paths.config_dir).map_err(|error| error.to_string())?;
        fs::write(self.paths.config_dir.join("selected-edition"), edition.id())
            .map_err(|error| error.to_string())
    }

    /// Saves a user-selected executable path without copying or modifying the game.
    pub fn set_game_executable(&self, edition: GameEdition, path: &Path) -> Result<PathBuf, String> {
        if !is_game_executable(path) {
            return Err("Selecione Minecraft.Windows.exe ou Minecraft.exe.".to_string());
        }
        let canonical = path.canonicalize().map_err(|error| error.to_string())?;
        let config_dir = self.paths.config_dir.join("game-paths");
        fs::create_dir_all(&config_dir).map_err(|error| error.to_string())?;
        fs::write(config_dir.join(format!("{}.txt", edition.id())), canonical.as_os_str().to_string_lossy().as_bytes())
            .map_err(|error| error.to_string())?;
        Ok(canonical)
    }

    pub fn inspect(&self, edition: GameEdition) -> RuntimeReport {
        let mut checks = Vec::new();

        // Construct the shared HTTP client without starting network activity.
        // Official package URLs and checksums must come from a verified catalog.
        checks.push(match DownloadManager::new(DownloadConfig::default()) {
            Ok(_) => RuntimeCheck {
                name: "Motor de downloads",
                level: CheckLevel::Ready,
                detail: format!("Cliente HTTP inicializado com limite de {} transferências simultâneas. Nenhum arquivo foi baixado; o catálogo oficial de pacotes ainda precisa ser configurado.", DownloadConfig::default().max_concurrent),
            },
            Err(error) => RuntimeCheck {
                name: "Motor de downloads",
                level: CheckLevel::Blocked,
                detail: format!("Não foi possível inicializar o cliente de downloads: {error}"),
            },
        });

        // Host checks come first so missing game files do not hide a host that
        // cannot run the selected compatibility engine at all.
        checks.push(Self::host_architecture_check());
        checks.push(Self::distribution_check());
        checks.push(Self::vulkan_driver_check());

        let umu_run = self.find_umu();
        let umu_probe = umu_run.as_deref().map(probe_umu);
        let umu_works = matches!(umu_probe.as_ref(), Some(Ok(_)));
        checks.push(match (&umu_run, umu_probe) {
            (Some(path), Some(Ok(detail))) => RuntimeCheck {
                name: "UMU / Proton",
                level: CheckLevel::Ready,
                detail: format!(
                    "umu-run respondeu ao teste --help em {}. {}. A presença do CLI ainda não confirma que o Proton terminou de baixar.",
                    path.display(),
                    detail
                ),
            },
            (Some(path), Some(Err(error))) => RuntimeCheck {
                name: "UMU / Proton",
                level: CheckLevel::Warning,
                detail: format!("O arquivo existe em {}, mas o teste de execução falhou: {error}", path.display()),
            },
            _ => RuntimeCheck {
                name: "UMU / Proton",
                level: CheckLevel::Missing,
                detail: format!(
                    "umu-run não foi encontrado em {} nem no PATH. A pasta interna fica reservada para o runtime gerenciado.",
                    self.managed_umu_path().display()
                ),
            },
        });

        let game_executable = self.find_game_executable(edition);
        checks.push(match &game_executable {
            Some(path) => RuntimeCheck {
                name: "Arquivos do Minecraft",
                level: CheckLevel::Ready,
                detail: format!(
                    "Executável localizado em {}. Isso confirma apenas a presença do arquivo, não a licença.",
                    path.display()
                ),
            },
            None => RuntimeCheck {
                name: "Arquivos do Minecraft",
                level: CheckLevel::Missing,
                detail: format!(
                    "Nenhum executável conhecido foi encontrado. Pasta esperada: {}. Você também pode definir {} com o caminho de uma instalação oficial compatível.",
                    self.edition_dir(edition).display(),
                    edition.override_env()
                ),
            },
        });

        let proton_path = self.find_proton();
        checks.push(match &proton_path {
            Some(path) => RuntimeCheck {
                name: "Engine Proton / WineGDK",
                level: CheckLevel::Ready,
                detail: format!(
                    "Engine personalizado encontrado em {}. Confirme que esta build é compatível com Bedrock/GDK; o caminho detectado não garante compatibilidade.",
                    path.display()
                ),
            },
            None => RuntimeCheck {
                name: "Engine Proton / WineGDK",
                level: CheckLevel::Warning,
                detail: format!(
                    "Nenhum engine foi configurado. Defina MINELAUCHER_PROTON_PATH ou coloque uma build compatível com Bedrock em {}. O Proton padrão do UMU não será considerado compatível automaticamente.",
                    self.managed_proton_path().display()
                ),
            },
        });

        let launch_plan = match (&umu_run, umu_works, &game_executable, &proton_path) {
            (Some(program), true, Some(executable), Some(proton)) => {
                let plan = build_launch_plan(
                    program,
                    executable,
                    proton,
                    edition,
                    self.prefix_dir(edition),
                );

                checks.push(RuntimeCheck {
                    name: "Plano de execução UMU",
                    level: CheckLevel::Ready,
                    detail: format!(
                        "Comando preparado para {}. Prefixo exclusivo: {}. Ainda não foi executado.",
                        edition.title(),
                        plan.wine_prefix.display()
                    ),
                });

                Some(plan)
            }
            _ => {
                checks.push(RuntimeCheck {
                    name: "Plano de execução UMU",
                    level: CheckLevel::Missing,
                    detail: "O plano será criado quando UMU responder ao teste, um engine Proton/WineGDK compatível estiver configurado e o executável da edição for localizado.".to_string(),
                });
                None
            }
        };

        let legacy_launcher_installed = matches!(
            detect_bedrock_environment().status,
            InstallStatus::Detected
        );
        checks.push(RuntimeCheck {
            name: "Compatibilidade BedrockOnLinux",
            level: if legacy_launcher_installed {
                CheckLevel::Ready
            } else {
                CheckLevel::Warning
            },
            detail: if legacy_launcher_installed {
                "A instalação Flatpak do BedrockOnLinux foi detectada. Ela continua disponível como integração legada, separada do motor independente.".to_string()
            } else {
                "BedrockOnLinux não foi detectado. O motor independente não depende desse aplicativo.".to_string()
            },
        });

        checks.push(RuntimeCheck {
            name: "Autenticação e licença",
            level: CheckLevel::Blocked,
            detail: "Ainda não conectadas. O login Microsoft, Xbox Live/XSTS e a validação de acesso ao Minecraft precisam ser concluídos antes de liberar Jogar.".to_string(),
        });

        RuntimeReport {
            edition,
            checks,
            umu_run,
            umu_works,
            game_executable,
            proton_path,
            launch_plan,
            legacy_launcher_installed,
        }
    }

    pub fn edition_dir(&self, edition: GameEdition) -> PathBuf {
        self.paths.data_dir.join("games").join(edition.folder_name())
    }

    pub fn prefix_dir(&self, edition: GameEdition) -> PathBuf {
        self.paths.data_dir.join("prefixes").join(edition.folder_name())
    }

    /// Location reserved for a launcher-managed UMU installation.
    pub fn managed_umu_path(&self) -> PathBuf {
        self.paths.data_dir.join("runtime").join("umu").join("umu-run")
    }

    /// Location reserved for a Bedrock-compatible Proton/GDK engine.
    pub fn managed_proton_path(&self) -> PathBuf {
        self.paths.data_dir.join("runtime").join("proton")
    }

    fn find_proton(&self) -> Option<PathBuf> {
        if let Some(configured) = env::var_os("MINELAUCHER_PROTON_PATH") {
            let path = PathBuf::from(configured);
            if path.is_dir() {
                return path.canonicalize().ok().or(Some(path));
            }
        }

        let managed = self.managed_proton_path();
        if managed.is_dir() {
            return managed.canonicalize().ok().or(Some(managed));
        }
        None
    }

    fn find_umu(&self) -> Option<PathBuf> {
        let managed = self.managed_umu_path();
        if is_executable_file(&managed) {
            return managed.canonicalize().ok().or(Some(managed));
        }
        find_executable("umu-run")
    }

    fn host_architecture_check() -> RuntimeCheck {
        let arch = env::consts::ARCH;
        let (level, detail) = match arch {
            "x86_64" => (
                CheckLevel::Ready,
                "Arquitetura x86_64 detectada. É a plataforma-alvo mais comum para os runtimes Bedrock/Proton no Linux.".to_string(),
            ),
            "aarch64" => (
                CheckLevel::Warning,
                "ARM64 detectado. A execução pode exigir tradução x86_64 e um runtime compatível; ainda não é considerada validada pelo MineLaucher.".to_string(),
            ),
            _ => (
                CheckLevel::Blocked,
                format!("Arquitetura {arch} não possui suporte validado pelo MineLaucher."),
            ),
        };
        RuntimeCheck { name: "Arquitetura da CPU", level, detail }
    }

    fn distribution_check() -> RuntimeCheck {
        match crate::platform::distro::LinuxDistribution::detect() {
            Some(distro) => {
                let managers = if distro.available_package_managers.is_empty() {
                    "nenhum gerenciador conhecido detectado".to_string()
                } else {
                    distro.available_package_managers.iter()
                        .map(|manager| format!("{manager:?}").to_lowercase())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                RuntimeCheck {
                    name: "Distribuição Linux",
                    level: CheckLevel::Ready,
                    detail: format!(
                        "{} (ID: {}, base: {}). Gerenciadores detectados: {}. O MineLaucher não instala pacotes automaticamente.",
                        distro.name,
                        distro.id,
                        if distro.id_like.is_empty() {
                            "não informada".to_string()
                        } else {
                            distro.id_like.join(", ")
                        },
                        managers
                    ),
                }
            }
            None => RuntimeCheck {
                name: "Distribuição Linux",
                level: CheckLevel::Warning,
                detail: "Não foi possível ler /etc/os-release. A verificação de compatibilidade da distribuição ficou incompleta.".to_string(),
            },
        }
    }

    fn vulkan_driver_check() -> RuntimeCheck {
        let tool = find_executable("vulkaninfo");
        let manifests = [
            Path::new("/usr/share/vulkan/icd.d"),
            Path::new("/etc/vulkan/icd.d"),
            Path::new("/usr/local/share/vulkan/icd.d"),
        ];
        let manifest_paths = manifests.iter()
            .filter(|directory| directory.is_dir())
            .flat_map(|directory| fs::read_dir(directory).into_iter().flatten())
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_file()
                    && path.extension().is_some_and(|extension| extension == "json")
            })
            .collect::<Vec<_>>();

        match (tool, manifest_paths.is_empty()) {
            (Some(path), false) => RuntimeCheck {
                name: "Vulkan",
                level: CheckLevel::Ready,
                detail: format!(
                    "Ferramenta vulkaninfo encontrada em {} e {} manifesto(s) ICD localizado(s). Isso é uma verificação preliminar; a capacidade real da GPU ainda precisa ser testada.",
                    path.display(),
                    manifest_paths.len()
                ),
            },
            (Some(path), true) => RuntimeCheck {
                name: "Vulkan",
                level: CheckLevel::Warning,
                detail: format!(
                    "vulkaninfo existe em {}, mas nenhum manifesto ICD foi encontrado nos diretórios padrão. Verifique a instalação do driver Vulkan.",
                    path.display()
                ),
            },
            (None, false) => RuntimeCheck {
                name: "Vulkan",
                level: CheckLevel::Warning,
                detail: format!(
                    "{} manifesto(s) ICD encontrado(s), mas vulkaninfo não está no PATH. A ferramenta de diagnóstico está ausente; isso não prova que Vulkan esteja indisponível.",
                    manifest_paths.len()
                ),
            },
            (None, true) => RuntimeCheck {
                name: "Vulkan",
                level: CheckLevel::Warning,
                detail: "Não foram encontrados vulkaninfo nem manifestos ICD nos diretórios padrão. O driver gráfico precisa ser verificado no sistema.".to_string(),
            },
        }
    }

    /// Creates an UMU process description without executing it.
    /// This is intentionally not an authorization check.
    fn build_launch_plan(&self, edition: GameEdition) -> Result<LaunchPlan, String> {
        let report = self.inspect(edition);
        report.launch_plan.ok_or_else(|| {
            "Não foi possível preparar o comando: verifique UMU e o executável local.".to_string()
        })
    }

    fn find_game_executable(&self, edition: GameEdition) -> Option<PathBuf> {
        // Explicit environment overrides take precedence over the saved UI choice.
        if let Some(configured) = env::var_os(edition.override_env()) {
            let path = PathBuf::from(configured);
            if is_game_executable(&path) {
                return path.canonicalize().ok().or(Some(path));
            }
        }

        let saved_path = self.paths.config_dir
            .join("game-paths")
            .join(format!("{}.txt", edition.id()));
        if let Ok(saved) = fs::read_to_string(saved_path) {
            let path = PathBuf::from(saved.trim());
            if is_game_executable(&path) {
                return path.canonicalize().ok().or(Some(path));
            }
        }

        let root = self.edition_dir(edition);
        find_game_file(&root)
    }
}

fn build_launch_plan(
    program: &Path,
    executable: &Path,
    proton_path: &Path,
    edition: GameEdition,
    wine_prefix: PathBuf,
) -> LaunchPlan {
    let working_directory = executable
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();

    let mut environment = BTreeMap::new();
    environment.insert(OsString::from("GAMEID"), OsString::from("umu-default"));
    environment.insert(OsString::from("PROTON_VERB"), OsString::from("run"));
    environment.insert(
        OsString::from("PROTONPATH"),
        proton_path.as_os_str().to_owned(),
    );
    environment.insert(
        OsString::from("WINEPREFIX"),
        wine_prefix.as_os_str().to_owned(),
    );

    LaunchPlan {
        program: program.to_path_buf(),
        arguments: vec![executable.as_os_str().to_owned()],
        working_directory,
        environment,
        wine_prefix,
        proton_path: proton_path.to_path_buf(),
        edition,
    }
}

fn probe_umu(path: &Path) -> Result<String, String> {
    let output = Command::new(path)
        .arg("--help")
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(if stderr.trim().is_empty() {
            format!("processo terminou com {}", output.status)
        } else {
            stderr.trim().to_string()
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.lines().next().unwrap_or("comando respondeu sem texto").to_string())
}

fn find_executable(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for directory in env::split_paths(&path) {
        let candidate = directory.join(name);
        if is_executable_file(&candidate) {
            return candidate.canonicalize().ok().or(Some(candidate));
        }
    }
    None
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
}

fn is_game_executable(path: &Path) -> bool {
    path.is_file() && has_game_executable_name(path)
}

fn has_game_executable_name(path: &Path) -> bool {
    matches!(
        path.file_name()
            .and_then(|name| name.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("minecraft.windows.exe" | "minecraft.exe")
    )
}

fn find_game_file(root: &Path) -> Option<PathBuf> {
    if !root.is_dir() {
        return None;
    }

    let mut pending = vec![(root.to_path_buf(), 0usize)];
    while let Some((directory, depth)) = pending.pop() {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_file() && is_game_executable(&path) {
                return path.canonicalize().ok().or(Some(path));
            }
            if file_type.is_dir() && depth < 4 {
                pending.push((path, depth + 1));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn host_architecture_check_is_explicit_about_arm_support() {
        let check = RuntimeManager::host_architecture_check();
        assert_eq!(check.name, "Arquitetura da CPU");
        assert!(matches!(
            (env::consts::ARCH, check.level),
            ("x86_64", CheckLevel::Ready)
                | ("aarch64", CheckLevel::Warning)
                | (_, CheckLevel::Blocked)
        ));
    }

    #[test]
    fn distribution_check_never_claims_package_installation() {
        let check = RuntimeManager::distribution_check();
        assert_eq!(check.name, "Distribuição Linux");
        assert!(!check.detail.to_lowercase().contains("instalado com sucesso"));
    }

    #[test]
    fn vulkan_check_returns_a_diagnostic_without_claiming_gpu_validation() {
        let check = RuntimeManager::vulkan_driver_check();
        assert_eq!(check.name, "Vulkan");
        assert!(check.detail.contains("ainda precisa ser testada")
            || check.detail.contains("não prova")
            || check.detail.contains("precisa ser verificado"));
    }

    #[test]
    fn editions_have_separate_storage_and_environment_overrides() {
        assert_ne!(GameEdition::Trial.folder_name(), GameEdition::Full.folder_name());
        assert_ne!(GameEdition::Trial.override_env(), GameEdition::Full.override_env());
        assert_eq!(GameEdition::Trial.id(), "trial");
        assert_eq!(GameEdition::Full.id(), "full");
    }

    #[test]
    fn game_executable_detection_is_case_insensitive() {
        assert!(has_game_executable_name(Path::new("/tmp/Minecraft.Windows.exe")));
        assert!(has_game_executable_name(Path::new("/tmp/minecraft.exe")));
        assert!(!has_game_executable_name(Path::new("/tmp/not-minecraft.exe")));
    }

    #[test]
    fn executable_detection_rejects_directories() {
        assert!(!is_executable_file(Path::new("/tmp")));
    }

    #[test]
    fn umu_probe_accepts_a_successful_cli_response() {
        if Path::new("/bin/true").exists() {
            assert!(probe_umu(Path::new("/bin/true")).is_ok());
        }
    }

    #[test]
    fn umu_probe_rejects_a_failing_cli_response() {
        if Path::new("/bin/false").exists() {
            assert!(probe_umu(Path::new("/bin/false")).is_err());
        }
    }

    #[test]
    fn managed_umu_binary_has_priority_over_system_path() {
        let paths = temporary_paths("managed-umu");
        let manager = RuntimeManager::new(paths.clone());
        let bundled = manager.managed_umu_path();
        fs::create_dir_all(bundled.parent().unwrap()).unwrap();
        fs::write(&bundled, b"test-binary").unwrap();
        let mut permissions = fs::metadata(&bundled).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&bundled, permissions).unwrap();

        assert_eq!(manager.find_umu(), bundled.canonicalize().ok());

        let _ = fs::remove_dir_all(paths.data_dir.parent().unwrap());
    }

    #[test]
    fn managed_proton_engine_path_is_independent_of_umu() {
        let paths = temporary_paths("managed-proton");
        let manager = RuntimeManager::new(paths.clone());
        let engine = manager.managed_proton_path();
        fs::create_dir_all(&engine).unwrap();

        assert_eq!(manager.find_proton(), engine.canonicalize().ok());

        let _ = fs::remove_dir_all(paths.data_dir.parent().unwrap());
    }

    #[test]
    fn each_edition_has_its_own_wine_prefix() {
        let paths = temporary_paths("prefixes");
        let manager = RuntimeManager::new(paths);
        assert_ne!(
            manager.prefix_dir(GameEdition::Trial),
            manager.prefix_dir(GameEdition::Full)
        );
    }

    #[test]
    fn launch_plan_uses_documented_umu_environment() {
        let executable = Path::new("/tmp/Minecraft.Windows.exe");
        let prefix = PathBuf::from("/tmp/minelaucher/prefixes/trial");
        let proton = Path::new("/tmp/minelaucher/runtime/proton");
        let plan = build_launch_plan(
            Path::new("/usr/bin/umu-run"),
            executable,
            proton,
            GameEdition::Trial,
            prefix.clone(),
        );

        assert_eq!(plan.program, PathBuf::from("/usr/bin/umu-run"));
        assert_eq!(plan.arguments, vec![OsString::from("/tmp/Minecraft.Windows.exe")]);
        assert_eq!(plan.working_directory, PathBuf::from("/tmp"));
        assert_eq!(plan.proton_path, proton);
        assert_eq!(
            plan.environment.get(OsStr::new("PROTONPATH")),
            Some(&OsString::from(proton.as_os_str().to_owned()))
        );
        assert_eq!(
            plan.environment.get(OsStr::new("GAMEID")),
            Some(&OsString::from("umu-default"))
        );
        assert_eq!(
            plan.environment.get(OsStr::new("PROTON_VERB")),
            Some(&OsString::from("run"))
        );
        assert_eq!(
            plan.environment.get(OsStr::new("WINEPREFIX")),
            Some(&prefix.as_os_str().to_owned())
        );
        assert!(plan.command_preview().contains("umu-run"));
        assert_eq!(plan.edition, GameEdition::Trial);
    }

    #[test]
    fn runtime_files_do_not_claim_license_verification() {
        let report = RuntimeReport {
            edition: GameEdition::Trial,
            checks: Vec::new(),
            umu_run: Some(PathBuf::from("/usr/bin/umu-run")),
            umu_works: true,
            game_executable: Some(PathBuf::from("/tmp/Minecraft.Windows.exe")),
            proton_path: Some(PathBuf::from("/tmp/minelaucher/runtime/proton")),
            launch_plan: Some(LaunchPlan {
                program: PathBuf::from("/usr/bin/umu-run"),
                arguments: vec![OsString::from("/tmp/Minecraft.Windows.exe")],
                working_directory: PathBuf::from("/tmp"),
                environment: BTreeMap::new(),
                wine_prefix: PathBuf::from("/tmp/prefix-trial"),
                proton_path: PathBuf::from("/tmp/minelaucher/runtime/proton"),
                edition: GameEdition::Trial,
            }),
            legacy_launcher_installed: false,
        };
        assert!(report.runtime_files_ready());
        assert!(report.format_text().contains("licença"));
        assert!(report.format_text().contains("não estão conectadas"));
    }

    fn temporary_paths(name: &str) -> LauncherPaths {
        let base = env::temp_dir().join(format!("minelaucher-runtime-{}-{name}", std::process::id()));
        LauncherPaths {
            config_dir: base.join("config"),
            data_dir: base.join("data"),
            cache_dir: base.join("cache"),
        }
    }

    #[test]
    fn selected_edition_preference_survives_manager_recreation() {
        let paths = temporary_paths("preference");
        let manager = RuntimeManager::new(paths.clone());
        manager.set_preferred_edition(GameEdition::Full).unwrap();

        let reopened = RuntimeManager::new(paths.clone());
        assert_eq!(reopened.preferred_edition(), GameEdition::Full);

        let _ = fs::remove_dir_all(paths.config_dir.parent().unwrap());
    }

    #[test]
    fn selected_executable_path_is_saved_and_reloaded() {
        let paths = temporary_paths("saved-executable");
        let game = paths.data_dir.join("incoming").join("Minecraft.Windows.exe");
        fs::create_dir_all(game.parent().unwrap()).unwrap();
        fs::write(&game, b"fixture").unwrap();

        let manager = RuntimeManager::new(paths.clone());
        let saved = manager.set_game_executable(GameEdition::Trial, &game).unwrap();
        assert_eq!(manager.find_game_executable(GameEdition::Trial), Some(saved));

        let _ = fs::remove_dir_all(paths.data_dir.parent().unwrap());
        let _ = fs::remove_dir_all(paths.config_dir.parent().unwrap());
    }

    #[test]
    fn game_file_search_finds_nested_executable() {
        let paths = temporary_paths("nested-search");
        let game = paths.data_dir
            .join("games")
            .join("full")
            .join("Package")
            .join("App")
            .join("Minecraft.exe");
        fs::create_dir_all(game.parent().unwrap()).unwrap();
        fs::write(&game, b"fixture").unwrap();

        let manager = RuntimeManager::new(paths.clone());
        assert_eq!(
            manager.find_game_executable(GameEdition::Full),
            game.canonicalize().ok()
        );

        let _ = fs::remove_dir_all(paths.data_dir.parent().unwrap());
    }

    #[test]
    fn edition_id_parsing_is_case_insensitive_and_defaults_safely() {
        assert_eq!(GameEdition::from_id("full"), GameEdition::Full);
        assert_eq!(GameEdition::from_id("FULL"), GameEdition::Full);
        assert_eq!(GameEdition::from_id("trial"), GameEdition::Trial);
        assert_eq!(GameEdition::from_id("unknown"), GameEdition::Trial);
        assert_eq!(GameEdition::from_id(""), GameEdition::Trial);
    }

    #[test]
    fn launch_preview_quotes_arguments_with_spaces_and_single_quotes() {
        let spaced = OsString::from("/tmp/Minecraft Folder/Minecraft.exe");
        let quoted = OsString::from("/tmp/Jhon's Folder/Minecraft.exe");

        assert_eq!(shell_preview(&spaced), "'/tmp/Minecraft Folder/Minecraft.exe'");
        assert_eq!(
            shell_preview(&quoted),
            "'/tmp/Jhon'\\''s Folder/Minecraft.exe'"
        );
        assert_eq!(shell_preview(&OsString::from("/tmp/Minecraft.exe")), "/tmp/Minecraft.exe");
    }

    #[test]
    fn launch_plan_keeps_each_edition_prefix_isolated() {
        let executable = Path::new("/tmp/Minecraft.exe");
        let proton = Path::new("/tmp/proton");
        let trial = build_launch_plan(
            Path::new("/usr/bin/umu-run"),
            executable,
            proton,
            GameEdition::Trial,
            PathBuf::from("/tmp/prefixes/trial"),
        );
        let full = build_launch_plan(
            Path::new("/usr/bin/umu-run"),
            executable,
            proton,
            GameEdition::Full,
            PathBuf::from("/tmp/prefixes/full"),
        );

        assert_ne!(trial.wine_prefix, full.wine_prefix);
        assert_eq!(trial.edition, GameEdition::Trial);
        assert_eq!(full.edition, GameEdition::Full);
    }

}
