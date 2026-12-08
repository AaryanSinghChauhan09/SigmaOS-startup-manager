use std::boxed::Box;
use std::format;
use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;

// SigmaOS Startup Optimizer
// OOP-based startup process optimization with dependency analysis

// Instant not in no_std

/// Startup item classification (SigmaOS-native component
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupType {
    Logon,
    Driver,
    Task,
    Services,
    ExplorerExtension,
}

/// Soluto-inspired user choice classification for boot reduction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolutoCategory {
    NoBrainer,  // System/Critical services that must run immediately
    Delayable,  // Non-critical items that can run later in background
    Removeable, // Third-party bloat that can be disabled entirely
}

/// Startup service
#[derive(Debug, Clone)]
pub struct StartupService {
    pub name: String,
    pub path: String,
    pub enabled: bool,
    pub delay_seconds: u64,
    pub dependencies: Vec<String>,
    pub estimated_startup_time_ms: u64,
    pub priority: ServicePriority,
    pub startup_type: StartupType,
    pub publisher_verified: bool,
}

/// Service priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ServicePriority {
    Critical,
    High,
    Normal,
    Low,
}

/// Startup optimization result
#[derive(Debug, Clone)]
pub struct StartupOptimizationResult {
    pub services_optimized: usize,
    pub time_saved_ms: u64,
    pub services_delayed: Vec<String>,
    pub services_parallelized: Vec<String>,
    pub message: String,
}

/// OOP trait for startup optimization strategies
pub trait StartupOptimizationStrategy {
    /// Analyze startup services
    fn analyze(&self, services: &[StartupService]) -> StartupAnalysis;
    /// Optimize startup
    fn optimize(&mut self, services: &mut [StartupService]) -> StartupOptimizationResult;
    /// Get strategy name
    fn name(&self) -> &str;
}

/// Startup analysis
#[derive(Debug, Clone)]
pub struct StartupAnalysis {
    pub total_services: usize,
    pub enabled_services: usize,
    pub total_estimated_time_ms: u64,
    pub critical_path_time_ms: u64,
    pub parallelizable_services: Vec<String>,
    pub delayable_services: Vec<String>,
}

/// Dependency-based startup optimizer
pub struct DependencyBasedOptimizer {
    max_parallel: usize,
    delay_threshold_ms: u64,
}

impl DependencyBasedOptimizer {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            max_parallel: 4,
            delay_threshold_ms: 500,
        }
    }

    pub fn with_max_parallel(mut self, max: usize) -> Self {
        self.max_parallel = max;
        self
    }

    pub fn with_delay_threshold(mut self, threshold_ms: u64) -> Self {
        self.delay_threshold_ms = threshold_ms;
        self
    }
}

impl StartupOptimizationStrategy for DependencyBasedOptimizer {
    fn analyze(&self, services: &[StartupService]) -> StartupAnalysis {
        let total_services = services.len();
        let enabled_services = services.iter().filter(|s| s.enabled).count();
        let total_estimated_time_ms: u64 = services
            .iter()
            .filter(|s| s.enabled)
            .map(|s| s.estimated_startup_time_ms)
            .sum();

        // Find critical path (services with Critical priority)
        let critical_path_time_ms: u64 = services
            .iter()
            .filter(|s| s.enabled && s.priority == ServicePriority::Critical)
            .map(|s| s.estimated_startup_time_ms)
            .sum();

        // Find parallelizable services (no dependencies)
        let parallelizable_services: Vec<String> = services
            .iter()
            .filter(|s| s.enabled && s.dependencies.is_empty())
            .map(|s| s.name.clone())
            .collect();

        // Find delayable services (Low priority, non-critical)
        let delayable_services: Vec<String> = services
            .iter()
            .filter(|s| {
                s.enabled
                    && s.priority == ServicePriority::Low
                    && s.estimated_startup_time_ms > self.delay_threshold_ms
            })
            .map(|s| s.name.clone())
            .collect();

        StartupAnalysis {
            total_services,
            enabled_services,
            total_estimated_time_ms,
            critical_path_time_ms,
            parallelizable_services,
            delayable_services,
        }
    }

