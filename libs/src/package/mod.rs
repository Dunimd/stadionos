/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

use core::fmt;
use alloc::format;
use alloc::vec::Vec;
use alloc::boxed::Box;
use alloc::string::{String, ToString};
use crate::{println, debug_info};

/// 包版本
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
    pre_release: Option<String>,
    build: Option<String>,
}

impl Version {
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
            pre_release: None,
            build: None,
        }
    }

    pub fn with_pre_release(mut self, pre: &str) -> Self {
        self.pre_release = Some(pre.to_string());
        self
    }

    pub fn with_build(mut self, build: &str) -> Self {
        self.build = Some(build.to_string());
        self
    }

    pub fn parse(version: &str) -> Result<Self, &'static str> {
        let parts: Vec<&str> = version.split(|c| c == '-' || c == '+').collect();
        let version_part = parts[0];
        let version_numbers: Vec<u32> = version_part
            .split('.')
            .map(|s| s.parse().unwrap_or(0))
            .collect();

        if version_numbers.len() != 3 {
            return Err("Invalid version format");
        }

        let mut version = Self::new(version_numbers[0], version_numbers[1], version_numbers[2]);

        if parts.len() > 1 {
            version.pre_release = Some(parts[1].to_string());
        }

        if parts.len() > 2 {
            version.build = Some(parts[2].to_string());
        }

        Ok(version)
    }

    pub fn to_string(&self) -> String {
        let mut version = format!("{}.{}.{}", self.major, self.minor, self.patch);
        if let Some(ref pre) = self.pre_release {
            version.push_str("-");
            version.push_str(pre);
        }
        if let Some(ref build) = self.build {
            version.push_str("+");
            version.push_str(build);
        }
        version
    }

    pub fn is_compatible_with(&self, other: &Version) -> bool {
        self.major == other.major && self.minor >= other.minor
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

/// 包依赖
#[derive(Debug, Clone)]
pub struct Dependency {
    pub name: String,
    pub version: Version,
    pub required: bool,
    pub features: Vec<String>,
}

impl Dependency {
    pub fn new(name: &str, version: Version) -> Self {
        Self {
            name: name.to_string(),
            version,
            required: true,
            features: Vec::new(),
        }
    }

    pub fn with_features(mut self, features: &[&str]) -> Self {
        self.features = features.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn optional(mut self) -> Self {
        self.required = false;
        self
    }
}

/// 包元数据
#[derive(Debug, Clone)]
pub struct PackageMetadata {
    pub name: String,
    pub version: Version,
    pub description: String,
    pub authors: Vec<String>,
    pub license: String,
    pub repository: Option<String>,
    pub homepage: Option<String>,
    pub keywords: Vec<String>,
    pub categories: Vec<String>,
}

impl PackageMetadata {
    pub fn new(name: &str, version: Version) -> Self {
        Self {
            name: name.to_string(),
            version,
            description: String::new(),
            authors: Vec::new(),
            license: String::new(),
            repository: None,
            homepage: None,
            keywords: Vec::new(),
            categories: Vec::new(),
        }
    }

    pub fn with_description(mut self, desc: &str) -> Self {
        self.description = desc.to_string();
        self
    }

    pub fn with_authors(mut self, authors: &[&str]) -> Self {
        self.authors = authors.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn with_license(mut self, license: &str) -> Self {
        self.license = license.to_string();
        self
    }

    pub fn with_repository(mut self, repo: &str) -> Self {
        self.repository = Some(repo.to_string());
        self
    }

    pub fn with_homepage(mut self, homepage: &str) -> Self {
        self.homepage = Some(homepage.to_string());
        self
    }

    pub fn with_keywords(mut self, keywords: &[&str]) -> Self {
        self.keywords = keywords.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn with_categories(mut self, categories: &[&str]) -> Self {
        self.categories = categories.iter().map(|s| s.to_string()).collect();
        self
    }
}

/// 包配置
#[derive(Debug, Clone)]
pub struct PackageConfig {
    pub metadata: PackageMetadata,
    pub dependencies: Vec<Dependency>,
    pub features: Vec<String>,
    pub build_dependencies: Vec<Dependency>,
    pub dev_dependencies: Vec<Dependency>,
}

impl PackageConfig {
    pub fn new(metadata: PackageMetadata) -> Self {
        Self {
            metadata,
            dependencies: Vec::new(),
            features: Vec::new(),
            build_dependencies: Vec::new(),
            dev_dependencies: Vec::new(),
        }
    }

    pub fn add_dependency(&mut self, dep: Dependency) {
        self.dependencies.push(dep);
    }

    pub fn add_build_dependency(&mut self, dep: Dependency) {
        self.build_dependencies.push(dep);
    }

    pub fn add_dev_dependency(&mut self, dep: Dependency) {
        self.dev_dependencies.push(dep);
    }

    pub fn add_feature(&mut self, feature: &str) {
        self.features.push(feature.to_string());
    }

    pub fn to_cargo_toml(&self) -> String {
        let mut toml = String::new();
        
        toml.push_str("[package]\n");
        toml.push_str(&format!("name = \"{}\"\n", self.metadata.name));
        toml.push_str(&format!("version = \"{}\"\n", self.metadata.version));
        toml.push_str(&format!("description = \"{}\"\n", self.metadata.description));
        toml.push_str(&format!("license = \"{}\"\n", self.metadata.license));
        
        if !self.metadata.authors.is_empty() {
            toml.push_str("authors = [\n");
            for author in &self.metadata.authors {
                toml.push_str(&format!("    \"{}\",\n", author));
            }
            toml.push_str("]\n");
        }

        if let Some(ref repo) = self.metadata.repository {
            toml.push_str(&format!("repository = \"{}\"\n", repo));
        }

        if let Some(ref homepage) = self.metadata.homepage {
            toml.push_str(&format!("homepage = \"{}\"\n", homepage));
        }

        if !self.metadata.keywords.is_empty() {
            toml.push_str("keywords = [\n");
            for keyword in &self.metadata.keywords {
                toml.push_str(&format!("    \"{}\",\n", keyword));
            }
            toml.push_str("]\n");
        }

        if !self.metadata.categories.is_empty() {
            toml.push_str("categories = [\n");
            for category in &self.metadata.categories {
                toml.push_str(&format!("    \"{}\",\n", category));
            }
            toml.push_str("]\n");
        }

        if !self.dependencies.is_empty() {
            toml.push_str("\n[dependencies]\n");
            for dep in &self.dependencies {
                toml.push_str(&format!("{} = \"{}\"\n", dep.name, dep.version));
            }
        }

        if !self.build_dependencies.is_empty() {
            toml.push_str("\n[build-dependencies]\n");
            for dep in &self.build_dependencies {
                toml.push_str(&format!("{} = \"{}\"\n", dep.name, dep.version));
            }
        }

        if !self.dev_dependencies.is_empty() {
            toml.push_str("\n[dev-dependencies]\n");
            for dep in &self.dev_dependencies {
                toml.push_str(&format!("{} = \"{}\"\n", dep.name, dep.version));
            }
        }

        if !self.features.is_empty() {
            toml.push_str("\n[features]\n");
            for feature in &self.features {
                toml.push_str(&format!("{} = []\n", feature));
            }
        }

        toml
    }

    pub fn to_package_json(&self) -> String {
        let mut json = String::new();
        
        json.push_str("{\n");
        json.push_str(&format!("  \"name\": \"{}\",\n", self.metadata.name));
        json.push_str(&format!("  \"version\": \"{}\",\n", self.metadata.version));
        json.push_str(&format!("  \"description\": \"{}\",\n", self.metadata.description));
        json.push_str(&format!("  \"license\": \"{}\"\n", self.metadata.license));
        
        if !self.metadata.authors.is_empty() {
            json.push_str(",  \"author\": \"");
            json.push_str(&self.metadata.authors.join(", "));
            json.push_str("\"\n");
        }

        if let Some(ref repo) = self.metadata.repository {
            json.push_str(&format!(",  \"repository\": \"{}\"\n", repo));
        }

        if let Some(ref homepage) = self.metadata.homepage {
            json.push_str(&format!(",  \"homepage\": \"{}\"\n", homepage));
        }

        json.push_str("}\n");
        
        json
    }
}

/// 包管理器
pub struct PackageManager {
    packages: Vec<PackageConfig>,
    #[allow(dead_code)]
    cache_dir: String,
    #[allow(dead_code)]
    registry: String,
}

impl PackageManager {
    pub fn new(cache_dir: &str, registry: &str) -> Self {
        Self {
            packages: Vec::new(),
            cache_dir: cache_dir.to_string(),
            registry: registry.to_string(),
        }
    }

    pub fn add_package(&mut self, package: PackageConfig) {
        self.packages.push(package);
    }

    pub fn create_new_package(&mut self, name: &str, version: Version) -> PackageConfig {
        let metadata = PackageMetadata::new(name, version)
            .with_description("A new StadionOS package")
            .with_license("MIT")
            .with_authors(&["StadionOS Developer"]);
        
        PackageConfig::new(metadata)
    }

    pub fn install_package(&self, name: &str, version: &Version) -> Result<(), &'static str> {
        // 简化的包安装
        debug_info!("Installing package: {} {}", name, version);
        Ok(())
    }

    pub fn update_package(&self, name: &str) -> Result<(), &'static str> {
        // 简化的包更新
        debug_info!("Updating package: {}", name);
        Ok(())
    }

    pub fn remove_package(&self, name: &str) -> Result<(), &'static str> {
        // 简化的包移除
        debug_info!("Removing package: {}", name);
        Ok(())
    }

    pub fn list_packages(&self) -> Vec<String> {
        self.packages.iter().map(|p| p.metadata.name.clone()).collect()
    }

    pub fn search_packages(&self, query: &str) -> Vec<String> {
        self.packages
            .iter()
            .filter(|p| p.metadata.name.contains(query))
            .map(|p| p.metadata.name.clone())
            .collect()
    }

    pub fn check_dependencies(&self, package: &PackageConfig) -> Result<(), &'static str> {
        for dep in &package.dependencies {
            if dep.required && !self.package_exists(&dep.name) {
                return Err("Required dependency not found");
            }
        }
        Ok(())
    }

    pub fn package_exists(&self, name: &str) -> bool {
        self.packages.iter().any(|p| p.metadata.name == name)
    }

    pub fn generate_lockfile(&self) -> String {
        let mut lockfile = String::new();
        lockfile.push_str("# StadionOS Package Lockfile\n\n");
        
        for package in &self.packages {
            lockfile.push_str(&format!("{} = {}\n", package.metadata.name, package.metadata.version));
        }
        
        lockfile
    }

    pub fn save_lockfile(&self, path: &str) -> Result<(), &'static str> {
        let _lockfile = self.generate_lockfile();
        // 简化的文件保存
        debug_info!("Saving lockfile to: {}", path);
        Ok(())
    }

    pub fn load_lockfile(&mut self, path: &str) -> Result<(), &'static str> {
        // 简化的文件加载
        debug_info!("Loading lockfile from: {}", path);
        Ok(())
    }
}

