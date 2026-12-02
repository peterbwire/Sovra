//! Local package graph resolution and executable entry-module linking.

use crate::compiler::diagnostics::diagnostic_message;

mod locks;
pub use locks::{
    check_source_lock, compile_locked, generate_source_lock, verify_source_lock, write_source_lock,
    SourceLock, MAX_LOCK_BYTES,
};
mod registered_functions;
pub use registered_functions::{
    compile_registered_primitive_functions, compile_registered_records, RegisteredFunctionPackage,
};
mod source_units;
pub use source_units::{
    load_package_sources, LoadedPackageSources, PackageSourceImport, PackageSourceUnit,
    MAX_PACKAGE_SOURCE_TOKENS,
};
mod inventory;
pub use inventory::{
    inspect_source_inventory, PackageManifestSnapshot, PackageSource, PackageSourceInventory,
    PackageSourceKind, MAX_INVENTORY_SOURCES, MAX_PACKAGE_MODULES,
};
mod checked;
mod executable;
mod navigation;
mod overlay_request;
mod overlays;
pub use checked::{CheckedPackage, CheckedPackageError, PackageEvidenceLimits};
pub use executable::compile_with_interface_string_limit;
pub use executable::{
    compile, compile_with_compilation_limits, compile_with_graph_limits, compile_with_source_limit,
};
pub use executable::{
    compile_with_checked_evidence, compile_with_legacy_lowering, compile_with_source_navigation,
    compile_with_source_overlays,
};
pub(crate) use executable::{compile_with_root, parse_import_tokens, root_symbol};
pub use navigation::{NavigablePackage, PackageNavigation};
pub use overlay_request::{
    read_source_overlay_request, SourceOverlayRequest, MAX_OVERLAY_PATH_BYTES,
    MAX_OVERLAY_REQUEST_BYTES, SOURCE_OVERLAY_MAGIC, SOURCE_OVERLAY_REQUEST_LIMITS,
};
pub use overlays::{SourceOverlay, SourceOverlayLimits};

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{Manifest, MANIFEST_FILE};
use crate::compiler::diagnostics::{Diagnostic, Diagnostics, Severity, Span};
use crate::compiler::resources::{PackageGraphLimits, SourceReadError};

const MAX_PACKAGES: usize = 1024;

struct CyclePaths<'a> {
    active: &'a [PathBuf],
    repeated: &'a Path,
}

impl std::fmt::Display for CyclePaths<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, path) in self
            .active
            .iter()
            .map(PathBuf::as_path)
            .chain(std::iter::once(self.repeated))
            .enumerate()
        {
            if index != 0 {
                formatter.write_str(" -> ")?;
            }
            write!(formatter, "{}", path.display())?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CliPackageMode {
    Application,
    EntryGraph,
    Registered,
}

pub(crate) fn classify_cli(root: &Path) -> Result<CliPackageMode, Diagnostics> {
    let root = canonical_root(root)?;
    let path = root.join(MANIFEST_FILE);
    let manifest_path = path.canonicalize().map_err(|cause| {
        error(
            "E4000",
            diagnostic_message!("cannot read project manifest `{}`: {cause}", path.display()),
            None,
        )
    })?;
    if !manifest_path.starts_with(&root) {
        return Err(error(
            "E4113",
            "package manifest escapes its root".into(),
            None,
        ));
    }
    let source = super::read_manifest(&path)?;
    let mut manifest = Manifest::parse_modules(&source);
    if !manifest.diagnostics.is_empty() {
        super::attach_line_locations(&path, &source, &mut manifest.diagnostics.items);
        return Err(manifest.diagnostics);
    }
    if manifest
        .sections
        .iter()
        .any(|(section, _)| section == "modules")
    {
        return Ok(CliPackageMode::Registered);
    }
    if !manifest
        .sections
        .iter()
        .any(|(section, _)| section.starts_with("dependencies."))
    {
        return Ok(CliPackageMode::Application);
    }
    let (_, registered) = resolve_mode(&root, PackageGraphLimits::DEFAULT, None, true)?;
    Ok(if registered {
        CliPackageMode::Registered
    } else {
        CliPackageMode::EntryGraph
    })
}

pub(crate) fn compile_cli(root: &Path) -> Result<crate::compiler::ir::IrProgram, Diagnostics> {
    compile_cli_mode(root, classify_cli(root)?)
}

pub(crate) fn compile_cli_mode(
    root: &Path,
    mode: CliPackageMode,
) -> Result<crate::compiler::ir::IrProgram, Diagnostics> {
    match mode {
        CliPackageMode::Registered => compile_registered_records(root)
            .map(|compiled| compiled.into_ir())
            .map_err(CheckedPackageError::into_diagnostics),
        _ => compile(root),
    }
}

pub(crate) fn compile_cli_tests(
    root: &Path,
) -> Result<
    (
        crate::compiler::ir::IrProgram,
        crate::compiler::ast::Program,
        PathBuf,
    ),
    Diagnostics,
> {
    match classify_cli(root)? {
        CliPackageMode::Registered => compile_registered_records(root)
            .map(|compiled| compiled.into_test_parts())
            .map_err(CheckedPackageError::into_diagnostics),
        _ => compile_with_root(root),
    }
}

/// One local package; its canonical root is its local graph identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalPackage {
    /// Canonical package directory.
    pub root: PathBuf,
    /// Manifest display name, not a globally unique identity.
    pub name: String,
    /// Unresolved version metadata; no version selection is performed.
    pub version: Option<String>,
    /// Canonical source entry contained inside this package root.
    pub entry: PathBuf,
    /// Direct dependency aliases mapped to canonical package roots.
    pub dependencies: BTreeMap<String, PathBuf>,
}

/// A fully resolved, acyclic local dependency graph, without source linking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalGraph {
    /// Root package identity.
    pub root: PathBuf,
    /// Packages keyed by canonical root, never by display name.
    pub packages: BTreeMap<PathBuf, LocalPackage>,
}