    fn optimize(&mut self, services: &mut [StartupService]) -> StartupOptimizationResult {
        let _analysis = self.analyze(services);
        let mut services_delayed = Vec::new();
        let mut services_parallelized = Vec::new();
        let mut time_saved = 0u64;

        // Delay low-priority services
        for service in services.iter_mut() {
            if service.enabled
                && service.priority == ServicePriority::Low
                && service.estimated_startup_time_ms > self.delay_threshold_ms
            {
                let _original_delay = service.delay_seconds;
                service.delay_seconds = 5; // Delay by 5 seconds
                time_saved += service.estimated_startup_time_ms;
                services_delayed.push(service.name.clone());
            }
        }

        // Mark parallelizable services for parallel execution
        for service in services.iter_mut() {
            if service.enabled && service.dependencies.is_empty() {
                services_parallelized.push(service.name.clone());
            }
        }

        let services_optimized = services_delayed.len() + services_parallelized.len();
        let delayed_count = services_delayed.len();
        let parallelized_count = services_parallelized.len();
        StartupOptimizationResult {
            services_optimized,
            time_saved_ms: time_saved,
            services_delayed,
            services_parallelized,
            message: format!(
                "Optimized {} services: {} delayed, {} marked for parallel execution",
                services_optimized, delayed_count, parallelized_count
            ),
        }
    }

    fn name(&self) -> &str {
        "DependencyBasedOptimizer"
    }
}

/// Profile-based startup optimizer
pub struct ProfileBasedOptimizer {
    profile: StartupProfile,
}

/// Startup profile
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupProfile {
    FastBoot,
    Balanced,
    Reliable,
}

impl ProfileBasedOptimizer {
    pub fn new(profile: StartupProfile) -> Self {
        Self { profile }
    }
}

impl StartupOptimizationStrategy for ProfileBasedOptimizer {
    fn analyze(&self, services: &[StartupService]) -> StartupAnalysis {
        let total_services = services.len();
        let enabled_services = services.iter().filter(|s| s.enabled).count();
        let total_estimated_time_ms: u64 = services
            .iter()
            .filter(|s| s.enabled)
            .map(|s| s.estimated_startup_time_ms)
            .sum();

        let critical_path_time_ms = match self.profile {
            StartupProfile::FastBoot => total_estimated_time_ms / 3,
            StartupProfile::Balanced => total_estimated_time_ms / 2,
            StartupProfile::Reliable => total_estimated_time_ms,
        };

        let parallelizable_services: Vec<String> = services
            .iter()
            .filter(|s| s.enabled)
            .map(|s| s.name.clone())
            .collect();

        let delayable_services: Vec<String> = services
            .iter()
            .filter(|s| s.enabled && s.priority == ServicePriority::Low)
            .map(|s| s.name.clone())
            .collect();

        StartupAnalysis {
            total_services,
            enabled_services,
            total_estimated_time_ms,
            critical_path_time_ms,
            parallelizable_services,
            delayable_services,
        }
    }

    fn optimize(&mut self, services: &mut [StartupService]) -> StartupOptimizationResult {
        let mut services_delayed = Vec::new();
        let mut services_parallelized = Vec::new();
        let mut time_saved = 0u64;

        for service in services.iter_mut() {
            if !service.enabled {
                continue;
            }

            match self.profile {
                StartupProfile::FastBoot => {
                    // Aggressive optimization
                    if service.priority != ServicePriority::Critical {
                        service.delay_seconds = 3;
                        time_saved += service.estimated_startup_time_ms;
                        services_delayed.push(service.name.clone());
                    }
                    services_parallelized.push(service.name.clone());
                }
                StartupProfile::Balanced => {
                    // Moderate optimization
                    if service.priority == ServicePriority::Low {
                        service.delay_seconds = 2;
                        time_saved += service.estimated_startup_time_ms / 2;
                        services_delayed.push(service.name.clone());
                    }
                    if service.dependencies.is_empty() {
                        services_parallelized.push(service.name.clone());
                    }
                }
                StartupProfile::Reliable => {
                    // Minimal optimization
                    if service.priority == ServicePriority::Low {
                        service.delay_seconds = 1;
                        time_saved += service.estimated_startup_time_ms / 4;
                        services_delayed.push(service.name.clone());
                    }
                }
            }
        }

        let services_optimized = services_delayed.len() + services_parallelized.len();

        StartupOptimizationResult {
            services_optimized,
            time_saved_ms: time_saved,
            services_delayed,
            services_parallelized,
            message: format!(
                "Optimized {} services with {:?} profile",
                services_optimized, self.profile
            ),
        }
    }