/// 包模板生成器
pub struct PackageTemplate;

impl PackageTemplate {
    pub fn create_library_package(name: &str) -> PackageConfig {
        let metadata = PackageMetadata::new(name, Version::new(0, 1, 0))
            .with_description("A StadionOS library package")
            .with_license("MIT")
            .with_authors(&["StadionOS Developer"])
            .with_keywords(&["library", "stadion"])
            .with_categories(&["development-tools"]);
        
        let mut config = PackageConfig::new(metadata);
        config.add_dependency(Dependency::new("polaris", Version::new(1, 0, 0)));
        config
    }

    pub fn create_application_package(name: &str) -> PackageConfig {
        let metadata = PackageMetadata::new(name, Version::new(0, 1, 0))
            .with_description("A StadionOS application")
            .with_license("MIT")
            .with_authors(&["StadionOS Developer"])
            .with_keywords(&["application", "stadion"])
            .with_categories(&["applications"]);
        
        let mut config = PackageConfig::new(metadata);
        config.add_dependency(Dependency::new("polaris", Version::new(1, 0, 0)));
        config.add_dependency(Dependency::new("stadion-ui", Version::new(1, 0, 0)));
        config
    }

    pub fn create_system_package(name: &str) -> PackageConfig {
        let metadata = PackageMetadata::new(name, Version::new(0, 1, 0))
            .with_description("A StadionOS system package")
            .with_license("MIT")
            .with_authors(&["StadionOS Team"])
            .with_keywords(&["system", "stadion"])
            .with_categories(&["system-tools"]);
        
        let mut config = PackageConfig::new(metadata);
        config.add_dependency(Dependency::new("polaris", Version::new(1, 0, 0)));
        config.add_dependency(Dependency::new("stadion-sys", Version::new(1, 0, 0)));
        config
    }
}