/// Resolve local dependencies in deterministic alias order without executing code.
/// Traversal is iterative, deduplicates canonical roots and rejects cycles.
/// At most 1024 packages may be loaded. Mutable paths are not content locks.
/// Approved default manifest-byte and alias-edge ceilings also apply (documented implementation contract).
pub fn resolve(root: impl AsRef<Path>) -> Result<LocalGraph, Diagnostics> {
    resolve_with_limits(root, PackageGraphLimits::DEFAULT)
}

/// Resolve with caller-selected per-manifest, total-manifest and alias-edge
/// budgets. Bytes count once per canonical package; aliases are separate edges.
/// Exhaustion returns E4112 without a partial successful graph. The existing
/// 1024-package cap still applies. This is not a complete CPU/memory quota.
pub fn resolve_with_limits(
    root: impl AsRef<Path>,
    limits: PackageGraphLimits,
) -> Result<LocalGraph, Diagnostics> {
    resolve_internal(root.as_ref(), limits, None)
}

fn resolve_internal(
    root: &Path,
    limits: PackageGraphLimits,
    inventory: Option<&mut inventory::Builder>,
) -> Result<LocalGraph, Diagnostics> {
    let allow_modules = inventory.is_some();
    resolve_mode(root, limits, inventory, allow_modules).map(|(graph, _)| graph)
}

fn resolve_mode(
    root: &Path,
    limits: PackageGraphLimits,
    mut inventory: Option<&mut inventory::Builder>,
    allow_modules: bool,
) -> Result<(LocalGraph, bool), Diagnostics> {
    let root = canonical_root(root)?;
    let mut graph = LocalGraph {
        root: root.clone(),
        packages: BTreeMap::new(),
    };
    let mut pending = vec![(root, false)];
    let mut active = Vec::new();
    let mut done = BTreeSet::new();
    let mut remaining_manifest_bytes = limits.max_total_manifest_bytes;
    let mut remaining_edges = limits.max_dependency_edges;
    let mut has_modules = false;
    while let Some((root, exiting)) = pending.pop() {
        if exiting {
            active.pop();
            done.insert(root);
            continue;
        }
        if let Some(start) = active.iter().position(|path| path == &root) {
            let chain = CyclePaths {
                active: &active[start..],
                repeated: &root,
            };
            return Err(error(
                "E4111",
                diagnostic_message!("local dependency cycle: {chain}"),
                None,
            ));
        }
        if done.contains(&root) {
            continue;
        }
        if graph.packages.len() >= MAX_PACKAGES {
            return Err(error(
                "E4112",
                "local dependency graph exceeds 1024 packages".into(),
                None,
            ));
        }
        let package = load(
            &root,
            limits,
            &mut remaining_manifest_bytes,
            &mut remaining_edges,
            inventory.as_deref_mut(),
            allow_modules,
            &mut has_modules,
        )?;
        active.push(root.clone());
        pending.push((root.clone(), true));
        for target in package.dependencies.values().rev() {
            pending.push((target.clone(), false));
        }
        graph.packages.insert(root, package);
    }
    Ok((graph, has_modules))
}

fn canonical_root(path: &Path) -> Result<PathBuf, Diagnostics> {
    let canonical = path.canonicalize().map_err(|cause| {
        error(
            "E4110",
            diagnostic_message!("cannot resolve package root `{}`: {cause}", path.display()),
            None,
        )
    })?;
    if !canonical.is_dir() {
        return Err(error(
            "E4110",
            diagnostic_message!("package root `{}` is not a directory", path.display()),
            None,
        ));
    }
    Ok(canonical)
}