    fn name(&self) -> &str {
        "ProfileBasedOptimizer"
    }
}

/// Void Linux / FreeBSD rc.d Init Boot Stage Profiler
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitBootStage {
    EarlyStage1,   // Sysinit / devtmpfs / hostname
    ServiceStage2, // Runit / rc.d supervised daemons
    UserStage3,    // Login display manager & session
}

pub struct InitStageBootProfiler {
    pub stage_durations_ms: [(InitBootStage, u64); 3],
}

impl InitStageBootProfiler {
    /// Create an empty profiler — stages start unmeasured (0 ms).
    /// Record real measurements with [`Self::record`].
    pub fn new() -> Self {
        Self {
            stage_durations_ms: [
                (InitBootStage::EarlyStage1, 0),
                (InitBootStage::ServiceStage2, 0),
                (InitBootStage::UserStage3, 0),
            ],
        }
    }

    /// Record the measured duration of a boot stage.
    pub fn record(&mut self, stage: InitBootStage, duration_ms: u64) {
        for (s, d) in &mut self.stage_durations_ms {
            if *s == stage {
                *d = duration_ms;
                return;
            }
        }
    }

    /// Duration recorded for a stage (0 if never measured).
    pub fn stage_ms(&self, stage: InitBootStage) -> u64 {
        self.stage_durations_ms
            .iter()
            .find(|(s, _)| *s == stage)
            .map(|(_, d)| *d)
            .unwrap_or(0)
    }

    pub fn total_boot_time_ms(&self) -> u64 {
        self.stage_durations_ms.iter().map(|(_, dur)| dur).sum()
    }
}

impl Default for InitStageBootProfiler {
    fn default() -> Self {
        Self::new()
    }
}

/// Alpine Linux OpenRC Parallel Dependency Graph Resolver
pub struct OpenRcDependencyGraph {
    pub services: Vec<String>,
    /// service -> services it depends on (must start earlier)
    pub dependencies: std::collections::BTreeMap<String, Vec<String>>,
}

impl OpenRcDependencyGraph {
    pub fn new() -> Self {
        Self {
            services: Vec::new(),
            dependencies: std::collections::BTreeMap::new(),
        }
    }

    pub fn add_service(&mut self, name: &str) {
        self.services.push(name.to_string());
    }

    /// Declare that `service` requires `dependency` to be started first.
    /// Unknown names are recorded too — they appear as leaf nodes.
    pub fn add_dependency(&mut self, service: &str, dependency: &str) {
        self.dependencies
            .entry(service.to_string())
            .or_default()
            .push(dependency.to_string());
    }

    /// Batch services into parallel runlevels via Kahn's algorithm:
    /// each returned `Vec` is a set of services with no unmet
    /// dependencies that can start concurrently. Cyclic dependencies
    /// are reported by leaving the cycle's members out of every batch —
    /// callers can detect that via the returned batches not covering
    /// `self.services`.
    pub fn resolve_parallel_runlevels(&self) -> Vec<Vec<String>> {
        use std::collections::{BTreeMap, BTreeSet, VecDeque};

        // nodes: every known service plus any dependency name
        let mut nodes: BTreeSet<String> = self.services.iter().cloned().collect();
        for (svc, deps) in &self.dependencies {
            nodes.insert(svc.clone());
            nodes.extend(deps.iter().cloned());
        }

        // dep -> dependents adjacency, and in-degree per node
        let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut in_degree: BTreeMap<String, usize> = BTreeMap::new();
        for n in &nodes {
            in_degree.insert(n.clone(), 0);
        }
        for (svc, deps) in &self.dependencies {
            for dep in deps {
                // dedupe edges
                let entry = dependents.entry(dep.clone()).or_default();
                if !entry.contains(svc) {
                    entry.push(svc.clone());
                    *in_degree.get_mut(svc).unwrap() += 1;
                }
            }
        }

        let mut ready: VecDeque<String> = in_degree
            .iter()
            .filter(|(_, &d)| d == 0)
            .map(|(n, _)| n.clone())
            .collect();
        // deterministic order within each level
        let mut levels = Vec::new();
        while !ready.is_empty() {
            let mut level: Vec<String> = ready.drain(..).collect();
            level.sort();
            let mut next = VecDeque::new();
            for node in &level {
                if let Some(deps) = dependents.get(node) {
                    for dep in deps {
                        if let Some(d) = in_degree.get_mut(dep) {
                            *d -= 1;
                            if *d == 0 {
                                next.push_back(dep.clone());
                            }
                        }
                    }
                }
            }
            levels.push(level);
            ready = next;
        }
        levels
    }
}