/// CLI工具
pub struct PackageCLI;

impl PackageCLI {
    pub fn print_help() {
        println!("StadionOS Package Manager");
        println!("Usage:");
        println!("  stadion-pkg new <name> <type>    - Create new package");
        println!("  stadion-pkg install <name>         - Install package");
        println!("  stadion-pkg update <name>        - Update package");
        println!("  stadion-pkg remove <name>        - Remove package");
        println!("  stadion-pkg list                   - List packages");
        println!("  stadion-pkg search <query>         - Search packages");
        println!("  stadion-pkg lock                   - Generate lockfile");
    }

    pub fn handle_command(args: &[&str]) -> Result<(), &'static str> {
        let mut pm = PackageManager::new(".cache", "https://registry.stadionos.org");
        
        match args {
            ["new", name, "lib"] => {
                let package = PackageTemplate::create_library_package(name);
                pm.add_package(package);
                debug_info!("Created library package: {}", name);
            }
            ["new", name, "app"] => {
                let package = PackageTemplate::create_application_package(name);
                pm.add_package(package);
                debug_info!("Created application package: {}", name);
            }
            ["new", name, "system"] => {
                let package = PackageTemplate::create_system_package(name);
                pm.add_package(package);
                debug_info!("Created system package: {}", name);
            }
            ["install", name] => {
                let version = Version::parse("1.0.0").unwrap();
                pm.install_package(name, &version)?;
            }
            ["list"] => {
                let packages = pm.list_packages();
                for package in packages {
                    println!("- {}", package);
                }
            }
            _ => {
                Self::print_help();
            }
        }
        