fn load(
    root: &Path,
    limits: PackageGraphLimits,
    remaining_manifest_bytes: &mut usize,
    remaining_edges: &mut usize,
    mut inventory: Option<&mut inventory::Builder>,
    allow_modules: bool,
    has_modules: &mut bool,
) -> Result<LocalPackage, Diagnostics> {
    let manifest_path = root.join(MANIFEST_FILE);
    // A symlinked manifest must not silently change the package's authority root.
    let canonical_manifest = manifest_path.canonicalize().map_err(|cause| {
        error(
            "E4110",
            diagnostic_message!(
                "cannot read package manifest `{}`: {cause}",
                manifest_path.display()
            ),
            None,
        )
    })?;
    if !canonical_manifest.starts_with(root) {
        return Err(error(
            "E4113",
            "package manifest escapes its root".into(),
            None,
        ));
    }
    let allowance = limits.max_manifest_bytes.min(*remaining_manifest_bytes);
    let capture = inventory
        .as_ref()
        .is_some_and(|builder| builder.captures_manifests());
    let source = if capture {
        source_units::read_guarded(&canonical_manifest, root, allowance).map_err(|mut errors| {
            for diagnostic in &mut errors.items {
                if diagnostic.code == "E1003" {
                    diagnostic.code = "E4112";
                    diagnostic.message = "manifest byte allowance exceeded".into();
                }
            }
            errors
        })?
    } else {
        crate::compiler::resources::read_utf8_with_limit(&manifest_path, allowance).map_err(
            |cause| match cause {
                SourceReadError::Limit(_) => {
                    let message = if *remaining_manifest_bytes < limits.max_manifest_bytes {
                        format!(
                            "aggregate manifest byte limit of {} exceeded",
                            limits.max_total_manifest_bytes
                        )
                    } else {
                        format!(
                            "manifest byte limit of {} exceeded",
                            limits.max_manifest_bytes
                        )
                    };
                    error(
                        "E4112",
                        message,
                        Some((
                            &manifest_path,
                            Span {
                                start: 0,
                                end: 0,
                                line: 0,
                                column: 0,
                            },
                        )),
                    )
                }
                SourceReadError::Io(cause) => error(
                    "E4000",
                    diagnostic_message!(
                        "cannot read project manifest `{}`: {cause}",
                        manifest_path.display()
                    ),
                    None,
                ),
            },
        )?
    };
    *remaining_manifest_bytes -= source.len();
    let mut manifest = if allow_modules {
        Manifest::parse_modules(&source)
    } else {
        Manifest::parse_mode(&source, true)
    };
    manifest.source_file = Some(manifest_path.to_string_lossy().into_owned());
    super::attach_line_locations(&manifest_path, &source, &mut manifest.diagnostics.items);
    if !manifest.diagnostics.is_empty() {
        return Err(manifest.diagnostics);
    }
    *has_modules |= manifest
        .sections
        .iter()
        .any(|(section, _)| section == "modules");
    let mut diagnostics = Diagnostics::new();
    let name = super::require_manifest_value(&manifest, "project", "name", &mut diagnostics);
    let entry = super::require_manifest_value(&manifest, "project", "entry", &mut diagnostics);
    if let Some(name) = &name {
        let first = diagnostics.items.len();
        super::validate_project_name(name, &mut diagnostics);
        manifest.attach("project", "name", &mut diagnostics.items[first..]);
    }
    if let Some(target) = manifest.value("runtime", "target") {
        let first = diagnostics.items.len();
        super::validate_runtime_target(target, &mut diagnostics);
        manifest.attach("runtime", "target", &mut diagnostics.items[first..]);
    }
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    if let Some(builder) = inventory.as_deref_mut() {
        builder.reserve(&manifest)?;
    }
    let first = diagnostics.items.len();
    let entry = super::resolve_project_path(root, entry.as_deref().unwrap(), &mut diagnostics);
    if let Some(entry) = &entry {
        super::validate_entry_path(entry, &mut diagnostics);
    }
    manifest.attach("project", "entry", &mut diagnostics.items[first..]);
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let entry = entry.unwrap().canonicalize().map_err(|cause| {
        error(
            "E4110",
            diagnostic_message!("cannot resolve package entry: {cause}"),
            None,
        )
    })?;
    if !entry.starts_with(root) {
        let mut diagnostics = error("E4113", "package entry escapes its root".into(), None);
        manifest.attach("project", "entry", &mut diagnostics.items);
        return Err(diagnostics);
    }
    let mut dependencies = BTreeMap::new();
    for (section, span) in &manifest.sections {
        let Some(alias) = section.strip_prefix("dependencies.") else {
            continue;
        };
        if *remaining_edges == 0 {
            return Err(error(
                "E4112",
                diagnostic_message!(
                    "dependency edge limit of {} exceeded",
                    limits.max_dependency_edges
                ),
                Some((&manifest_path, *span)),
            ));
        }
        *remaining_edges -= 1;
        let Some(path) = manifest
            .value(section, "path")
            .filter(|path| !path.is_empty())
        else {
            return Err(error(
                "E4110",
                diagnostic_message!("dependency `{alias}` requires a nonempty path"),
                Some((&manifest_path, *span)),
            ));
        };
        let target = canonical_root(&root.join(path)).map_err(|mut diagnostics| {
            manifest.attach(section, "path", &mut diagnostics.items);
            diagnostics
        })?;
        dependencies.insert(alias.to_owned(), target);
    }
    let package = LocalPackage {
        root: root.to_owned(),
        name: name.unwrap(),
        entry,
        version: manifest.value("project", "version").map(str::to_owned),
        dependencies,
    };
    if let Some(builder) = inventory {
        builder.capture(&package, &manifest)?;
        builder.retain_manifest(root, &manifest, source);
    }
    Ok(package)
}