impl Default for OpenRcDependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// SigmaOS `systemd-analyze` Boot Telemetry Diagnostic Tracker
pub struct SystemdAnalyzeTelemetry {
    pub kernel_time_ms: u64,
    pub initrd_time_ms: u64,
    pub userspace_time_ms: u64,
}

impl SystemdAnalyzeTelemetry {
    pub fn new(kernel_ms: u64, initrd_ms: u64, userspace_ms: u64) -> Self {
        Self {
            kernel_time_ms: kernel_ms,
            initrd_time_ms: initrd_ms,
            userspace_time_ms: userspace_ms,
        }
    }

    pub fn total_time_ms(&self) -> u64 {
        self.kernel_time_ms + self.initrd_time_ms + self.userspace_time_ms
    }
}

/// openSUSE / NixOS Read-Only Immutable Boot Validation Check
pub struct ImmutableBootValidator;

impl ImmutableBootValidator {
    pub fn is_root_read_only(mount_flags: &str) -> bool {
        mount_flags.contains("ro") || mount_flags.contains("read-only")
    }
}

/// Advanced Startup Optimizer taking inspiration from Autoruns and Soluto
pub struct AdvancedStartupOptimizer {
    pub delay_duration_sec: u64,
}

impl AdvancedStartupOptimizer {
    pub fn new() -> Self {
        Self {
            delay_duration_sec: 5,
        }
    }

    /// Categorizes a service based on Autoruns/Soluto criteria
    pub fn classify_service(service: &StartupService) -> SolutoCategory {
        if service.priority == ServicePriority::Critical
            || service.priority == ServicePriority::High
        {
            SolutoCategory::NoBrainer
        } else if !service.publisher_verified {
            SolutoCategory::Removeable
        } else {
            SolutoCategory::Delayable
        }
    }
}

impl Default for AdvancedStartupOptimizer {
    fn default() -> Self {
        Self::new()
    }
}

impl StartupOptimizationStrategy for AdvancedStartupOptimizer {
    fn analyze(&self, services: &[StartupService]) -> StartupAnalysis {
        let total_services = services.len();
        let enabled_services = services.iter().filter(|s| s.enabled).count();
        let total_estimated_time_ms: u64 = services
            .iter()
            .filter(|s| s.enabled)
            .map(|s| s.estimated_startup_time_ms)
            .sum();

        let mut critical_path_time_ms = 0;
        let mut parallelizable_services = Vec::new();
        let mut delayable_services = Vec::new();

        for s in services {
            if !s.enabled {
                continue;
            }
            match Self::classify_service(s) {
                SolutoCategory::NoBrainer => {
                    critical_path_time_ms += s.estimated_startup_time_ms;
                }
                SolutoCategory::Delayable => {
                    delayable_services.push(s.name.clone());
                }
                SolutoCategory::Removeable => {
                    // Removeables shouldn't run in critical path
                }
            }
            if s.dependencies.is_empty() {
                parallelizable_services.push(s.name.clone());
            }
        }

        StartupAnalysis {
            total_services,
            enabled_services,
            total_estimated_time_ms,
            critical_path_time_ms,
            parallelizable_services,
            delayable_services,
        }
    }