        Ok(())
    }
}

/// C兼容的包管理API
#[no_mangle]
pub extern "C" fn stadion_package_manager_new(cache_dir: *const u8, registry: *const u8) -> *mut PackageManager {
    if cache_dir.is_null() || registry.is_null() {
        return core::ptr::null_mut();
    }
    
    let cache_str = unsafe { core::ffi::CStr::from_ptr(cache_dir as *const i8) };
    let registry_str = unsafe { core::ffi::CStr::from_ptr(registry as *const i8) };
    
    if let (Ok(cache), Ok(registry)) = (cache_str.to_str(), registry_str.to_str()) {
        Box::into_raw(Box::new(PackageManager::new(cache, registry)))
    } else {
        core::ptr::null_mut()
    }
}

#[no_mangle]
pub extern "C" fn stadion_package_manager_free(pm: *mut PackageManager) {
    if !pm.is_null() {
        unsafe { drop(Box::from_raw(pm)) };
    }
}

#[no_mangle]
pub extern "C" fn stadion_package_install(pm: *mut PackageManager, name: *const u8, version: *const u8) -> i32 {
    if pm.is_null() || name.is_null() || version.is_null() {
        return -1;
    }
    
    let name_str = unsafe { core::ffi::CStr::from_ptr(name as *const i8) };
    let version_str = unsafe { core::ffi::CStr::from_ptr(version as *const i8) };
    
    if let (Ok(name), Ok(version_str)) = (name_str.to_str(), version_str.to_str()) {
        if let Ok(version) = Version::parse(version_str) {
            let result = unsafe { (*pm).install_package(name, &version) };
            return if result.is_ok() { 0 } else { -1 };
        }
    }
    
    -1
}