fn error(code: &'static str, message: String, location: Option<(&Path, Span)>) -> Diagnostics {
    let mut diagnostics = Diagnostics::new();
    diagnostics.push_bounded(Diagnostic {
        severity: Severity::Error,
        code,
        message,
        span: location.map_or(
            Span {
                start: 0,
                end: 0,
                line: 0,
                column: 0,
            },
            |(_, span)| span,
        ),
        source_file: location.map(|(path, _)| path.to_string_lossy().into_owned()),
    });
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streamed_cycle_paths_preserve_order_and_previous_clipped_text() {
        for count in [0, 2, 128] {
            let active: Vec<_> = (0..count)
                .map(|index| PathBuf::from(format!("package{index}-{}", "λ".repeat(100))))
                .collect();
            let repeated = Path::new("repeated-λ");
            let previous = active
                .iter()
                .map(|path| path.display().to_string())
                .chain(std::iter::once(repeated.display().to_string()))
                .collect::<Vec<_>>()
                .join(" -> ");
            let previous = error("E4111", format!("local dependency cycle: {previous}"), None);
            let chain = CyclePaths {
                active: &active,
                repeated,
            };
            let actual = error(
                "E4111",
                diagnostic_message!("local dependency cycle: {chain}"),
                None,
            );
            assert_eq!(actual, previous);
            assert!(actual.items[0].message.capacity() <= 4096);
        }
    }
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "sovra-packages-{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn package(&self, name: &str, dependencies: &str) -> PathBuf {
            let root = self.0.join(name);
            std::fs::create_dir_all(&root).unwrap();
            std::fs::write(root.join("main.svr"), "fn main() {}").unwrap();
            std::fs::write(
                root.join(MANIFEST_FILE),
                format!(
                    "[project]\nname = \"same-display-name\"\nentry = \"main.svr\"\n{dependencies}"
                ),
            )
            .unwrap();
            root
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn resolves_diamonds_aliases_and_equal_display_names_deterministically() {
        let fixture = Fixture::new();
        fixture.package("shared", "");
        fixture.package("left", "[dependencies.shared]\npath = \"../shared\"");
        fixture.package("right", "[dependencies.shared]\npath = \"../shared\"");
        let root = fixture.package("app", "[dependencies.right]\npath = \"../right\"\n[dependencies.left]\npath = \"../left\"\n[dependencies.alias]\npath = \"../left\"");
        let graph = resolve(&root).unwrap();
        assert_eq!(graph.packages.len(), 4);
        assert_eq!(graph, resolve(root).unwrap());
        let app = &graph.packages[&graph.root];
        assert_eq!(
            app.dependencies
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["alias", "left", "right"]
        );
        assert_eq!(app.dependencies["alias"], app.dependencies["left"]);
        assert!(!app.dependencies.contains_key("shared"));
    }

    #[test]
    fn graph_manifest_limits_cover_exact_bytes_utf8_and_total_overflow() {
        let fixture = Fixture::new();
        let leaf = fixture.package("leaf", "");
        let root = fixture.package("app", "[dependencies.leaf]\npath = \"../leaf\"");
        let path = leaf.join(MANIFEST_FILE);
        let text = format!("# λ\n{}", std::fs::read_to_string(&path).unwrap());
        std::fs::write(&path, &text).unwrap();
        let root_bytes = std::fs::read(root.join(MANIFEST_FILE)).unwrap().len();
        let total = root_bytes + text.len();
        let limits = PackageGraphLimits {
            max_manifest_bytes: root_bytes.max(text.len()),
            max_total_manifest_bytes: total,
            max_dependency_edges: 1,
        };
        assert_eq!(
            resolve_with_limits(&root, limits).unwrap(),
            resolve(&root).unwrap()
        );
        assert_eq!(
            compile_with_graph_limits(&root, limits).unwrap(),
            compile(&root).unwrap()
        );
        let errors = resolve_with_limits(
            &root,
            PackageGraphLimits {
                max_total_manifest_bytes: total - 1,
                ..limits
            },
        )
        .unwrap_err();
        assert_eq!(errors.items.len(), 1);
        assert_eq!(errors.items[0].code, "E4112");
        assert!(errors.items[0].message.contains("aggregate manifest"));
        assert_eq!(
            errors.items[0].source_file.as_deref(),
            path.canonicalize().unwrap().to_str()
        );
        let errors = resolve_with_limits(
            &root,
            PackageGraphLimits {
                max_manifest_bytes: root_bytes - 1,
                ..limits
            },
        )
        .unwrap_err();
        assert!(errors.items[0].message.contains("manifest byte limit"));
        assert!(!errors.items[0].message.contains("aggregate"));
    }

    #[test]
    fn graph_edges_count_aliases_but_manifests_count_canonical_packages_once() {
        let fixture = Fixture::new();
        let shared = fixture.package("shared", "");
        let left = fixture.package("left", "[dependencies.shared]\npath = \"../shared\"");
        let right = fixture.package("right", "[dependencies.shared]\npath = \"../shared\"");
        let root = fixture.package("app", "[dependencies.alias]\npath = \"../left\"\n[dependencies.left]\npath = \"../left\"\n[dependencies.right]\npath = \"../right\"");
        let total = [&root, &left, &right, &shared]
            .iter()
            .map(|root| std::fs::read(root.join(MANIFEST_FILE)).unwrap().len())
            .sum();
        let limits = PackageGraphLimits {
            max_manifest_bytes: total,
            max_total_manifest_bytes: total,
            max_dependency_edges: 5,
        };
        assert_eq!(
            resolve_with_limits(&root, limits).unwrap().packages.len(),
            4
        );
        let errors = resolve_with_limits(
            &root,
            PackageGraphLimits {
                max_dependency_edges: 4,
                ..limits
            },
        )
        .unwrap_err();
        assert_eq!(errors.items[0].code, "E4112");
        assert!(errors.items[0].message.contains("edge limit"));
        let source = std::fs::read_to_string(right.join(MANIFEST_FILE)).unwrap();
        let span = errors.items[0].span;
        assert_eq!(source[span.start..span.end].trim(), "[dependencies.shared]");
        assert_eq!(
            errors.items[0].source_file.as_deref(),
            right.join(MANIFEST_FILE).canonicalize().unwrap().to_str()
        );
    }

    #[test]
    fn graph_limits_reject_edges_before_resolving_excess_targets() {
        let fixture = Fixture::new();
        let root = fixture.package(
            "app",
            "[dependencies.missing]\npath = \"../does-not-exist\"",
        );
        let limits = PackageGraphLimits {
            max_manifest_bytes: 1000,
            max_total_manifest_bytes: 1000,
            max_dependency_edges: 0,
        };
        let errors = resolve_with_limits(&root, limits).unwrap_err();
        assert_eq!(errors.items[0].code, "E4112");
        let ordinary = resolve(&root).unwrap_err();
        assert_eq!(ordinary.items[0].code, "E4110");
        let errors = resolve_with_limits(
            &root,
            PackageGraphLimits {
                max_manifest_bytes: 0,
                ..limits
            },
        )
        .unwrap_err();
        assert_eq!(errors.items[0].code, "E4112");
        let errors = resolve_with_limits(
            &root,
            PackageGraphLimits {
                max_total_manifest_bytes: 0,
                ..limits
            },
        )
        .unwrap_err();
        assert_eq!(errors.items[0].code, "E4112");
        let empty = fixture.package("empty", "");
        assert!(resolve_with_limits(&empty, limits).is_ok());
        let cycle = fixture.package("cycle", "[dependencies.self_alias]\npath = \".\"");
        let errors = compile_with_graph_limits(
            &cycle,
            PackageGraphLimits {
                max_dependency_edges: 1,
                ..limits
            },
        )
        .unwrap_err();
        assert_eq!(errors.items[0].code, "E4111");
    }

    #[test]
    fn aggregate_source_budget_counts_canonical_packages_once() {
        let fixture = Fixture::new();
        fixture.package("shared", "");
        fixture.package("left", "[dependencies.shared]\npath = \"../shared\"");
        fixture.package("right", "[dependencies.shared]\npath = \"../shared\"");
        let root = fixture.package("app", "[dependencies.left]\npath = \"../left\"\n[dependencies.alias]\npath = \"../left\"\n[dependencies.right]\npath = \"../right\"");
        let bytes = "fn main() {}".len() * 4;
        let expected = compile(&root).unwrap();
        assert_eq!(compile_with_source_limit(&root, bytes).unwrap(), expected);
        let errors = compile_with_source_limit(&root, bytes - 1).unwrap_err();
        assert_eq!(errors.items.len(), 1);
        assert_eq!(errors.items[0].code, "E1003");
        assert!(errors.items[0].message.contains("aggregate package"));
        assert_eq!(
            errors.items[0].source_file.as_deref(),
            Some(
                fixture
                    .0
                    .join("shared/main.svr")
                    .canonicalize()
                    .unwrap()
                    .to_str()
                    .unwrap()
            )
        );
    }

    #[test]
    fn aggregate_source_budget_counts_utf8_and_rejects_before_parsing_excess_source() {
        let fixture = Fixture::new();
        let library = fixture.package("library", "");
        let root = fixture.package("app", "[dependencies.library]\npath = \"../library\"");
        let text = "// λ\nfn main() {}";
        std::fs::write(library.join("main.svr"), text).unwrap();
        let bytes = "fn main() {}".len() + text.len();
        assert!(compile_with_source_limit(&root, bytes).is_ok());
        let errors = compile_with_source_limit(&root, bytes - 1).unwrap_err();
        assert_eq!(errors.items[0].code, "E1003");
        // Invalid source beyond the remaining budget must fail on the byte bound,
        // before parsing or retaining an excess AST.
        std::fs::write(library.join("main.svr"), "@".repeat(bytes)).unwrap();
        let errors = compile_with_source_limit(&root, bytes).unwrap_err();
        assert_eq!(errors.items.len(), 1);
        assert!(errors.items[0].message.contains("aggregate package"));
    }

    #[test]
    fn aggregate_source_budget_handles_zero_empty_files_and_per_file_limit() {
        let fixture = Fixture::new();
        let root = fixture.package("app", "");
        assert!(compile_with_source_limit(&root, 0).is_err());
        std::fs::write(root.join("main.svr"), "").unwrap();
        assert!(compile_with_source_limit(&root, 0).is_ok());
        let file = std::fs::File::create(root.join("main.svr")).unwrap();
        file.set_len(16 * 1024 * 1024 + 1).unwrap();
        let errors = compile_with_source_limit(&root, usize::MAX).unwrap_err();
        assert_eq!(errors.items[0].code, "E1003");
        assert!(!errors.items[0].message.contains("aggregate"));
    }

    #[test]
    fn rejects_cycles_with_the_chain() {
        let fixture = Fixture::new();
        let root = fixture.package("a", "[dependencies.b]\npath = \"../b\"");
        fixture.package("b", "[dependencies.a]\npath = \"../a\"");
        let errors = resolve(root).unwrap_err();
        assert_eq!(errors.items[0].code, "E4111");
        assert!(errors.items[0].message.contains(" -> "));
    }

    #[test]
    fn rejects_invalid_missing_and_duplicate_dependencies() {
        for dependency in [
            "[dependencies.std]\npath = \".\"",
            "[dependencies.bad-name]\npath = \".\"",
            "[dependencies.a]",
            "[dependencies.a]\npath = \"\"",
            "[dependencies.a]\npath = \"../missing\"",
            "[dependencies.a]\npath = 123",
            "[dependencies.a]\ngit = \"url\"",
            "[dependencies.a]\npath = \".\"\npath = \".\"",
            "[dependencies.a]\npath = \".\"\n[dependencies.a]\npath = \".\"",
        ] {
            let fixture = Fixture::new();
            let root = fixture.package("app", dependency);
            let errors = resolve(root).unwrap_err();
            assert!(
                errors.items.iter().any(|error| error.source_file.is_some()),
                "{dependency}: {errors:?}"
            );
        }
    }

    #[test]
    fn transitive_packages_link_without_exposing_undeclared_dependencies() {
        let fixture = Fixture::new();
        let leaf = fixture.package("leaf", "");
        std::fs::write(
            leaf.join("main.svr"),
            "mod math { export fn value() -> Int { return 20 } }",
        )
        .unwrap();
        let middle = fixture.package("middle", "[dependencies.leaf]\npath = \"../leaf\"");
        std::fs::write(middle.join("main.svr"), "use leaf::math; mod math { export fn value() -> Int { return leaf::math::value() + 1 } }").unwrap();
        let root = fixture.package("app", "[dependencies.middle]\npath = \"../middle\"");
        std::fs::write(
            root.join("main.svr"),
            "use middle::math; fn main() { print(middle::math::value() * 2); }",
        )
        .unwrap();
        assert_eq!(
            crate::compiler::interpreter::run(&compile(&root).unwrap()).unwrap(),
            ["42"]
        );
        std::fs::write(root.join("main.svr"), "use leaf::math; fn main() {}").unwrap();
        assert_eq!(compile(&root).unwrap_err().items[0].code, "E4115");
        std::fs::write(root.join("main.svr"), "fn main() { leaf::math::value(); }").unwrap();
        assert_eq!(compile(&root).unwrap_err().items[0].code, "E3004");
    }

    #[test]
    fn exported_records_support_qualified_construction_fields_and_alias_identity() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        std::fs::write(library.join("main.svr"), "mod geometry { export struct Point { x: Float, y: Float } export fn origin() -> Point { return Point { x: 0, y: 0 } } export fn x(point: Point) -> Float { return point.x } }").unwrap();
        let root = fixture.package(
            "app",
            "[dependencies.shapes]\npath = \"../lib\"\n[dependencies.other]\npath = \"../lib\"",
        );
        std::fs::write(root.join("main.svr"), "use shapes::geometry; use other::geometry; fn read(point: shapes::geometry::Point) -> Float { return point.x } fn main() { let point = shapes::geometry::Point { x: 3, y: 4 }; print(point.x / 2); print(read(point) / 2); print(other::geometry::x(point)); print(shapes::geometry::origin().y); let mut inferred = shapes::geometry::origin().x; inferred = 3; print(inferred / 2); let mut values = [1, point.x]; values[0] = 3; print(values[0] / 2); }").unwrap();
        let linked = compile(&root).unwrap();
        assert_eq!(
            crate::compiler::interpreter::run(&linked).unwrap(),
            ["1.5", "1.5", "3", "0", "1.5", "1.5"]
        );
        let generated = fixture.0.join("compiled.cjs");
        std::fs::write(
            &generated,
            crate::compiler::backend::render_javascript(&linked),
        )
        .unwrap();
        let output = std::process::Command::new("node")
            .arg(&generated)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
            "1.5\n1.5\n3\n0\n1.5\n1.5\n"
        );
    }

    #[test]
    fn record_constructor_aliases_keep_identity_across_package_boundaries() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        std::fs::write(library.join("main.svr"),
            "mod geometry { export struct Point { x: Float } type Local = Point; export fn make() -> Point { return Local { x: 3 } } }").unwrap();
        let root = fixture.package("app", "[dependencies.shapes]\npath = \"../lib\"");
        std::fs::write(root.join("main.svr"),
            "use shapes::geometry; type Alias = shapes::geometry::Point; type Chain = Alias; fn main() { let value = Chain { x: 3 }; print(value == shapes::geometry::make()); print([value] == [shapes::geometry::Point { x: 3 }]); }").unwrap();
        let linked = compile(&root).unwrap();
        assert_eq!(
            crate::compiler::interpreter::run(&linked).unwrap(),
            ["true", "true"]
        );
        let output = std::process::Command::new("node")
            .arg("-e")
            .arg(crate::compiler::backend::render_javascript(&linked))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
            "true\ntrue\n"
        );
    }

    #[test]
    fn exported_records_from_distinct_packages_are_nominally_distinct() {
        let fixture = Fixture::new();
        for name in ["left", "right"] {
            let root = fixture.package(name, "");
            std::fs::write(root.join("main.svr"), "mod geometry { export struct Point { x: Int } export fn read(point: Point) -> Int { return point.x } }").unwrap();
        }
        let root = fixture.package(
            "app",
            "[dependencies.left]\npath = \"../left\"\n[dependencies.right]\npath = \"../right\"",
        );
        std::fs::write(root.join("main.svr"), "use left::geometry; use right::geometry; fn main() { let a = left::geometry::Point { x: 1 }; let b = right::geometry::Point { x: 2 }; print(left::geometry::read(a)); print(right::geometry::read(b)); }").unwrap();
        assert_eq!(
            crate::compiler::interpreter::run(&compile(&root).unwrap()).unwrap(),
            ["1", "2"]
        );
        std::fs::write(root.join("main.svr"), "use left::geometry; use right::geometry; fn main() { let point = left::geometry::Point { x: 1 }; right::geometry::read(point); }").unwrap();
        let errors = compile(root).unwrap_err();
        assert!(errors.items.iter().any(|error| error.code == "E3007"));
        let root = fixture.0.join("app");
        std::fs::write(root.join("main.svr"), "use left::geometry; use right::geometry; fn main() { print(left::geometry::Point { x: 1 } == right::geometry::Point { x: 1 }); }").unwrap();
        let errors = compile(root).unwrap_err();
        assert!(errors.items.iter().any(|error| error.code == "E3005"));
    }

    #[test]
    fn same_named_types_in_dependency_modules_keep_owner_signatures_and_identity() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        std::fs::write(library.join("main.svr"), "mod a { type Scalar = Float; export struct Point { x: Scalar } export fn make() -> Point { return Point { x: 3 } } export fn read(p: Point) -> Scalar { return p.x } } mod b { type Scalar = Int; export struct Point { x: Scalar } export fn make() -> Point { return Point { x: 3 } } export fn read(p: Point) -> Scalar { return p.x } }").unwrap();
        let root = fixture.package("app", "[dependencies.shapes]\npath = \"../lib\"");
        std::fs::write(root.join("main.svr"), "use shapes::a; use shapes::b; type Scalar = String; fn main() { let a: shapes::a::Point = shapes::a::make(); let b: shapes::b::Point = shapes::b::Point { x: 3 }; print(shapes::a::read(a) / 2); print(shapes::b::read(b) / 2); }").unwrap();
        let linked = compile(&root).unwrap();
        assert_eq!(
            crate::compiler::interpreter::run(&linked).unwrap(),
            ["1.5", "1"]
        );
        let output = std::process::Command::new("node")
            .arg("-e")
            .arg(crate::compiler::backend::render_javascript(&linked))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
            "1.5\n1\n"
        );
        std::fs::write(
            root.join("main.svr"),
            "use shapes::a; use shapes::b; fn main() { shapes::b::read(shapes::a::make()); }",
        )
        .unwrap();
        let errors = compile(&root).unwrap_err();
        let error = errors
            .items
            .iter()
            .find(|error| error.code == "E3007")
            .unwrap();
        assert_eq!(
            error.source_file.as_deref(),
            root.join("main.svr").canonicalize().unwrap().to_str()
        );
    }

    #[test]
    fn exported_record_constructors_validate_fields_and_import_scope() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        std::fs::write(
            library.join("main.svr"),
            "mod geometry { export struct Point { x: Float } struct Hidden { x: Int } }",
        )
        .unwrap();
        let root = fixture.package("app", "[dependencies.shapes]\npath = \"../lib\"");
        for source in [
            "use shapes::geometry; fn main() { shapes::geometry::Point {}; }",
            "use shapes::geometry; fn main() { shapes::geometry::Point { x: 1, x: 2 }; }",
            "use shapes::geometry; fn main() { shapes::geometry::Point { x: true }; }",
            "use shapes::geometry; fn main() { shapes::geometry::Point { x: 1, y: 2 }; }",
            "use shapes::geometry; fn main() { let p = shapes::geometry::Point { x: 1 }; print(p.y); }",
            "fn main() { shapes::geometry::Point { x: 1 }; }",
            "use shapes::geometry; fn main() { Point { x: 1 }; }",
            "use shapes::geometry; fn read(p: shapes::geometry::Hidden) {} fn main() {}",
        ] {
            std::fs::write(root.join("main.svr"), source).unwrap();
            let errors = compile(&root).expect_err(source);
            let entry = root.join("main.svr").canonicalize().unwrap();
            assert!(errors.items.iter().all(|error| error.source_file.as_deref() == entry.to_str()));
            assert!(errors.items.iter().all(|error| error.span.end <= source.len()));
        }
    }

    #[test]
    fn nested_exported_records_preserve_transitive_identity_and_scalar_aliases() {
        let fixture = Fixture::new();
        let base = fixture.package("base", "");
        std::fs::write(
            base.join("main.svr"),
            "mod geometry { type Scalar = Float; export struct Point { x: Scalar } }",
        )
        .unwrap();
        let wrapper = fixture.package("wrapper", "[dependencies.base]\npath = \"../base\"");
        std::fs::write(wrapper.join("main.svr"), "use base::geometry; mod boxes { export struct Box { point: base::geometry::Point } export fn make() -> Box { return Box { point: base::geometry::Point { x: 3 } } } }").unwrap();
        let root = fixture.package("app", "[dependencies.wrapper]\npath = \"../wrapper\"\n[dependencies.direct]\npath = \"../base\"");
        std::fs::write(root.join("main.svr"), "use wrapper::boxes; use direct::geometry; struct Point { x: String } fn read(p: direct::geometry::Point) -> Float { return p.x } fn main() { let box = wrapper::boxes::make(); print(box.point.x / 2); print(read(box.point)); }").unwrap();
        let linked = compile(&root).unwrap();
        assert_eq!(
            crate::compiler::interpreter::run(&linked).unwrap(),
            ["1.5", "3"]
        );
        let output = std::process::Command::new("node")
            .arg("-e")
            .arg(crate::compiler::backend::render_javascript(&linked))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
            "1.5\n3\n"
        );
    }

    #[test]
    fn private_record_construction_and_public_field_leaks_are_rejected() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        let root = fixture.package("app", "[dependencies.shapes]\npath = \"../lib\"");
        std::fs::write(
            library.join("main.svr"),
            "mod geometry { struct Hidden { x: Int } }",
        )
        .unwrap();
        std::fs::write(
            root.join("main.svr"),
            "use shapes::geometry; fn main() { let value = shapes::geometry::Hidden { x: 1 }; }",
        )
        .unwrap();
        assert!(compile(&root)
            .unwrap_err()
            .items
            .iter()
            .any(|error| error.code == "E3004"));
        std::fs::write(root.join("main.svr"), "use shapes::geometry; fn main() {}").unwrap();
        std::fs::write(
            library.join("main.svr"),
            "mod geometry { struct Hidden { x: Int } export struct Public { hidden: Hidden } }",
        )
        .unwrap();
        assert_eq!(compile(root).unwrap_err().items[0].code, "E4116");
    }

    #[test]
    fn consumer_alias_cannot_reinterpret_a_library_signature() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        std::fs::write(library.join("main.svr"), "type Shared = Float; mod math { export fn identity(value: Shared) -> Shared { return value } }").unwrap();
        let root = fixture.package("app", "[dependencies.util]\npath = \"../lib\"");
        std::fs::write(
            root.join("main.svr"),
            "use util::math; type Shared = Bool; fn main() { util::math::identity(true); }",
        )
        .unwrap();
        let errors = compile(&root).unwrap_err();
        assert!(errors.items.iter().any(|error| error.code == "E3007"));
        std::fs::write(root.join("main.svr"), "use util::math; fn main() { let mut value = util::math::identity(3); value = 5; print(value / 2); }").unwrap();
        let linked = compile(root).unwrap();
        assert_eq!(crate::compiler::interpreter::run(&linked).unwrap(), ["2.5"]);
        let output = std::process::Command::new("node")
            .arg("-e")
            .arg(crate::compiler::backend::render_javascript(&linked))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "2.5");
    }

    #[test]
    fn unrelated_package_records_do_not_alias_by_spelling() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        std::fs::write(library.join("main.svr"), "struct Token { value: Int } mod api { export fn read(token: Token) -> Int { return token.value } }").unwrap();
        let root = fixture.package("app", "[dependencies.util]\npath = \"../lib\"");
        std::fs::write(root.join("main.svr"), "use util::api; struct Token { value: Int } fn main() { print(util::api::read(Token { value: 1 })); }").unwrap();
        let errors = compile(root).unwrap_err();
        assert_eq!(errors.items[0].code, "E4116");
        assert_eq!(
            errors.items[0].source_file.as_deref(),
            Some(
                library
                    .join("main.svr")
                    .canonicalize()
                    .unwrap()
                    .to_string_lossy()
                    .as_ref()
            )
        );
    }

    #[test]
    fn imported_float_results_preserve_inferred_widening() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        std::fs::write(
            library.join("main.svr"),
            "mod math { export fn value() -> Float { return 1.5 } }",
        )
        .unwrap();
        let root = fixture.package("app", "[dependencies.util]\npath = \"../lib\"");
        std::fs::write(root.join("main.svr"), "use util::math; fn main() { let mut value = util::math::value(); value = 3; print(value / 2); let values = [util::math::value(), 3]; print(values[1] / 2); }").unwrap();
        let linked = compile(&root).unwrap();
        assert_eq!(
            crate::compiler::interpreter::run(&linked).unwrap(),
            ["1.5", "1.5"]
        );
        let output = std::process::Command::new("node")
            .arg("-e")
            .arg(crate::compiler::backend::render_javascript(&linked))
            .output()
            .expect("Node required for backend verification");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
            "1.5\n1.5\n"
        );
    }

    #[test]
    fn linked_ir_is_relocatable_and_numeric_widening_crosses_packages() {
        let mut results = Vec::new();
        for _ in 0..2 {
            let fixture = Fixture::new();
            let library = fixture.package("lib", "");
            std::fs::write(
                library.join("main.svr"),
                "mod math { export fn half(value: Float) -> Float { return value / 2 } }",
            )
            .unwrap();
            let root = fixture.package("app", "[dependencies.util]\npath = \"../lib\"");
            std::fs::write(
                root.join("main.svr"),
                "use util::math; fn main() { print(util::math::half(3)); }",
            )
            .unwrap();
            results.push(compile(&root).unwrap());
        }
        assert_eq!(results[0], results[1]);
        assert_eq!(
            crate::compiler::interpreter::run(&results[0]).unwrap(),
            ["1.5"]
        );
    }

    #[test]
    fn imported_libraries_preserve_duplicate_and_builtin_collision_errors() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        let root = fixture.package("app", "[dependencies.util]\npath = \"../lib\"");
        std::fs::write(root.join("main.svr"), "fn main() {}").unwrap();
        for (source, code) in [
            ("mod math {} mod math {}", "E3008"),
            ("mod math { fn f() {} export fn f() {} }", "E3008"),
            ("fn print() {}", "E3016"),
            (
                "mod std { export fn len(value: String) -> Int { return 0 } }",
                "E3016",
            ),
            ("mod math { export fn bad(value: Unknown) {} }", "E3017"),
        ] {
            std::fs::write(library.join("main.svr"), source).unwrap();
            assert!(
                compile(&root)
                    .unwrap_err()
                    .items
                    .iter()
                    .any(|error| error.code == code),
                "{source}"
            );
        }
    }

    #[test]
    fn compiles_isolated_libraries_with_private_helpers_and_aliases() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        std::fs::write(library.join("main.svr"), "fn helper(value: Int) -> Int { return value + 1 } fn main() { print(999) } mod math { fn private(value: Int) -> Int { return helper(value) } export fn answer(value: Int) -> Int { return math::private(value) } }").unwrap();
        let root = fixture.package(
            "app",
            "[dependencies.util]\npath = \"../lib\"\n[dependencies.second]\npath = \"../lib\"",
        );
        let source = "use util::math; use second::math; use util::math; fn helper(value: Int) -> Int { return 999 } fn main() { print(util::math::answer(41)); print(second::math::answer(1)); }";
        std::fs::write(root.join("main.svr"), source).unwrap();
        let linked = compile(&root).unwrap();
        assert_eq!(
            crate::compiler::interpreter::run(&linked).unwrap(),
            ["42", "2"]
        );
        assert_eq!(linked, compile(&root).unwrap());
        for (call, code) in [
            ("util::math::private(1)", "E3004"),
            ("util::math::answer()", "E3006"),
            ("util::math::answer(true)", "E3007"),
            ("other::math::answer(1)", "E3004"),
        ] {
            let source = format!("// λ\r\nuse util::math; fn main() {{ {call}; }}");
            std::fs::write(root.join("main.svr"), &source).unwrap();
            let errors = compile(&root).unwrap_err();
            assert!(
                errors.items.iter().any(|error| error.code == code),
                "{errors:?}"
            );
            assert!(errors.items.iter().all(|error| error.source_file.as_deref()
                == Some(
                    root.join("main.svr")
                        .canonicalize()
                        .unwrap()
                        .to_string_lossy()
                        .as_ref()
                )));
        }
    }

    #[test]
    fn imported_modules_require_explicit_direct_dependencies() {
        let fixture = Fixture::new();
        let library = fixture.package("lib", "");
        std::fs::write(
            library.join("main.svr"),
            "mod math { export fn answer() -> Int { return 42 } }",
        )
        .unwrap();
        let root = fixture.package("app", "[dependencies.util]\npath = \"../lib\"");
        for (source, code) in [
            ("use util.math; fn main() {}", "E4114"),
            ("use missing::math; fn main() {}", "E4115"),
            ("use util::absent; fn main() {}", "E4115"),
            ("fn main() { util::math::answer(); }", "E3004"),
        ] {
            std::fs::write(root.join("main.svr"), source).unwrap();
            assert_eq!(compile(&root).unwrap_err().items[0].code, code);
        }
        std::fs::write(root.join("main.svr"), "use util::math; fn main() {}").unwrap();
        std::fs::write(
            library.join("main.svr"),
            "mod math { fn invalid() { missing(); } }",
        )
        .unwrap();
        let errors = compile(root).unwrap_err();
        assert_eq!(errors.items[0].code, "E3004");
        assert_eq!(
            errors.items[0].source_file.as_deref(),
            Some(
                library
                    .join("main.svr")
                    .canonicalize()
                    .unwrap()
                    .to_string_lossy()
                    .as_ref()
            )
        );
    }

    #[test]
    fn graph_resolution_does_not_claim_source_validation_or_cli_support() {
        let fixture = Fixture::new();
        fixture.package("lib", "");
        let root = fixture.package("app", "[dependencies.lib]\npath = \"../lib\"");
        std::fs::write(root.join("main.svr"), "not executable Sovra").unwrap();
        assert!(resolve(&root).is_ok());
        let errors = super::super::check_project(root).unwrap_err();
        assert!(errors.items.iter().any(|error| error.code == "E4010"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_entry_and_manifest_escapes() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let outside = fixture.package("outside", "");
        let root = fixture.package("app", "");
        std::fs::remove_file(root.join("main.svr")).unwrap();
        symlink(outside.join("main.svr"), root.join("main.svr")).unwrap();
        assert_eq!(resolve(&root).unwrap_err().items[0].code, "E4113");
        std::fs::remove_file(root.join(MANIFEST_FILE)).unwrap();
        symlink(outside.join(MANIFEST_FILE), root.join(MANIFEST_FILE)).unwrap();
        assert_eq!(resolve(root).unwrap_err().items[0].code, "E4113");
    }

    #[test]
    fn rejects_missing_manifests_and_escaping_entries() {
        let fixture = Fixture::new();
        assert!(resolve(&fixture.0).is_err());
        let root = fixture.package("app", "");
        std::fs::write(
            root.join(MANIFEST_FILE),
            "[project]\nname = \"app\"\nentry = \"../outside.svr\"",
        )
        .unwrap();
        assert_eq!(resolve(root).unwrap_err().items[0].code, "E4007");
    }
}

mod root_source;
pub use root_source::{
    capture_root_source, capture_root_source_with_source_limit, CapturedRootSource,
};

pub use locks::{
    check_root_source_lock, generate_root_source_lock, verify_existing_root_source_lock,
    verify_root_source_lock, write_root_source_lock,
};

mod captured_sources;
pub use captured_sources::{
    capture_package_sources, CapturedPackageSource, CapturedPackageSources, PackageCaptureLimits,
};
pub use locks::{
    generate_captured_source_lock, verify_captured_source_lock,
    verify_existing_captured_source_lock,
};

pub(crate) fn generic_package_error(path: &Path, span: Span, message: String) -> Diagnostics {
    error("E3124", message, Some((path, span)))
}

pub use locks::{check_captured_source_lock, write_captured_source_lock};