    fn optimize(&mut self, services: &mut [StartupService]) -> StartupOptimizationResult {
        let mut services_delayed = Vec::new();
        let mut services_parallelized = Vec::new();
        let mut time_saved_ms = 0u64;

        let initial_disabled = services.iter().filter(|s| !s.enabled).count();

        for service in services.iter_mut() {
            if !service.enabled {
                continue;
            }

            match Self::classify_service(service) {
                SolutoCategory::NoBrainer => {
                    if service.dependencies.is_empty() {
                        services_parallelized.push(service.name.clone());
                    }
                }
                SolutoCategory::Delayable => {
                    service.delay_seconds = self.delay_duration_sec;
                    time_saved_ms += service.estimated_startup_time_ms;
                    services_delayed.push(service.name.clone());
                    if service.dependencies.is_empty() {
                        services_parallelized.push(service.name.clone());
                    }
                }
                SolutoCategory::Removeable => {
                    service.enabled = false;
                    time_saved_ms += service.estimated_startup_time_ms;
                }
            }
        }

        let current_disabled = services.iter().filter(|s| !s.enabled).count();
        let newly_disabled = current_disabled - initial_disabled;
        let delayed_count = services_delayed.len();
        let services_optimized = delayed_count + newly_disabled;

        StartupOptimizationResult {
            services_optimized,
            time_saved_ms,
            services_delayed,
            services_parallelized,
            message: format!(
                "Soluto/Autoruns Optimization applied. Saved {}ms in critical path. Services delayed: {}, disabled/paused: {}",
                time_saved_ms,
                delayed_count,
                newly_disabled
            ),
        }
    }

    fn name(&self) -> &str {
        "AdvancedStartupOptimizer"
    }
}

/// OOP-based Startup Optimizer Manager
pub struct StartupOptimizer {
    strategy: Box<dyn StartupOptimizationStrategy>,
    services: Vec<StartupService>,
    optimization_result: Option<StartupOptimizationResult>,
}

impl StartupOptimizer {
    pub fn new(strategy: Box<dyn StartupOptimizationStrategy>) -> Self {
        Self {
            strategy,
            services: Vec::new(),
            optimization_result: None,
        }
    }

    /// Add a startup service
    pub fn add_service(&mut self, service: StartupService) {
        self.services.push(service);
    }

    /// Analyze current startup configuration
    pub fn analyze(&self) -> StartupAnalysis {
        self.strategy.analyze(&self.services)
    }

    /// Optimize startup
    pub fn optimize(&mut self) -> &StartupOptimizationResult {
        let result = self.strategy.optimize(&mut self.services);
        self.optimization_result = Some(result.clone());
        self.optimization_result.as_ref().unwrap()
    }

    /// Get services
    pub fn services(&self) -> &[StartupService] {
        &self.services
    }

    /// Get optimization result
    pub fn optimization_result(&self) -> Option<&StartupOptimizationResult> {
        self.optimization_result.as_ref()
    }

    /// Create default services
    pub fn create_default_services(&mut self) {
        let default_services = vec![
            StartupService {
                name: "network".to_string(),
                path: "/usr/bin/networkd".to_string(),
                enabled: true,
                delay_seconds: 0,
                dependencies: Vec::new(),
                estimated_startup_time_ms: 500,
                priority: ServicePriority::Critical,
                startup_type: StartupType::Services,
                publisher_verified: true,
            },
            StartupService {
                name: "bluetooth".to_string(),
                path: "/usr/bin/bluetoothd".to_string(),
                enabled: true,
                delay_seconds: 0,
                dependencies: vec!["network".to_string()],
                estimated_startup_time_ms: 300,
                priority: ServicePriority::Normal,
                startup_type: StartupType::Driver,
                publisher_verified: true,
            },
            StartupService {
                name: "printing".to_string(),
                path: "/usr/bin/cupsd".to_string(),
                enabled: true,
                delay_seconds: 0,
                dependencies: vec!["network".to_string()],
                estimated_startup_time_ms: 800,
                priority: ServicePriority::Low,
                startup_type: StartupType::Services,
                publisher_verified: true,
            },
            StartupService {
                name: "update-checker".to_string(),
                path: "/usr/bin/update-daemon".to_string(),
                enabled: true,
                delay_seconds: 0,
                dependencies: Vec::new(),
                estimated_startup_time_ms: 1200,
                priority: ServicePriority::Low,
                startup_type: StartupType::Task,
                publisher_verified: false,
            },
        ];

        for service in default_services {
            self.add_service(service);
        }
    }
}

impl Default for StartupOptimizer {
    fn default() -> Self {
        Self::new(Box::new(DependencyBasedOptimizer::new()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_startup_service() {
        let service = StartupService {
            name: "test".to_string(),
            path: "/test".to_string(),
            enabled: true,
            delay_seconds: 0,
            dependencies: Vec::new(),
            estimated_startup_time_ms: 100,
            priority: ServicePriority::Normal,
            startup_type: StartupType::Services,
            publisher_verified: true,
        };
        assert_eq!(service.name, "test");
    }

    #[test]
    fn test_dependency_based_optimizer() {
        let optimizer = DependencyBasedOptimizer::new();
        assert_eq!(optimizer.name(), "DependencyBasedOptimizer");
    }

    #[test]
    fn test_profile_based_optimizer() {
        let optimizer = ProfileBasedOptimizer::new(StartupProfile::FastBoot);
        assert_eq!(optimizer.name(), "ProfileBasedOptimizer");
    }

    #[test]
    fn test_startup_optimizer() {
        let mut optimizer = StartupOptimizer::default();
        optimizer.create_default_services();
        assert_eq!(optimizer.services.len(), 4);
    }

    #[test]
    fn test_optimize() {
        let mut optimizer = StartupOptimizer::default();
        optimizer.create_default_services();
        let result = optimizer.optimize();
        assert!(result.services_optimized > 0);
    }

    #[test]
    fn test_advanced_startup_optimizer() {
        let mut opt = StartupOptimizer::new(Box::new(AdvancedStartupOptimizer::new()));
        opt.create_default_services();

        let analysis = opt.analyze();
        assert_eq!(analysis.total_services, 4);
        assert_eq!(analysis.enabled_services, 4);
        assert_eq!(analysis.critical_path_time_ms, 500);
        assert!(analysis
            .delayable_services
            .contains(&"bluetooth".to_string()));
        assert!(analysis
            .delayable_services
            .contains(&"printing".to_string()));

        let result = opt.optimize();
        assert_eq!(result.services_delayed.len(), 2);
        assert!(result.services_delayed.contains(&"bluetooth".to_string()));
        assert!(result.services_delayed.contains(&"printing".to_string()));

        let services = opt.services();
        let update_checker = services
            .iter()
            .find(|s| s.name == "update-checker")
            .unwrap();
        assert!(!update_checker.enabled);
    }

    #[test]
    fn test_init_stage_boot_profiler() {
        let mut profiler = InitStageBootProfiler::new();
        assert_eq!(profiler.total_boot_time_ms(), 0);
        profiler.record(InitBootStage::EarlyStage1, 120);
        profiler.record(InitBootStage::ServiceStage2, 450);
        profiler.record(InitBootStage::UserStage3, 300);
        assert_eq!(profiler.stage_ms(InitBootStage::ServiceStage2), 450);
        assert_eq!(profiler.total_boot_time_ms(), 870);
    }

    #[test]
    fn test_openrc_dependency_graph() {
        let mut graph = OpenRcDependencyGraph::new();
        graph.add_service("networking");
        graph.add_service("sshd");
        let batches = graph.resolve_parallel_runlevels();
        assert_eq!(batches.len(), 1);
        assert_eq!(
            batches[0],
            vec!["networking".to_string(), "sshd".to_string()]
        );
    }

    #[test]
    fn test_openrc_dependency_graph_orders_levels() {
        let mut graph = OpenRcDependencyGraph::new();
        graph.add_service("networking");
        graph.add_service("sshd");
        graph.add_service("cron");
        graph.add_dependency("sshd", "networking");
        graph.add_dependency("cron", "sshd");
        let batches = graph.resolve_parallel_runlevels();
        assert_eq!(batches.len(), 3);
        assert_eq!(batches[0], vec!["networking".to_string()]);
        assert_eq!(batches[1], vec!["sshd".to_string()]);
        assert_eq!(batches[2], vec!["cron".to_string()]);
    }

    #[test]
    fn test_openrc_dependency_graph_cycle_is_excluded() {
        let mut graph = OpenRcDependencyGraph::new();
        graph.add_service("a");
        graph.add_service("b");
        graph.add_dependency("a", "b");
        graph.add_dependency("b", "a");
        let batches = graph.resolve_parallel_runlevels();
        // Cycle members never reach in-degree 0 — no batches emitted.
        assert!(batches.is_empty());
    }

    #[test]
    fn test_systemd_analyze_telemetry() {
        let telemetry = SystemdAnalyzeTelemetry::new(1200, 800, 1500);
        assert_eq!(telemetry.total_time_ms(), 3500);
    }

    #[test]
    fn test_immutable_boot_validator() {
        assert!(ImmutableBootValidator::is_root_read_only(
            "ro,relatime,errors=remount-ro"
        ));
        assert!(!ImmutableBootValidator::is_root_read_only("rw,relatime"));
    }
}
